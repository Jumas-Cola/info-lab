//! Порт `App\Http\Controllers\PageDisplayController` (PHP) на Rust:
//! `index` — список верхнего уровня с облаком тегов и пагинацией,
//! `show` — страница по вложенному slug'у с Twill-блоками и детьми.
//!
//! Контракт (паритет с PHP):
//! - индекс: `parent_id null`, не hidden, published, не удалённые, `order by position`,
//!   фильтр `?tags[]=` (any-match по именам тегов), paginate 15 на страницу;
//! - облако тегов: `count != 0`, `order count desc`, limit 30;
//! - show: `forNestedSlug` — последний сегмент + сверка полного nested slug'а, иначе 404;
//! - карточка: title, url, обложка (Glide) или null, excerpt = Str::limit(strip_tags(renderBlocks())),
//!   дата `d M Y` с русскими названиями месяцев;
//! - блоки: text / image / test / coderunner; неизвестные типы отдаются как есть (Vue рисует заглушку).

use std::collections::{HashMap, HashSet};

use laravel::http::Query;
use laravel::routing::Params;
use laravel::inertia::{self, props};
use laravel::time::{Dates, Timestamp};
use serde_json::{json, Value};
use unicode_width::UnicodeWidthChar;

use crate::http::handlers::home::glide_cover_url;
use crate::http::handlers::search::nested_slug as build_nested_slug;
use crate::models::{Page, PageSlug, TwillBlock, TwillMedia, TwillMediable, TwillTag, TwillTagged};

/// Locale, под которым PHP резолвит slug'и (APP_LOCALE=ru).
const LOCALE: &str = "ru";
/// Morph-типы страниц и блоков Twill.
const PAGE_MODEL: &str = "App\\Models\\Page";
// Twill регистрирует morph map для Block как `blocks` (проверено через getMorphClass()).
const BLOCK_MODEL: &str = "blocks";
/// `paginate()` без аргументов.
const PER_PAGE: u64 = 15;
/// Русские `M`-названия месяцев (translatedFormat('d M Y'), locale ru).
const MONTHS_RU: [&str; 12] = [
    "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
];

#[laravel::query]
pub struct IndexQuery {
    // Laravel Rust нормализует `tags[]=a&tags[]=b` в поле `tags`.
    tags: Option<Vec<String>>,
    page: Option<u64>,
}

type MediaKey = (String, i64, String, String);

struct MediaEntry {
    media_id: i64,
    pivot: TwillMediable,
}

/// Снимок CMS-данных. Таблицы небольшие, поэтому eager-load'ы PHP заменены
/// одним запросом на таблицу и картами в памяти.
struct PageData {
    pages: Vec<Page>,
    slug_by_page: HashMap<i64, String>,
    blocks_by_page: HashMap<i64, Vec<TwillBlock>>,
    children_by_parent: HashMap<i64, Vec<TwillBlock>>,
    media_by_owner: HashMap<MediaKey, MediaEntry>,
    media_by_id: HashMap<i64, TwillMedia>,
    app_url: String,
}

impl PageData {
    fn nested_slug(&self, id: i64) -> String {
        let by_id: HashMap<i64, &Page> = self.pages.iter().map(|page| (page.id, page)).collect();
        let slugs: HashMap<i64, &str> = self
            .slug_by_page
            .iter()
            .map(|(id, slug)| (*id, slug.as_str()))
            .collect();
        build_nested_slug(id, &by_id, &slugs)
    }

    fn media(
        &self,
        owner_type: &str,
        owner_id: i64,
        role: &str,
        crop: &str,
    ) -> Option<(&TwillMedia, &TwillMediable)> {
        let key = (
            owner_type.to_string(),
            owner_id,
            role.to_string(),
            crop.to_string(),
        );
        let entry = self.media_by_owner.get(&key)?;
        let media = self.media_by_id.get(&entry.media_id)?;
        Some((media, &entry.pivot))
    }
}

/// Декоративные CMS-запросы не должны ронять страницу, если таблица отсутствует
/// в тестовой БД; ошибка попадает в лог, как и на главной.
async fn or_empty<T, E: std::fmt::Debug>(
    result: impl std::future::Future<Output = Result<Vec<T>, E>>,
) -> Vec<T> {
    match result.await {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(error = ?error, "pages: query failed, using empty defaults");
            Vec::new()
        }
    }
}

