//! Порт `App\Http\Controllers\ContactUsController` + `ContactUsRequest` + mailable
//! `App\Mail\ContactUs` (PHP) на Rust: форма «Свяжитесь с нами» на главной.
//!
//! Контракт: валидация name/email/message (422 для JSON-клиентов, как FormRequest),
//! письмо на `mail.mailers.smtp.username` с темой `Contact Us` и HTML-таблицей
//! из `mail/contact-us.blade.php`, ответ `{"success": true}`.

use laravel::http::Json;
use laravel::mail::{self, Message};
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::SmtpMailer;

/// Правила `ContactUsRequest::rules` (PHP): required/string/email/max.
#[laravel::input]
#[validate(anyone)]
pub struct ContactInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(1000))]
    pub message: String,
}

/// POST /contact-us — отправка сообщения сайта.
pub async fn contact_us(
    Valid(input): Valid<ContactInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    // PHP: Mail::to(config('mail.mailers.smtp.username')).
    let recipient = laravel::config()
        .section::<SmtpMailer>()
        .username
        .clone()
        .unwrap_or_default();

    let message = Message::new()
        .subject("Contact Us")
        .html(contact_us_table(&input.name, &input.email, &input.message));

    mail::to(laravel::mail::Address::new(recipient))
        .send(message)
        .await?;

    Ok(Json(json!({ "success": true })))
}

/// HTML-таблица письма: дословно `resources/views/mail/contact-us.blade.php`,
/// с экранированием `{{ }}`-вывода Blade.
fn contact_us_table(name: &str, email: &str, message_text: &str) -> String {
    format!(
        "<table>\n    <tr>\n        <td>Имя:</td>\n        <td>{}</td>\n    </tr>\n    <tr>\n        <td>Email:</td>\n        <td>{}</td>\n    </tr>\n    <tr>\n        <td>Сообщение:</td>\n        <td>{}</td>\n    </tr>\n</table>",
        escape(name),
        escape(email),
        escape(message_text)
    )
}

/// Экранирование как `{{ }}` в Blade: htmlspecialchars с ENT_QUOTES.
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}