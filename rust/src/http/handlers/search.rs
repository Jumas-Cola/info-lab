//! Порт `App\Http\Controllers\SearchController::search` (PHP) на Rust.
//!
//! Контракт (байт в байт с PHP):
//! - `GET /search?query=…`; если параметра нет или его длина в байтах (PHP `strlen`) < 3 — `[]`;
//! - иначе страницы: `hidden = false`, не удалённые, `title LIKE %query%`, не более 10;
//! - элемент: `{ "title": "<Заголовок родителя> - <заголовок>" | "<заголовок>", "url": "<APP_URL>/pages/<nested_slug>" }`.
//!
//! Slug'и живут в отдельной таблице `page_slugs` (Twill `HasSlug`), locale — `APP_LOCALE` PHP-приложения;
//! в манифест Oxidize locale не входит, поэтому зафиксирован константой (см. task-spec `task-oxidize-spike`).

use std::collections::HashMap;

use laravel::http::{Json, Query};
use serde_json::{json, Value};

use crate::models::{Page, PageSlug};

/// Locale, под которым PHP резолвит slug (`config('app.locale')`, `APP_LOCALE=ru`).
const LOCALE: &str = "ru";

/// Защита от циклов в `parent_id` на случай битых данных (PHP-цепочка ancestors тоже ограничена схемой БД).
const MAX_CHAIN_DEPTH: usize = 32;

#[laravel::query]
pub struct SearchQuery {
    query: Option<String>,
}

/// GET /search — JSON-поиск по страницам сайта.
pub async fn search(Query(params): Query<SearchQuery>) -> laravel::Result<Json<Value>> {
    // PHP: strlen($query) < 3 → []; strlen считает байты, поэтому и здесь .len() (байты UTF-8).
    let Some(query) = params.query.filter(|q| q.len() >= 3) else {
        return Ok(Json(json!([])));
    };

    let pages = Page::query()
        .filter(Page::hidden.eq(false))
        .filter(Page::deleted_at.is_null())
        .filter(Page::title.like(format!("%{query}%")))
        .limit(10)
        .get()
        .await?;

    // Таблица страниц в CMS мала: весь снимок в память эквивалентен eager-load'у PHP
    // (`with('parent')`) и не требует дополнительных IN-запросов на каждый поиск.
    let all_pages = Page::query().filter(Page::deleted_at.is_null()).get().await?;
    let by_id: HashMap<i64, &Page> = all_pages.iter().map(|page| (page.id, page)).collect();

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

    let results = pages
        .iter()
        .map(|page| {
            // PHP: $parentTitle = $page->parent ? $page->parent->title : ''; if ($parentTitle) { ... }
            let parent_title = page
                .parent_id
                .and_then(|parent_id| by_id.get(&parent_id))
                .and_then(|parent| parent.title.as_deref())
                .filter(|title| !title.is_empty());

            let title = match (parent_title, &page.title) {
                (Some(parent_title), own) => json!(format!("{parent_title} - {}", own.as_deref().unwrap_or(""))),
                (None, Some(own)) => json!(own),
                (None, None) => Value::Null,
            };

            let nested_slug = nested_slug(page.id, &by_id, &slug_by_page);

            json!({
                "title": title,
                // PHP url(): схема и хост текущего запроса (APP_URL — вне запроса), см. laravel::url::to.
                "url": laravel::url::to(&format!("pages/{nested_slug}")),
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(Value::Array(results)))
}

/// Аналоги Twill `HasNesting::getNestedSlug`: slug'и ancestors от корня до страницы
/// плюс собственный, пустые отбрасываются, разделитель — `/`.
pub(crate) fn nested_slug(
    page_id: i64,
    by_id: &HashMap<i64, &Page>,
    slug_by_page: &HashMap<i64, &str>,
) -> String {
    let mut chain = vec![page_id];
    let mut current = page_id;
    while chain.len() < MAX_CHAIN_DEPTH {
        let Some(parent_id) = by_id.get(&current).and_then(|page| page.parent_id) else {
            break;
        };
        if !by_id.contains_key(&parent_id) {
            break;
        }
        chain.push(parent_id);
        current = parent_id;
    }
    chain.reverse();

    chain
        .iter()
        .filter_map(|id| slug_by_page.get(id).copied())
        .filter(|slug| !slug.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}