async fn load_data() -> PageData {
    // forNestedSlug и relation children не применяют notHidden: hidden фильтруется
    // только в index, а published — при поиске целевой страницы show.
    let pages = or_empty(Page::query().filter(Page::deleted_at.is_null()).get()).await;

    let slugs = or_empty(
        PageSlug::query()
            .filter(PageSlug::locale.eq(LOCALE))
            .filter(PageSlug::active.eq(true))
            .filter(PageSlug::deleted_at.is_null())
            .get(),
    )
    .await;
    let slug_by_page: HashMap<i64, String> = slugs
        .into_iter()
        .map(|slug| (slug.page_id, slug.slug))
        .collect();

    // Читаем все блоки: дети квиза/раннера имеют morph-тип Block, а не Page.
    let mut blocks = or_empty(TwillBlock::query().get()).await;
    blocks.sort_by_key(|block| (block.position, block.id));
    let mut blocks_by_page: HashMap<i64, Vec<TwillBlock>> = HashMap::new();
    let mut children_by_parent: HashMap<i64, Vec<TwillBlock>> = HashMap::new();
    for block in blocks {
        if let Some(parent) = block.parent_id {
            children_by_parent.entry(parent).or_default().push(block);
            continue;
        }
        let is_default_editor = block.editor_name.as_deref() == Some("default");
        if block.blockable_type.as_deref() == Some(PAGE_MODEL) && is_default_editor {
            if let Some(owner) = block.blockable_id {
                blocks_by_page.entry(owner).or_default().push(block);
            }
        }
    }

    // Media pivot хранится отдельно от media; ключ включает morph-владельца,
    // role и crop, поэтому обложки страниц и картинки блоков не смешиваются.
    let mut mediables = or_empty(TwillMediable::query().get()).await;
    mediables.sort_by_key(|link| (link.position, link.id));
    let media_ids: Vec<i64> = mediables.iter().map(|link| link.media_id).collect();
    let medias = if media_ids.is_empty() {
        Vec::new()
    } else {
        or_empty(
            TwillMedia::query()
                .filter(TwillMedia::id.is_in(media_ids))
                .filter(TwillMedia::deleted_at.is_null())
                .get(),
        )
        .await
    };
    let media_by_id: HashMap<i64, TwillMedia> =
        medias.into_iter().map(|media| (media.id, media)).collect();

    let mut media_by_owner: HashMap<MediaKey, MediaEntry> = HashMap::new();
    for link in mediables {
        let (Some(owner_id), Some(owner_type), Some(role), Some(crop)) = (
            link.mediable_id,
            link.mediable_type.clone(),
            link.role.clone(),
            link.crop.clone(),
        ) else {
            continue;
        };
        let key = (owner_type, owner_id, role, crop);
        media_by_owner
            .entry(key)
            .or_insert(MediaEntry {
                media_id: link.media_id,
                pivot: link,
            });
    }

    PageData {
        pages,
        slug_by_page,
        blocks_by_page,
        children_by_parent,
        media_by_owner,
        media_by_id,
        app_url: laravel::config().app.url.trim_end_matches('/').to_string(),
    }
}

