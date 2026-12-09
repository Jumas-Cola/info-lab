use laravel::prelude::*;
use crate::http::handlers::activities;
use crate::http::handlers::oxidize;
use crate::http::handlers::search;

pub fn routes(route: &mut Router) {
    route.get("/oxidize/health", oxidize::health);
    route.get("/oxidize/whoami", oxidize::whoami);
    // Порт SearchController (PHP): тот же путь и форма ответа, см. handlers/search.rs.
    route.get("/search", search::search);

    // Активности: Blade-шаблоны → Inertia + Vue (см. handlers/activities.rs).
    route.get("/activity/game-of-life", activities::game_of_life);

    // The PHP app serves this path; oxidize:install left the starter route out:
    // route.get("/", welcome::show);

    // Requests no route here matches go to the PHP app in front-door mode (php artisan
    // oxidize:dev), through Oxidize's fallback. A fallback of your own would replace it.
}
