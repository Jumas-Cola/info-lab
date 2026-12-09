//! Кастомный SMTP-транспорт для `laravel::mail` (см. docs/mail.md «Writing a transport»).
//!
//! PHP-часть сайта отправляет почту через timeweb SMTP (`MAIL_MAILER=smtp`,
//! `MAIL_ENCRYPTION=ssl` = implicit TLS на 465). В Laravel Rust такого транспорта
//! нет, поэтому здесь своя блокирующая SMTP-сессия в `spawn_blocking` поверх
//! `std::net::TcpStream` + rustls (ring), AUTH LOGIN, тело письма — base64.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use laravel::mail::{Email, SentMessage, Transport};

use crate::config::services::SmtpMailer;

/// Транспорт implicit-TLS SMTP (порт 465): соединение шифруется до EHLO.
pub struct SmtpTransport {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

impl SmtpTransport {
    pub fn from_config(config: &SmtpMailer) -> laravel::Result<Self> {
        Ok(Self {
            host: config.host.clone().unwrap_or_else(|| "localhost".to_string()),
            port: config.port.unwrap_or(465),
            username: config.username.clone().unwrap_or_default(),
            password: config.password.clone().unwrap_or_default(),
        })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let html = email.html().unwrap_or_default().to_string();
        let subject = email.subject().to_string();
        let to = email
            .to()
            .iter()
            .map(|address| address.email().to_string())
            .collect::<Vec<_>>();
        // У Email нет from(): отправитель проставляется рендерером в заголовке From.
        let from = email
            .headers()
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("from"))
            .map(|(_, value)| header_address(value))
            .unwrap_or_else(|| to.first().cloned().unwrap_or_default());

        let host = self.host.clone();
        let port = self.port;
        let username = self.username.clone();
        let password = self.password.clone();

        let sent = tokio::task::spawn_blocking(move || {
            deliver(&host, port, &username, &password, &from, &to, &subject, &html)
        })
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))??;

        Ok(sent)
    }
}

/// Синхронная SMTP-сессия: greeting, EHLO, AUTH LOGIN, MAIL FROM, RCPT TO, DATA, QUIT.
fn deliver(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    from: &str,
    to: &[String],
    subject: &str,
    html: &str,
) -> laravel::Result<SentMessage> {
    let stream = TcpStream::connect((host, port))?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;

    let mut session = Session {
        io: connect_tls(stream, host)?,
    };

    session.expect(220)?;
    session.command("EHLO info-lab.local", &[250])?;
    session.command("AUTH LOGIN", &[334])?;
    session.command(&b64(username), &[334])?;
    session.command(&b64(password), &[235])?;
    session.command(&format!("MAIL FROM:<{from}>"), &[250])?;
    for recipient in to {
        session.command(&format!("RCPT TO:<{recipient}>"), &[250])?;
    }
    session.command("DATA", &[354])?;

    session.write_all(build_message(from, to, subject, html).as_bytes())?;
    session.write_all(b"\r\n.\r\n")?;
    session.expect(250)?;

    let _ = session.command("QUIT", &[221]);

    Ok(SentMessage::new(format!("{from}@{host}")))
}

/// Обёртка над TLS-потоком: чтение строк ответа и запись команд из одного заёма.
struct Session {
    io: rustls::StreamOwned<rustls::ClientConnection, TcpStream>,
}

impl Session {
    fn command(&mut self, line: &str, expected: &[u16]) -> laravel::Result<()> {
        self.io.write_all(line.as_bytes())?;
        self.io.write_all(b"\r\n")?;
        self.io.flush()?;

        let code = self.code()?;
        if expected.contains(&code) {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "SMTP сервер ответил {code}, ожидался {expected:?}"
            ))
            .into())
        }
    }

    fn expect(&mut self, code: u16) -> laravel::Result<()> {
        let actual = self.code()?;
        if actual == code {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "SMTP сервер ответил {actual}, ожидался {code}"
            ))
            .into())
        }
    }

    /// Код ответа: первая строка, первые три символа — число.
    fn code(&mut self) -> laravel::Result<u16> {
        let line = self.line()?;
        line.get(0..3)
            .and_then(|code| code.parse::<u16>().ok())
            .ok_or_else(|| {
                std::io::Error::other(format!("неверный ответ SMTP: {}", line.trim())).into()
            })
    }

    fn line(&mut self) -> laravel::Result<String> {
        let mut line = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            let read = self.io.read(&mut byte)?;
            if read == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "SMTP сервер закрыл соединение",
                )
                .into());
            }
            if byte[0] == b'\n' {
                break;
            }
            line.push(byte[0]);
        }

        Ok(String::from_utf8_lossy(&line).into_owned())
    }

    fn write_all(&mut self, bytes: &[u8]) -> laravel::Result<()> {
        self.io.write_all(bytes)?;
        Ok(())
    }
}

/// Адрес из значения заголовка From: `Name <addr>` → `addr`, иначе как есть.
fn header_address(value: &str) -> String {
    match value.rsplit_once('<').and_then(|(_, rest)| rest.split_once('>')) {
        Some((address, _)) => address.to_string(),
        None => value.trim().to_string(),
    }
}

/// TLS-рукопожатие rustls (ring) с системными корнями; handshake — на первом чтении/записи.
#[allow(deprecated)] // ring-провайдер: post-quantum здесь не нужен, aws-lc-rs отсутствует в кеше crates.io.
fn connect_tls(
    stream: TcpStream,
    host: &str,
) -> laravel::Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> {
    let mut roots = rustls::RootCertStore::empty();
    let loaded = rustls_native_certs::load_native_certs();
    for cert in loaded.certs {
        roots
            .add(cert)
            .map_err(|error| std::io::Error::other(error))?;
    }

    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| std::io::Error::other(error))?
    .with_root_certificates(roots)
    .with_no_client_auth();

    let name = rustls::pki_types::ServerName::try_from(host.to_string())
        .map_err(|error| std::io::Error::other(error))?;
    let connection = rustls::ClientConnection::new(Arc::new(config), name)
        .map_err(|error| std::io::Error::other(error))?;

    Ok(rustls::StreamOwned::new(connection, stream))
}

fn b64(value: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(value)
}

/// Письмо: заголовки + HTML-тело base64 (как MIME-письма PHP-почты).
fn build_message(from: &str, to: &[String], subject: &str, html: &str) -> String {
    let subject = if subject.is_ascii() {
        subject.to_string()
    } else {
        format!("=?UTF-8?B?{}?=", b64(subject))
    };

    let body = base64::engine::general_purpose::STANDARD.encode(html);
    let body = body
        .as_bytes()
        .chunks(76)
        .map(|chunk| String::from_utf8_lossy(chunk))
        .collect::<Vec<_>>()
        .join("\r\n");

    format!(
        "From: {from}\r\nTo: {}\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{body}\r\n",
        to.join(", ")
    )
}