/// GET /pages — индекс страниц верхнего уровня.
pub async fn index(Query(params): Query<IndexQuery>) -> laravel::Result<inertia::Page> {
    let data = load_data().await;

    // Облако тегов (PHP: Tag::orderBy('count','desc')->where('count','!=',0)->limit(30)).
    let cloud = or_empty(
        TwillTag::query()
            .filter(TwillTag::count.ne(0))
            .order_by(TwillTag::count.desc())
            .limit(30)
            .get(),
    )
    .await;
    let tags_cloud: Vec<Value> = cloud
        .iter()
        .map(|tag| json!({ "id": tag.id, "name": tag.name }))
        .collect();

    // Выбранные теги: unique с сохранением порядка, как array_unique в PHP.
    let mut selected: Vec<String> = Vec::new();
    if let Some(tags) = &params.tags {
        for tag in tags {
            if !selected.contains(tag) {
                selected.push(tag.clone());
            }
        }
    }

    let mut filtered: Vec<&Page> = data
        .pages
        .iter()
        .filter(|page| page.published && !page.hidden && page.parent_id.is_none())
        .collect();
    if !selected.is_empty() {
        let tag_rows = or_empty(
            TwillTag::query()
                .filter(TwillTag::name.is_in(selected.clone()))
                .get(),
        )
        .await;
        let ids: Vec<i64> = tag_rows.iter().map(|tag| tag.id).collect();
        let tagged: HashSet<i64> = if ids.is_empty() {
            HashSet::new()
        } else {
            or_empty(
                TwillTagged::query()
                    .filter(TwillTagged::taggable_type.eq(PAGE_MODEL))
                    .filter(TwillTagged::tag_id.is_in(ids))
                    .get(),
            )
            .await
            .iter()
            .map(|tagged| tagged.taggable_id)
            .collect()
        };
        filtered.retain(|page| tagged.contains(&page.id));
    }
    filtered.sort_by_key(|page| page.position.unwrap_or(i64::MIN));

    // Laravel не обрезает запрошенную страницу до lastPage: за пределами
    // диапазона просто приходит пустая выборка.
    let total = filtered.len() as u64;
    let last_page = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let current = params.page.unwrap_or(1).max(1);
    let offset = ((current - 1) * PER_PAGE) as usize;
    let cards: Vec<Value> = filtered
        .iter()
        .skip(offset)
        .take(PER_PAGE as usize)
        .map(|page| {
            let url = format!(
                "/pages/{}",
                data.slug_by_page.get(&page.id).cloned().unwrap_or_default()
            );
            card(page, &url, &data)
        })
        .collect();

    Ok(inertia::render(
        "PageIndex",
        props! {
            pages => cards,
            tagsCloud => tags_cloud,
            selectedTags => selected,
            pagination => json!({
                "current_page": current,
                "last_page": last_page,
                "per_page": PER_PAGE,
                "total": total,
            }),
        },
    ))
}

/// GET /pages/{*slug} — страница раздела по вложенному slug'у.
pub async fn show(Params(slug): Params<String>) -> laravel::Result<inertia::Page> {
    let data = load_data().await;

    // forNestedSlug: последний сегмент находит страницу, затем сверяется весь nested slug.
    let last = slug.rsplit('/').next().unwrap_or("");
    let found = data.pages.iter().find(|page| {
        page.published
            && data.slug_by_page
                .get(&page.id)
                .map(String::as_str)
                == Some(last)
    });
    let Some(page) = found else {
        laravel::abort!(404);
    };
    if data.nested_slug(page.id) != slug {
        laravel::abort!(404);
    }

    // Теги страницы.
    let tagged = or_empty(
        TwillTagged::query()
            .filter(TwillTagged::taggable_type.eq(PAGE_MODEL))
            .filter(TwillTagged::taggable_id.eq(page.id))
            .get(),
    )
    .await;
    let tag_ids: Vec<i64> = tagged.iter().map(|tagged| tagged.tag_id).collect();
    let tag_rows = if tag_ids.is_empty() {
        Vec::new()
    } else {
        or_empty(TwillTag::query().filter(TwillTag::id.is_in(tag_ids)).get()).await
    };
    let tags: Vec<Value> = tag_rows
        .iter()
        .map(|tag| json!({ "id": tag.id, "name": tag.name }))
        .collect();

    let blocks: Vec<Value> = data
        .blocks_by_page
        .get(&page.id)
        .map(|blocks| blocks.iter().map(|block| block_json(block, &data)).collect())
        .unwrap_or_default();

    // Дети страницы: nested-set порядок (_lft), ссылки — full nested slug.
    let mut children: Vec<&Page> = data
        .pages
        .iter()
        .filter(|child| child.parent_id == Some(page.id))
        .collect();
    children.sort_by_key(|child| (child._lft, child.id));
    let children: Vec<Value> = children
        .iter()
        .map(|child| {
            let url = format!("/pages/{}", data.nested_slug(child.id));
            card(child, &url, &data)
        })
        .collect();

    Ok(inertia::render(
        "PageShow",
        props! {
            page => json!({
                "title": page.title,
                "description": page.description,
                "cover": cover_url(&data, page.id),
                "tags": tags,
                "blocks": blocks,
                "children": children,
            }),
        },
    ))
}

