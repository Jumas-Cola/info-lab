use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

// AI-чат перенесён из PHP: Yandex GPT-запросы подменяются client::fake(),
// поэтому тесты не ходят в сеть и не используют секреты.

#[laravel::test]
async fn ai_chat_validates_messages_field(app: Application) {
    app.post("/activity/ai-teacher/chat")
        .header("sec-fetch-site", "same-origin")
        .json(&json!({}))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn ai_chat_rejects_too_long_user_message(app: Application) {
    let http = client::fake();

    app.post("/activity/ai-teacher/chat")
        .header("sec-fetch-site", "same-origin")
        .json(&json!({
            "messages": [{ "text": "x".repeat(1001), "isTeacher": false }]
        }))
        .await
        .assert_status(413)
        .assert_json(json!({
            "code": 413,
            "message": "Payload Too Large",
        }));

    http.assert_nothing_sent();
}

#[laravel::test]
async fn ai_chat_sends_yandex_context_and_returns_reply(app: Application) {
    let http = client::fake()
        .with(
            "iam.api.cloud.yandex.net/*",
            json!({ "iamToken": "fake-iam-token" }),
        )
        .with(
            "llm.api.cloud.yandex.net/*",
            json!({
                "result": {
                    "alternatives": [
                        { "message": { "role": "assistant", "text": "Ответ учителя" } }
                    ]
                }
            }),
        );

    app.post("/activity/ai-teacher/chat")
        .header("sec-fetch-site", "same-origin")
        .json(&json!({
            "messages": [
                { "text": "Привет", "isTeacher": false },
                { "text": "Прошлый ответ", "isTeacher": true },
                { "text": "Что такое алгоритм?", "isTeacher": false }
            ]
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "text": "Ответ учителя",
            "isTeacher": true,
        }));

    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url() == "https://iam.api.cloud.yandex.net/iam/v1/tokens"
            && request.data()["yandexPassportOauthToken"] == "test-oauth-token"
    });
    http.assert_sent(|request| {
        request.url() == "https://llm.api.cloud.yandex.net/foundationModels/v1/completion"
            && request.has_header("authorization", "Bearer fake-iam-token")
            && request.data()["modelUri"] == "gpt://test-folder-id/yandexgpt-lite/latest"
            && request.data()["folderId"] == "test-folder-id"
            && request.data()["completionOptions"]["stream"] == false
            && request.data()["completionOptions"]["temperature"] == 0.6
            && request.data()["completionOptions"]["maxTokens"] == 1000
            && request.data()["messages"][0]["role"] == "system"
            && request.data()["messages"][1]["role"] == "user"
            && request.data()["messages"][1]["text"] == "Привет"
            && request.data()["messages"][2]["role"] == "assistant"
            && request.data()["messages"][2]["text"] == "Прошлый ответ"
            && request.data()["messages"][3]["role"] == "user"
            && request.data()["messages"][3]["text"] == "Что такое алгоритм?"
    });
}

#[laravel::test]
async fn ai_chat_is_throttled_after_twenty_requests(app: Application) {
    for _ in 0..20 {
        app.post("/activity/ai-teacher/chat")
            .header("sec-fetch-site", "same-origin")
            .json(&json!({}))
            .await
            .assert_unprocessable();
    }

    app.post("/activity/ai-teacher/chat")
        .header("sec-fetch-site", "same-origin")
        .json(&json!({}))
        .await
        .assert_too_many_requests();
}
