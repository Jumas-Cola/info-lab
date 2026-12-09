//! Порт `App\Http\Middleware\ReCaptcha` (PHP): проверка токена reCAPTCHA v3
//! перед обработчиком формы контакта.
//!
//! Контракт PHP: если поля `g-recaptcha-response` нет (или оно пустое) — запрос
//! проходит дальше без проверки; если есть — токен отправляется в Google
//! siteverify с секретным ключом, и при `success != true` клиент получает
//! `400 {"error": "Invalid captcha"}`.

use laravel::http::client;
use laravel::http::{IntoResponse, Json, Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Recaptcha;

/// Токен формы контакта: единственное поле, которое читает middleware.
#[laravel::input]
struct CaptchaInput {
    #[serde(rename = "g-recaptcha-response")]
    token: Option<String>,
}

#[middleware]
pub async fn recaptcha(mut request: Request, next: Next) -> laravel::Result<Response> {
    request.load_input().await?;
    let input: CaptchaInput = request.parse()?;

    let Some(token) = input.token.filter(|token| !token.trim().is_empty()) else {
        // PHP: без токена middleware ничего не проверяет.
        return Ok(next.run(request).await);
    };

    let secret = laravel::config()
        .section::<Recaptcha>()
        .secret_key
        .clone()
        .unwrap_or_default();

    let response = client::post("https://www.google.com/recaptcha/api/siteverify")
        .form([("secret", secret), ("response", token)])
        .await?;
    let verified: serde_json::Value = response.json()?;

    if verified.get("success").and_then(serde_json::Value::as_bool) != Some(true) {
        return Ok(Json(json!({ "error": "Invalid captcha" }))
            .into_response()
            .with_status(StatusCode::BAD_REQUEST));
    }

    Ok(next.run(request).await)
}