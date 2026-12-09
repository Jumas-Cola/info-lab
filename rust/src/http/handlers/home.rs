//! Порт `App\Http\Controllers\HomeController::__invoke` (PHP) на Rust: главная сайта.
//!
//! Контракт: `latestLabs` — дети страницы-родителя `laboratornye` (`notHidden`,
//! `published`, `deleted_at is null`, `position desc`, `limit 6`); карточка:
//! заголовок, дата `d.m.Y`, ссылка `/pages/<nested slug>` и обложка.
//!
//! Обложка повторяет Twill `HasMedias::image('cover')`: pivot `twill_mediables`
//! (role `cover`, crop `default`) → uuid медиа → Glide-URL
//! `{app.url}/img/{uuid}?fm=jpg&q=80&fit=max[&crop=w,h,x,y]`
//! (`twill.glide` defaults: base_path `img`, default_params fm/q/fit,
//! `use_signed_urls=false`); без медиа — прозрачный gif из
//! `ImageServiceDefaults::getTransparentFallbackUrl`.

use std::collections::HashMap;

use laravel::inertia::{self, props};
use laravel::time::Dates;
use serde_json::json;

use crate::http::handlers::search::nested_slug;
use crate::models::{Page, PageSlug, TwillMedia, TwillMediable};

/// Locale, под которым PHP резолвит slug (`APP_LOCALE=ru`).
const LOCALE: &str = "ru";

/// Прозрачный gif-плейсхолдер Twill (`getTransparentFallbackUrl`).
const FALLBACK_COVER: &str =
    "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

/// GET / — главная: секции-шаблоны в Vue, карточки лабораторных из БД.
pub async fn index() -> laravel::Result<inertia::Page> {
    let pages = Page::query().filter(Page::deleted_at.is_null()).get().await?;
    let by_id: HashMap<i64, &Page> = pages.iter().map(|page| (page.id, page)).collect();

    let slugs = PageSlug::query()
        .filter(PageSlug::locale.eq(LOCALE))
        .filter(PageSlug::active.eq(true))
        .filter(PageSlug::deleted_at.is_null())
        .get()
        .await?;
    let slug_by_page: HashMap<i64, &str> = slugs
        .iter()
        .map(|slug| (slug.page_id, slug.slug.as_str()))
        .collect();

    // Родитель блога: PageRepository::forSlug('laboratornye') — published + не удалённая.
    let lab_parent = slugs
        .iter()
        .find(|slug| slug.slug == "laboratornye")
        .and_then(|slug| by_id.get(&slug.page_id))
        .filter(|page| page.published);

    let labs = match lab_parent.map(|page| page.id) {
        Some(parent_id) => pages
            .iter()
            .filter(|page| {
                !page.hidden
                    && page.published
                    && page.parent_id == Some(parent_id)
            })
            .collect::<Vec<_>>(),
        None => vec![],
    };

    // PHP: orderBy('position', 'desc')->limit(6); position у сидов задан.
    let mut labs = labs;
    labs.sort_by(|a, b| b.position.cmp(&a.position));
    labs.truncate(6);

    // Обложки: pivot role=cover, crop=default для страниц карточек.
    let mediables = TwillMediable::query()
        .filter(TwillMediable::mediable_type.eq("App\\Models\\Page"))
        .filter(TwillMediable::role.eq("cover"))
        .filter(TwillMediable::crop.eq("default"))
        .get()
        .await?;
    let cover_by_page: HashMap<i64, &TwillMediable> = mediables
        .iter()
        .filter_map(|row| Some((row.mediable_id?, row)))
        .collect();

    let media_ids: Vec<i64> = cover_by_page.values().filter_map(|row| Some(row.media_id)).collect();
    let medias = if media_ids.is_empty() {
        vec![]
    } else {
        TwillMedia::query().filter(TwillMedia::id.is_in(media_ids)).get().await?
    };
    let media_by_id: HashMap<i64, &TwillMedia> = medias.iter().map(|media| (media.id, media)).collect();

    let app_url = laravel::config().app.url.trim_end_matches('/').to_string();

    let latest_labs = labs
        .iter()
        .map(|page| {
            let pivot = cover_by_page.get(&page.id).copied();
            let cover = pivot
                .and_then(|row| media_by_id.get(&row.media_id))
                .map(|media| glide_cover_url(&app_url, media, pivot))
                .unwrap_or_else(|| FALLBACK_COVER.to_string());

            json!({
                "title": page.title,
                "url": format!("/pages/{}", nested_slug(page.id, &by_id, &slug_by_page)),
                "date": page.created_at.map(|created| created.format("%d.%m.%Y")).unwrap_or_default(),
                "image": cover,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render("Home", props! { latestLabs => latest_labs }))
}

/// Glide-URL обложки: базовый путь `img`, параметры fm/q/fit затем crop
/// (порядок query как в PHP: array_replace(default_params, getCrop(...))).
fn glide_cover_url(app_url: &str, media: &TwillMedia, pivot: Option<&TwillMediable>) -> String {
    let crop = pivot.and_then(|row| {
        match (row.crop_w, row.crop_h, row.crop_x, row.crop_y) {
            (Some(w), Some(h), Some(x), Some(y)) => Some(format!("{w},{h},{x},{y}")),
            _ => None,
        }
    });

    let mut url = format!("{app_url}/img/{}?fm=jpg&q=80&fit=max", media.uuid);
    if let Some(crop) = crop {
        url.push_str(&format!("&crop={crop}"));
    }
    url
}