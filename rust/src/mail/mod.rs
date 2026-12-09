//! Почтовые транспорты приложения.
//!
//! Laravel Rust не поставляет SMTP из коробки (см. docs/mail.md: transports —
//! resend/ses/log/failover), а PHP-часть сайта шлёт почту через timeweb SMTP,
//! поэтому здесь свой `Transport` с implicit TLS.

pub mod smtp_transport;

pub use smtp_transport::SmtpTransport;