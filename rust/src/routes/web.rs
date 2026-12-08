use laravel::prelude::*;
use crate::http::handlers::oxidize;

pub fn routes(route: &mut Router) {
    route.get("/oxidize/health", oxidize::health);
    route.get("/oxidize/whoami", oxidize::whoami);

    // The PHP app serves this path; oxidize:install left the starter route out:
    // route.get("/", welcome::show);

    // Requests no route here matches go to the PHP app in front-door mode (php artisan
    // oxidize:dev), through Oxidize's fallback. A fallback of your own would replace it.
}
