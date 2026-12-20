use laravel::prelude::*;
use oxidize_laravel::PhpThrottle;

use crate::http::handlers::{
    activities, ai_teacher, contact, home, oxidize, pages, search, test_check,
};
use crate::http::middleware::recaptcha;

pub fn routes(route: &mut Router) {
    // Порт HomeController (PHP): главная сайта, Inertia + Vue (handlers/home.rs).
    route.get("/", home::index);

    route.get("/oxidize/health", oxidize::health);
    route.get("/oxidize/whoami", oxidize::whoami);
    // Порт SearchController (PHP): тот же путь и форма ответа, см. handlers/search.rs.
    route.get("/search", search::search);

    // Публичные страницы Twill: индекс и вложенные slug'и (PHP-роуты остаются rollback).
    route.get("/pages", pages::index);
    route.get("/pages/{*slug}", pages::show);
    // Квиз перенесён из PHP fallback: общая session cookie с PHP отсутствует,
    // и PHP отвечал 419 на XSRF-токене Rust-сессии.
    route.post("/test-check", test_check::test_check);

    // Активности: Blade-шаблоны → Inertia + Vue (см. handlers/activities.rs).
    route.get("/activity/game-of-life", activities::game_of_life);
    route.get("/activity/base-convert", activities::base_convert);
    route.get("/activity/turing-machine", activities::turing_machine);
    route.get("/activity/normal-algo", activities::normal_algo);
    route.get("/activity/brython-interpreter", activities::brython_interpreter);
    route.get("/activity/logic-circuit", activities::logic_circuit);

    // Порт AiTeacherController (PHP): AI-чат с Yandex GPT, throttle:20,1.
    route
        .post("/activity/ai-teacher/chat", ai_teacher::chat)
        .middleware(PhpThrottle::new(20, 1));

    // Порт ContactUsController (PHP): recaptcha- middleware проверяет токен
    // до хендлера, как alias 'recaptcha' в PHP-роуте.
    route
        .middleware(recaptcha)
        .group(|route| {
            route.post("/contact-us", contact::contact_us);
        });

    // Requests no route here matches go to the PHP app in front-door mode (php artisan
    // oxidize:dev), through Oxidize's fallback. A fallback of your own would replace it.
}
