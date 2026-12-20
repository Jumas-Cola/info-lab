use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Ключи reCAPTCHA v3 (PHP config/recaptcha.php): site key уходит в shared
/// props формы контакта, secret — только на сервере при проверке токена.
#[derive(Debug, Clone, Section)]
pub struct Recaptcha {
    #[env("RECAPTCHA_SITE_KEY")]
    pub site_key: Option<String>,
    #[env("RECAPTCHA_SECRET_KEY")]
    pub secret_key: Option<String>,
}

/// Ключи Yandex GPT (PHP config/yandex-gpt.php): OAuth-токен и каталог
/// для получения IAM-токена и вызова completion.
#[derive(Debug, Clone, Section)]
pub struct YandexGpt {
    #[env("YANDEX_GPT_OAUTH_TOKEN")]
    pub oauth_token: Option<String>,
    #[env("YANDEX_GPT_FOLDER_ID")]
    pub folder_id: Option<String>,
}

/// Параметры timeweb SMTP для кастомного почтового транспорта (`MAIL_MAILER=smtp`):
/// transport'у нужны хост/порт/логин/пароль, PHP берёт те же переменные.
#[derive(Debug, Clone, Section)]
pub struct SmtpMailer {
    /// Хост SMTP (`MAIL_HOST`).
    #[env("MAIL_HOST")]
    pub host: Option<String>,
    /// Порт SMTP (`MAIL_PORT`); implicit TLS обычно 465.
    #[env("MAIL_PORT")]
    pub port: Option<u16>,
    /// Логин SMTP (`MAIL_USERNAME`) — он же получатель писем формы контакта.
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    /// Пароль SMTP (`MAIL_PASSWORD`).
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
}
