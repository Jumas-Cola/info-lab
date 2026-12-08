use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    // The PHP app serves this path; oxidize:install left the starter route out:
    // route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.fallback(async || laravel::abort(404));
}
