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
use crate::models::{Page, PageSlug, TwillBlock, TwillMedia, TwillMediable, TwillRelated};

/// Locale, под которым PHP резолвит slug (`APP_LOCALE=ru`).
const LOCALE: &str = "ru";

/// Прозрачный gif-плейсхолдер Twill (`getTransparentFallbackUrl`).
const FALLBACK_COVER: &str =
    "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

/// Запросы декоративных данных главной не должны ронять страницу в 500
/// (тестовая БД без таблиц Twill/pages): ошибка уходит в лог, список пуст.
async fn or_empty<T, E: std::fmt::Debug>(result: impl std::future::Future<Output = Result<Vec<T>, E>>) -> Vec<T> {
    match result.await {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(error = ?error, "home: query failed, using empty defaults");
            Vec::new()
        }
    }
}

/// GET / — главная: секции-шаблоны в Vue, карточки лабораторных из БД.
pub async fn index() -> laravel::Result<inertia::Page> {
    let pages = or_empty(Page::query().filter(Page::deleted_at.is_null()).get()).await;
    let by_id: HashMap<i64, &Page> = pages.iter().map(|page| (page.id, page)).collect();

    let slugs = or_empty(
        PageSlug::query()
            .filter(PageSlug::locale.eq(LOCALE))
            .filter(PageSlug::active.eq(true))
            .filter(PageSlug::deleted_at.is_null())
            .get(),
    )
    .await;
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
    let mediables = or_empty(
        TwillMediable::query()
            .filter(TwillMediable::mediable_type.eq("App\\Models\\Page"))
            .filter(TwillMediable::role.eq("cover"))
            .filter(TwillMediable::crop.eq("default"))
            .get(),
    )
    .await;
    let cover_by_page: HashMap<i64, &TwillMediable> = mediables
        .iter()
        .filter_map(|row| Some((row.mediable_id?, row)))
        .collect();

    let media_ids: Vec<i64> = cover_by_page.values().filter_map(|row| Some(row.media_id)).collect();
    let medias = if media_ids.is_empty() {
        vec![]
    } else {
        or_empty(TwillMedia::query().filter(TwillMedia::id.is_in(media_ids)).get()).await
    };
    let media_by_id: HashMap<i64, &TwillMedia> = medias.iter().map(|media| (media.id, media)).collect();

    let app_url = laravel::config().app.url.trim_end_matches('/').to_string();

    // Секции о сайте: дети Twill-блока 'homepage' (PHP $siteSettings->children()).
    let site = site_sections(&pages, &slug_by_page).await;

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

    Ok(inertia::render(
        "Home",
        props! {
            latestLabs => latest_labs,
            questions => site.questions,
            facts => site.facts,
            faces => site.faces,
            roadmapItems => site.roadmap,
            aboutUrl => site.about_url,
        },
    ))
}

/// Данные DB-секций главной: вопросы-аккордеон, факты, лица команды, roadmap,
/// ссылка «О сайте» (PHP `$siteSettings->children()` и `getRelated`).
struct SiteSections {
    questions: Vec<serde_json::Value>,
    facts: Vec<serde_json::Value>,
    faces: Vec<serde_json::Value>,
    roadmap: Vec<serde_json::Value>,
    about_url: String,
}

