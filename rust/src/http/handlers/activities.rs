//! Страницы активностей, перенесённые с Blade на Inertia + Vue.
//
// Каждая страница — статический шаблон (состояние живёт в браузере), поэтому хендлер
// только рендерит Vue-компонент без серверных данных; PHP-маршруты остаются как rollback.
use laravel::inertia::{self, Page, props};

/// GET /activity/game-of-life — порт resources/views/game-of-life.blade.php.
pub async fn game_of_life() -> Page {
    inertia::render("Activity/GameOfLife", props! {})
}