/// Карточка страницы: title, url, обложка, excerpt, дата.
fn card(page: &Page, url: &str, data: &PageData) -> Value {
    let blocks: Vec<&TwillBlock> = data
        .blocks_by_page
        .get(&page.id)
        .map(|blocks| blocks.iter().collect())
        .unwrap_or_default();
    json!({
        "title": page.title,
        "url": url,
        "image": cover_url(data, page.id),
        "excerpt": limit(&strip_tags(&blocks_html(&blocks, data))),
        "date": page.created_at.as_ref().map(date_ru).unwrap_or_default(),
    })
}

/// Обложка страницы (role=cover, crop=default); data-Glide-заглушка не отдаём.
fn cover_url(data: &PageData, page_id: i64) -> Option<String> {
    let (media, pivot) = data.media(PAGE_MODEL, page_id, "cover", "default")?;
    let url = glide_cover_url(&data.app_url, media, Some(pivot));
    (!url.starts_with("data")).then_some(url)
}

/// Блок в JSON для Vue-компонента по типу.
fn block_json(block: &TwillBlock, data: &PageData) -> Value {
    let content = block_content(block);
    let input = |key: &str| content.get(key).cloned().unwrap_or(Value::Null);
    let input_string = |key: &str| {
        input(key)
            .as_str()
            .unwrap_or("")
            .to_string()
    };

    match block.type_field.as_str() {
        "text" => json!({
            "type": "text",
            "id": block.id,
            "title": input_string("title"),
            "text": input_string("text"),
        }),
        "image" => {
            let media = data.media(BLOCK_MODEL, block.id, "highlight", "desktop");
            let (src, alt, caption) = match media {
                Some((media, pivot)) => (
                    glide_cover_url(&data.app_url, media, Some(pivot)),
                    media_alt(media, pivot),
                    media_caption(media, pivot),
                ),
                None => (String::new(), String::new(), String::new()),
            };
            json!({
                "type": "image",
                "id": block.id,
                "src": src,
                "alt": alt,
                "caption": caption,
            })
        }
        "test" => {
            // Вопросы — дети блока, ответы — их дети (TestBlock::getData).
            let questions: Vec<Value> = data
                .children_by_parent
                .get(&block.id)
                .map(|questions| {
                    questions
                        .iter()
                        .map(|question| {
                            let question_content = block_content(question);
                            let answers: Vec<Value> = data
                                .children_by_parent
                                .get(&question.id)
                                .map(|answers| {
                                    answers
                                        .iter()
                                        .map(|answer| {
                                            let answer_content = block_content(answer);
                                            json!({
                                                "id": answer.id,
                                                "answer": answer_content.get("answer").cloned().unwrap_or(Value::Null),
                                                "answer_image": image_url(data, answer.id),
                                            })
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            json!({
                                "id": question.id,
                                "question": question_content.get("question").cloned().unwrap_or(Value::Null),
                                "question_image": image_url(data, question.id),
                                "multiple_choice": question_content
                                    .get("multiple_choice")
                                    .map(truthy)
                                    .unwrap_or(false),
                                "answers": answers,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            json!({
                "type": "test",
                "id": block.id,
                "title": input_string("title"),
                "questions": questions,
            })
        }
        "coderunner" => {
            let tests: Vec<Value> = data
                .children_by_parent
                .get(&block.id)
                .map(|cases| {
                    cases
                        .iter()
                        .map(|case| {
                            let case_content = block_content(case);
                            json!({
                                "input": case_content.get("input").and_then(Value::as_str).unwrap_or(""),
                                "output": case_content.get("output").and_then(Value::as_str).unwrap_or(""),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            json!({
                "type": "coderunner",
                "id": block.id,
                "default_code": input_string("default_code"),
                "default_input": input_string("default_input"),
                "tests": tests,
            })
        }
        other => {
            tracing::warn!(block = block.id, type = other, "неизвестный тип блока");
            json!({ "type": other, "id": block.id })
        }
    }
}

/// Картинка вопроса/ответа (highlight/desktop), data-Glide не отдаём.
fn image_url(data: &PageData, block_id: i64) -> Option<String> {
    let (media, pivot) = data.media(BLOCK_MODEL, block_id, "highlight", "desktop")?;
    let url = glide_cover_url(&data.app_url, media, Some(pivot));
    (!url.starts_with("data")).then_some(url)
}

fn block_content(block: &TwillBlock) -> Value {
    serde_json::from_str(&block.content).unwrap_or(Value::Null)
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_i64().unwrap_or(0) != 0,
        Value::String(value) => !value.is_empty() && value != "0",
        Value::Null => false,
        _ => true,
    }
}

/// Alt/caption с учётом metadatas pivot и колонок media (Twill getMetadata).
fn media_alt(media: &TwillMedia, pivot: &TwillMediable) -> String {
    metadata_string(pivot, "altText").unwrap_or_else(|| media.alt_text.clone().unwrap_or_default())
}

fn media_caption(media: &TwillMedia, pivot: &TwillMediable) -> String {
    metadata_string(pivot, "caption").unwrap_or_else(|| media.caption.clone().unwrap_or_default())
}

fn metadata_string(pivot: &TwillMediable, name: &str) -> Option<String> {
    let metadata = serde_json::from_str::<Value>(&pivot.metadatas).ok()?;
    metadata
        .get(name)?
        .get(LOCALE)?
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Дата как в PHP translatedFormat('d M Y'): день, русское M-название месяца, год.
fn date_ru(created: &Timestamp) -> String {
    let day = created.format("%d");
    let month = created.format("%m").parse::<u32>().unwrap_or(1);
    let year = created.format("%Y");
    format!(
        "{} {} {}",
        day,
        MONTHS_RU[month.saturating_sub(1) as usize],
        year
    )
}

/// Серверный эквивалент renderBlocks() — только для strip_tags → excerpt.
fn blocks_html(blocks: &[&TwillBlock], data: &PageData) -> String {
    blocks
        .iter()
        .map(|block| {
            let content = block_content(block);
            let input = |key: &str| {
                content
                    .get(key)
                    .and_then(Value::as_str)
                    .unwrap_or("")
            };
            match block.type_field.as_str() {
                "text" => format!(
                    "<div class=\"prose\">\n    <h2>{}</h2>\n    {}\n</div>\n",
                    e(input("title")),
                    input("text")
                ),
                "image" => {
                    let caption = data
                        .media(BLOCK_MODEL, block.id, "highlight", "desktop")
                        .map(|(media, pivot)| media_caption(media, pivot))
                        .unwrap_or_default();
                    format!(
                        "<div class=\"pt-6 m-auto d-flex align-items-center justify-content-center\">\n    <figure>\n      <img src=\"\" alt=\"\" />\n      <figcaption>{}</figcaption>\n    </figure>\n</div>\n",
                        e(&caption)
                    )
                }
                // Для интерактивных блоков excerpt берём из видимого текста;
                // их Vue-компоненты получают полный structured payload выше.
                "test" => format!("<div class=\"prose\">\n    <div class=\"fs-3\">{}</div>\n</div>\n", e(input("title"))),
                "coderunner" => "<div>\n    <label>Ввод:</label><label>Вывод:</label><button>Запустить</button><button>Запустить тесты</button>\n</div>\n".to_string(),
                _ => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Blade-экранирование `{{ }}`.
fn e(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// PHP strip_tags: вырезает теги вместе с атрибутами.
fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

/// PHP Str::limit($value, 100, '...'): mb_strwidth/mb_strimwidth,
/// поэтому широкоформатные символы считаются как два колонки.
fn limit(value: &str) -> String {
    if php_width(value) <= 100 {
        return value.to_string();
    }

    let mut width = 0;
    let mut end = 0;
    for (index, ch) in value.char_indices() {
        let char_width = php_char_width(ch);
        if width + char_width > 100 {
            break;
        }
        width += char_width;
        end = index + ch.len_utf8();
    }
    let mut cut = value[..end].trim_end().to_string();
    cut.push_str("...");
    cut
}

/// mb_strwidth считает control-символы (в т.ч. переводы строк) за одну колонку,
/// тогда как unicode-width даёт им ноль.
fn php_width(value: &str) -> usize {
    value.chars().map(php_char_width).sum()
}

fn php_char_width(ch: char) -> usize {
    if ch.is_control() {
        1
    } else {
        UnicodeWidthChar::width(ch).unwrap_or(0)
    }
}
