use laravel::testing::prelude::*;

// POST /test-check перенесён в Rust, поэтому не зависит от PHP session cookie.

#[laravel::test]
async fn test_check_validates_required_fields(app: Application) {
    app.post("/test-check")
        .header("sec-fetch-site", "same-origin")
        .json(&serde_json::json!({}))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn test_check_accepts_answer_map_and_returns_404_for_unknown_test(app: Application) {
    app.post("/test-check")
        .header("sec-fetch-site", "same-origin")
        .json(&serde_json::json!({
            "test_id": 999999,
            "answers": { "1": [2, 3] },
        }))
        .await
        .assert_status(404);
}
