use std::future::Future;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::services::Recaptcha;
use crate::models::{MenuLink, PageSlug, TwillBlock, TwillRelated};

/// Locale, под которым резолвятся slug'и (PHP `APP_LOCALE=ru`).
const LOCALE: &str = "ru";

/// Shared-props shell-навигации декоративны: если таблица Twill недоступна
/// (например, в тестовой БД без таблиц Twill), страница всё равно рендерится,
/// а ошибки запроса уходят в лог вместо 500.
async fn or_empty<T, E: std::fmt::Debug>(result: impl Future<Output = Result<Vec<T>, E>>) -> Vec<T> {
    match result.await {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(error = ?error, "shell shared props: query failed, using empty defaults");
            Vec::new()
        }
    }
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        // Настройки сайта: Twill-блок с editor_name 'homepage' (PHP Controller::siteSettings).
        let content = or_empty(
            TwillBlock::query()
                .filter(TwillBlock::editor_name.eq("homepage"))
                .filter(TwillBlock::parent_id.is_null())
                .get(),
        )
        .await
        .into_iter()
            .next()
            .and_then(|block| serde_json::from_str::<serde_json::Value>(&block.content).ok());

        let setting = |key: &str| {
            content
                .as_ref()
                .and_then(|content| content.get(key).and_then(|value| value.as_str()))
                .unwrap_or_default()
                .to_string()
        };

        // Ссылки меню: опубликованные MenuLink в порядке дерева + связанная страница и её slug.
        let links = or_empty(
            MenuLink::query()
                .filter(MenuLink::published.eq(true))
                .filter(MenuLink::deleted_at.is_null())
                .order_by(MenuLink::_lft.asc())
                .get(),
        )
        .await;

        let relateds = or_empty(
            TwillRelated::query()
                .filter(TwillRelated::subject_type.eq("App\\Models\\MenuLink"))
                .get(),
        )
        .await;
        let page_by_link: std::collections::HashMap<i64, i64> = relateds
            .iter()
            .filter_map(|row| Some((row.subject_id?, row.related_id?)))
            .collect();

        let slugs = or_empty(
            PageSlug::query()
                .filter(PageSlug::locale.eq(LOCALE))
                .filter(PageSlug::active.eq(true))
                .filter(PageSlug::deleted_at.is_null())
                .get(),
        )
        .await;
        let slug_by_page: std::collections::HashMap<i64, &str> =
            slugs.iter().map(|slug| (slug.page_id, slug.slug.as_str())).collect();

        let menu_links = links
            .iter()
            .filter_map(|link| {
                let page_id = page_by_link.get(&link.id)?;
                let slug = slug_by_page.get(page_id).copied()?;
                Some(serde_json::json!({
                    "title": link.title.clone().unwrap_or_default(),
                    "url": format!("/pages/{slug}"),
                }))
            })
            .collect::<Vec<_>>();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            logo => setting("logo"),
            footerText => setting("footerText"),
            links => menu_links,
            // reCAPTCHA v3: site key нужна Vue-форме контакта (PHP view contact-us.blade.php).
            recaptchaSiteKey => laravel::config()
                .section::<Recaptcha>()
                .site_key
                .clone()
                .unwrap_or_default(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}