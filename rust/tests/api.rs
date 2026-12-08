use laravel::testing::prelude::*;

// Маршрут /api/version намеренно отключён `oxidize:install` (starter-маршруты уходят PHP),
// поэтому тест scaffold'а не применим к гибридной конфигурации.
#[ignore = "oxidize:install отключает starter-маршрут /api/version"]
#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}
