use laravel::testing::prelude::*;

// Маршрут `/` в гибриде принадлежит PHP (oxidize:install закомментировал starter-маршрут),
// поэтому тест scaffold'а не применим к гибридной конфигурации.
#[ignore = "oxidize:install передаёт маршрут / PHP-приложению"]
#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}
