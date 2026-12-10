use laravel::prelude::*;
use laravel::testing::prelude::*;

// Feature-тесты главной, перенесённой на Rust (порт HomeController/ContactUsController).
// В тестовой БД нет таблиц pages/Twill, поэтому latestLabs приходит пустым
// (см. or_empty в handlers/home.rs) — важно, что страница рендерится без 500.

#[laravel::test]
async fn home_page_renders_vue_component(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see(r#"Home"#);
}

#[laravel::test]
async fn contact_us_validates_like_form_request(app: Application) {
    app.post("/contact-us")
        .header("sec-fetch-site", "same-origin")
        .json(&serde_json::json!({}))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn contact_us_sends_mail_without_captcha(app: Application) {
    // Без g-recaptcha-response middleware ReCaptcha (PHP) пропускает запрос дальше;
    // письмо уходит через log-транспорт (testing override MAIL_MAILER=log).
    app.post("/contact-us")
        .header("sec-fetch-site", "same-origin")
        .json(&serde_json::json!({
            "name": "Тест",
            "email": "test@example.com",
            "message": "Проверка формы",
        }))
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "success": true }));
}
