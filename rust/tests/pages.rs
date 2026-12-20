use laravel::testing::prelude::*;

// Feature-тесты публичных страниц Twill. В тестовой БД нет pages/Twill-таблиц,
// поэтому хендлер отдаёт пустые decorative props, но маршруты и Inertia-рендер работают.

#[laravel::test]
async fn pages_index_renders_vue_component(app: Application) {
    app.get("/pages")
        .await
        .assert_ok()
        .assert_see("PageIndex");
}

#[laravel::test]
async fn pages_index_accepts_tag_array_filter(app: Application) {
    app.get("/pages?tags[]=pascal&tags[]=algorithms")
        .await
        .assert_ok()
        .assert_see("PageIndex");
}

#[laravel::test]
async fn unknown_nested_page_returns_404(app: Application) {
    app.get("/pages/nonexistent-slug")
        .await
        .assert_status(404);
}