async fn site_sections(
    pages: &[Page],
    slug_by_page: &std::collections::HashMap<i64, &str>,
) -> SiteSections {
    let empty = SiteSections {
        questions: vec![],
        facts: vec![],
        faces: vec![],
        roadmap: vec![],
        about_url: "#".to_string(),
    };

    let homepage = match TwillBlock::query()
        .filter(TwillBlock::editor_name.eq("homepage"))
        .filter(TwillBlock::parent_id.is_null())
        .get()
        .await
    {
        Ok(blocks) => blocks.into_iter().next(),
        Err(error) => {
            tracing::warn!(error = ?error, "home: twill blocks unavailable, sections empty");
            return empty;
        }
    };
    let Some(homepage) = homepage else { return empty };

    let children = match TwillBlock::query()
        .filter(TwillBlock::parent_id.eq(homepage.id))
        .order_by(TwillBlock::position.asc())
        .get()
        .await
    {
        Ok(children) => children,
        Err(error) => {
            tracing::warn!(error = ?error, "home: twill block children unavailable");
            return empty;
        }
    };

    let content_of = |block: &TwillBlock| -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(&block.content).unwrap_or_default()
    };

    // Медиа детей блока (role highlight, crop mobile) — как image('highlight','mobile').
    let child_ids: Vec<i64> = children.iter().map(|child| child.id).collect();
    let child_set: std::collections::HashSet<i64> = child_ids.iter().copied().collect();
    let mediables = TwillMediable::query()
        // Twill Block::getMorphClass() возвращает `blocks`, а не FQCN класса.
        .filter(TwillMediable::mediable_type.eq("blocks"))
        .filter(TwillMediable::role.eq("highlight"))
        .filter(TwillMediable::crop.eq("mobile"))
        .get()
        .await
        .unwrap_or_default();
    let media_ids: Vec<i64> = mediables.iter().map(|row| row.media_id).collect();
    let medias = if media_ids.is_empty() {
        vec![]
    } else {
        TwillMedia::query()
            .filter(TwillMedia::id.is_in(media_ids))
            .get()
            .await
            .unwrap_or_default()
    };
    let media_by_id: std::collections::HashMap<i64, &TwillMedia> =
        medias.iter().map(|media| (media.id, media)).collect();
    let pivot_by_child: std::collections::HashMap<i64, &TwillMediable> = mediables
        .iter()
        .filter(|row| row.mediable_id.is_some_and(|id| child_set.contains(&id)))
        .filter_map(|row| Some((row.mediable_id?, row)))
        .collect();
    let app_url = laravel::config().app.url.trim_end_matches('/').to_string();
    let block_image = |block_id: i64| -> Option<String> {
        let pivot = pivot_by_child.get(&block_id).copied()?;
        let media = media_by_id.get(&pivot.media_id)?;
        Some(glide_cover_url(&app_url, media, Some(pivot)))
    };

    // Связи блока с страницами (related 'page' у roadmap, 'pageAbout' у главной).
    let relateds = TwillRelated::query()
        .filter(TwillRelated::subject_type.eq("blocks"))
        .get()
        .await
        .unwrap_or_default();
    let related_by: std::collections::HashMap<(i64, String), i64> = relateds
        .iter()
        .filter_map(|row| {
            Some((
                (row.subject_id?, row.browser_name.clone()),
                row.related_id?,
            ))
        })
        .collect();
    let page_by_id: std::collections::HashMap<i64, &Page> =
        pages.iter().map(|page| (page.id, page)).collect();

    let about_url = related_by
        .get(&(homepage.id, "pageAbout".to_string()))
        .and_then(|page_id| page_by_id.get(page_id))
        .and_then(|page| slug_by_page.get(&page.id).copied())
        .map(|slug| format!("/pages/{slug}"))
        .unwrap_or_else(|| "#".to_string());

    let questions = children
        .iter()
        .filter(|child| child.child_key.as_deref() == Some("homepage_question"))
        .map(|child| {
            let content = content_of(child);
            serde_json::json!({
                "question": content.get("question").and_then(|v| v.as_str()).unwrap_or_default(),
                "answer": content.get("answer").and_then(|v| v.as_str()).unwrap_or_default(),
            })
        })
        .collect();

    let facts = children
        .iter()
        .filter(|child| child.child_key.as_deref() == Some("fun_facts"))
        .map(|child| {
            let content = content_of(child);
            serde_json::json!({
                "fact": content.get("fact").and_then(|v| v.as_str()).unwrap_or_default(),
            })
        })
        .collect();

    let faces = children
        .iter()
        .filter(|child| child.child_key.as_deref() == Some("site_faces"))
        .map(|child| {
            let content = content_of(child);
            serde_json::json!({
                "name": content.get("name").and_then(|v| v.as_str()).unwrap_or_default(),
                "jobTitle": content.get("job_title").and_then(|v| v.as_str()).unwrap_or_default(),
                "github": content.get("github").and_then(|v| v.as_str()).filter(|v| !v.is_empty()),
                "image": block_image(child.id),
            })
        })
        .collect();

    let roadmap = children
        .iter()
        .filter(|child| child.child_key.as_deref() == Some("roadmap_items"))
        .map(|child| {
            let content = content_of(child);
            let link = related_by
                .get(&(child.id, "page".to_string()))
                .and_then(|page_id| page_by_id.get(page_id))
                .and_then(|page| slug_by_page.get(&page.id).copied())
                .map(|slug| format!("/pages/{slug}"))
                .unwrap_or_else(|| "#".to_string());

            serde_json::json!({
                "badge": content.get("badge").and_then(|v| v.as_str()).unwrap_or_default(),
                "title": content.get("title").and_then(|v| v.as_str()).unwrap_or_default(),
                "date": content.get("date").and_then(|v| v.as_str()).unwrap_or_default(),
                "image": block_image(child.id),
                "link": link,
            })
        })
        .collect();

    SiteSections {
        questions,
        facts,
        faces,
        roadmap,
        about_url,
    }
}

/// Glide-URL обложки: базовый путь `img`, параметры fm/q/fit затем crop
/// (порядок query как в PHP: array_replace(default_params, getCrop(...))).
pub(crate) fn glide_cover_url(app_url: &str, media: &TwillMedia, pivot: Option<&TwillMediable>) -> String {
    let crop = pivot.and_then(|row| {
        match (row.crop_w, row.crop_h, row.crop_x, row.crop_y) {
            (Some(w), Some(h), Some(x), Some(y)) => Some(format!("{w},{h},{x},{y}")),
            _ => None,
        }
    });

    let mut url = format!("{app_url}/img/{}?fm=jpg&q=80&fit=max", media.uuid);
    if let Some(crop) = crop {
        // PHP-сборщик query экранирует запятые (%2C): паритет src посимвольно.
        url.push_str(&format!("&crop={}", crop.replace(',', "%2C")));
    }
    url
}