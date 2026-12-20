//! Порт `App\Http\Controllers\AiTeacherController::send` (PHP) на Rust:
//! AI-чат учителя информатики через Yandex GPT (IAM-токен + completion).

use laravel::http::client;
use laravel::http::{IntoResponse, Json, Response};
use laravel::prelude::*;
use serde_json::{json, Value};

use crate::config::services::YandexGpt;

const IAM_TOKENS_URL: &str = "https://iam.api.cloud.yandex.net/iam/v1/tokens";
const COMPLETION_URL: &str =
    "https://llm.api.cloud.yandex.net/foundationModels/v1/completion";
const SYSTEM_PROMPT: &str =
    "Ты учитель информатики. Твоя задача - подробно и понятно отвечать на вопросы или объяснять.";

/// Сообщение истории чата: `isTeacher` приходит из Vue как bool.
#[laravel::input]
pub struct ChatMessageInput {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default, rename = "isTeacher")]
    pub is_teacher: bool,
}

/// `AiTeacherRequest`: messages required|array|min:1|max:6.
#[laravel::input]
#[validate(anyone)]
pub struct AiChatInput {
    #[validate(required, min_items(1), max_items(6))]
    pub messages: Vec<ChatMessageInput>,
}

/// POST /activity/ai-teacher/chat — ответ Yandex GPT на сообщение ученика.
pub async fn chat(Valid(input): Valid<AiChatInput>) -> laravel::Result<Response> {
    let mut context = vec![json!({
        "role": "system",
        "text": SYSTEM_PROMPT,
    })];

    for message in input.messages {
        let text = message.text.unwrap_or_default();

        if message.is_teacher {
            context.push(json!({
                "role": "assistant",
                "text": text,
            }));
            continue;
        }

        // PHP Validator::make($message, ['text' => 'required|max:1000']).
        let text = text.trim();
        if text.is_empty() || text.chars().count() > 1000 {
            return Ok(payload_too_large());
        }
        context.push(json!({
            "role": "user",
            "text": text,
        }));
    }

    let app_config = laravel::config();
    let config = app_config.section::<YandexGpt>();
    let oauth_token = config.oauth_token.clone().unwrap_or_default();
    let folder_id = config.folder_id.clone().unwrap_or_default();

    // PHP-библиотека получает IAM-токен на каждый запрос через OAuth-токен.
    let iam_response: Value = client::post(IAM_TOKENS_URL)
        .json(json!({ "yandexPassportOauthToken": oauth_token }))
        .ensure_successful()
        .await?
        .json()?;
    let iam_token = iam_response
        .get("iamToken")
        .and_then(Value::as_str)
        .ok_or_else(|| laravel::abort_with(500, "Yandex GPT IAM token missing"))?;

    let completion: Value = client::post(COMPLETION_URL)
        .token(iam_token)
        .json(json!({
            "modelUri": format!("gpt://{folder_id}/yandexgpt-lite/latest"),
            "completionOptions": {
                "stream": false,
                "temperature": 0.6,
                "maxTokens": 1000,
            },
            "messages": context,
            "folderId": folder_id,
        }))
        .ensure_successful()
        .await?
        .json()?;

    let text = completion
        .pointer("/result/alternatives/0/message/text")
        .and_then(Value::as_str)
        .ok_or_else(|| laravel::abort_with(500, "Yandex GPT completion has no text"))?;

    Ok(Json(json!({
        "text": text,
        "isTeacher": true,
        "data": laravel::now().timestamp(),
    }))
    .into_response())
}

fn payload_too_large() -> Response {
    Json(json!({
        "code": 413,
        "message": "Payload Too Large",
    }))
    .into_response()
    .with_status(StatusCode::PAYLOAD_TOO_LARGE)
}
