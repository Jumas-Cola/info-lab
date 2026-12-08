//! Routes added by `php artisan oxidize:install`. They show that this app shares the PHP app's
//! domain and session, and are safe to remove once you have routes of your own.

use laravel::auth::RequestGuard;
use laravel::container::Inject;
use laravel::http::{Json, Request};
use oxidize_laravel::PhpAuth;
use serde_json::{Value, json};

use crate::models::{TwillUser, User};

/// GET /oxidize/health
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "runtime": "rust",
        "oxidize": oxidize_laravel::VERSION,
    }))
}

/// GET /oxidize/whoami: the user logged in to the PHP app, or null for a guest.
///
/// Два guard'а: `web` (таблица users) и `twill_users` (админка Twill) — сессия PHP читается
/// обоими, поэтому виден любой из входов.
pub async fn whoami(
    auth: Inject<PhpAuth<User>>,
    twill_auth: Inject<PhpAuth<TwillUser>>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let user = auth
        .user(&request)
        .await?
        .map(|user| json!({ "id": user.id, "name": user.name }));
    let twill_user = twill_auth
        .user(&request)
        .await?
        .map(|user| json!({ "id": user.id, "name": user.name }));

    Ok(Json(json!({
        "runtime": "rust",
        "user": user,
        "twill_user": twill_user,
        "session": "shared",
    })))
}
