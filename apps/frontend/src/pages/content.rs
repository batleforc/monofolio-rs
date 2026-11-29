use std::collections::HashMap;
#[cfg(feature = "ssr")]
use std::time::{SystemTime, UNIX_EPOCH};

use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::hooks::use_location;
use model::api::{DocSidebarItem, DocSidebarItemKind, PageResponse};
use tw_merge::IntoTailwindClass;

use crate::components::doc_tree::DocsLayout;
use crate::components::markdown::{MarkdownWithToc, without_title_heading};
use crate::components::quest::QuestPanel;
use crate::components::stack_map::StackStrip;
use crate::components::ui::{ButtonClass, ButtonSize, ButtonVariant, Card, PageTitle, TagBadge};
use crate::date_utils::format_display_date;
use crate::i18n::{strip_lang, use_language, use_localize, use_translations};
use crate::seo::{DEFAULT_OG_IMAGE, canonical_url};
use crate::services::api;

#[derive(Debug, Clone, PartialEq, Eq)]
enum HeaderImageSource {
    Image(String),
    Icomoon(String),
}

fn resolve_header_image(raw: &str) -> Option<HeaderImageSource> {
    if raw.trim().is_empty() {
        return None;
    }
    if raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with('/') {
        return Some(HeaderImageSource::Image(raw.to_string()));
    }
    if let Some(file_name) = raw.strip_prefix("media#") {
        return Some(HeaderImageSource::Image(format!(
            "/public/media/{file_name}"
        )));
    }
    if let Some(file_name) = raw.strip_prefix("icomoon#") {
        return Some(HeaderImageSource::Icomoon(format!(
            "/assets/icon/symbol-defs.svg#ico-{file_name}"
        )));
    }
    Some(HeaderImageSource::Image(format!(
        "/public/media/{}",
        raw.trim_start_matches('/')
    )))
}

fn render_header_image(image: HeaderImageSource) -> impl IntoView {
    match image {
        HeaderImageSource::Image(src) => view! {
            <img
                src=src
                alt=""
                class="w-full h-52 md:h-72 object-cover rounded border border-border mb-4"
                loading="lazy"
            />
        }
            .into_any(),
        HeaderImageSource::Icomoon(href) => view! {
            <div class="w-full h-52 md:h-72 rounded border border-border mb-4 bg-muted/30 flex items-center justify-center p-6 md:p-8">
                <svg class="w-full h-full text-foreground" aria-hidden="true" focusable="false" fill="currentColor">
                    <use href=href></use>
                </svg>
            </div>
        }
            .into_any(),
    }
}

fn slugify_like_handle(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut previous_dash = false;

    for ch in value.chars().flat_map(|c| c.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            previous_dash = false;
        } else if !previous_dash {
            out.push('-');
            previous_dash = true;
        }
    }

    out.trim_matches('-').to_string()
}

fn flatten_doc_index(items: &[DocSidebarItem], out: &mut Vec<(String, String)>) {
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|a| a.order);

    for item in sorted {
        if item.kind != DocSidebarItemKind::Folder {
            out.push((item.title.clone(), item.handle.clone()));
        }
        flatten_doc_index(&item.children, out);
    }
}

/// (title, handle) of a doc page.
type DocLink = (String, String);

fn find_doc_neighbors(
    active_handle: &str,
    docs_index: &[DocLink],
) -> (Option<DocLink>, Option<DocLink>) {
    let Some(index) = docs_index
        .iter()
        .position(|(_, handle)| handle == active_handle)
    else {
        return (None, None);
    };

    let previous = index
        .checked_sub(1)
        .and_then(|i| docs_index.get(i))
        .cloned();
    let next = docs_index.get(index.saturating_add(1)).cloned();

    (previous, next)
}

/// Folders between `docs` and the page, labelled with their sidebar title; linked when they are a page.
fn breadcrumb(handle: &str, titles: &HashMap<String, String>) -> Vec<(String, Option<String>)> {
    let segments: Vec<&str> = handle.trim_matches('/').split('/').collect();
    (2..segments.len())
        .map(|end| {
            let shown = segments.get(..end).unwrap_or_default();
            let prefix = shown.join("/");
            match titles.get(&prefix) {
                Some(title) => (title.clone(), Some(format!("/{prefix}"))),
                None => (
                    segment_label(shown.last().copied().unwrap_or_default()),
                    None,
                ),
            }
        })
        .collect()
}

fn segment_label(segment: &str) -> String {
    let mut chars = segment.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A doc page's image is the technology's logo: shown small beside the title.
fn render_doc_logo(image: HeaderImageSource) -> impl IntoView {
    match image {
        HeaderImageSource::Image(src) => view! {
            <img src=src alt="" width="56" height="56" class="h-14 w-14 shrink-0 rounded border border-border bg-foreground/5 object-contain p-1.5" loading="lazy" />
        }
            .into_any(),
        HeaderImageSource::Icomoon(href) => view! {
            <svg class="h-14 w-14 shrink-0 rounded border border-border p-2 text-foreground" aria-hidden="true" focusable="false" fill="currentColor">
                <use href=href></use>
            </svg>
        }
            .into_any(),
    }
}

fn find_doc_href_for_techno(techno: &str, docs_index: &[(String, String)]) -> Option<String> {
    let needle = slugify_like_handle(techno);
    if needle.is_empty() {
        return None;
    }

    docs_index.iter().find_map(|(title, handle)| {
        let title_slug = slugify_like_handle(title);
        let handle_slug = handle
            .split('/')
            .next_back()
            .map(slugify_like_handle)
            .unwrap_or_default();

        if needle == title_slug || needle == handle_slug {
            Some(format!("/{}", handle.trim_start_matches('/')))
        } else {
            None
        }
    })
}

fn edit_in_git_url(source_path: &str) -> String {
    format!(
        "https://github.com/batleforc/monofolio-rs/edit/main/contents/{}",
        source_path.trim_start_matches('/')
    )
}

#[cfg_attr(
    feature = "ssr",
    expect(
        clippy::arithmetic_side_effects,
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        reason = "civil_from_days on today's date: every value stays far inside i64, the year inside i32"
    )
)]
fn current_year_utc() -> i32 {
    #[cfg(not(feature = "ssr"))]
    {
        js_sys::Date::new_0().get_utc_full_year().cast_signed()
    }

    #[cfg(feature = "ssr")]
    {
        let unix_days = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64 / 86_400)
            .unwrap_or(0);
        // Purement de l'ia, je jure, j'ai galéré a trouver un truc simple et systématiquement il me le remplace par ça
        let z = unix_days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let m = mp + if mp < 10 { 3 } else { -9 };
        (y + if m <= 2 { 1 } else { 0 }) as i32
    }
}

/// Front matter `links:` (official site, repository…), shown under the page description.
#[component]
fn PageLinks(links: Vec<model::ContentLink>) -> impl IntoView {
    let t = use_translations();
    view! {
        <nav aria-label=move || t.get().links_label class="mt-5">
            <ul class="flex flex-wrap gap-2">
                {links
                    .into_iter()
                    // Only web links: a front matter value never becomes a `javascript:` href.
                    .filter(|l| l.url.starts_with("https://") || l.url.starts_with("http://"))
                    .map(|l| view! {
                        <li>
                            <a href=l.url class="inline-flex items-center gap-1.5 min-h-11 px-3 rounded border border-primary/70 font-mono text-sm text-primary hover:bg-primary/10">
                                {l.name}
                                <svg width="12" height="12" viewBox="0 0 14 14" aria-hidden="true"><path d="M5 2h7v7M12 2L3 11" fill="none" stroke="currentColor" stroke-width="2"></path></svg>
                                <span class="sr-only">{move || t.get().projects_external}</span>
                            </a>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

/// `quest.redirect` is an absolute URL or a site path.
fn quest_redirect_url(target: &str) -> String {
    if target.starts_with("http://") || target.starts_with("https://") {
        target.to_string()
    } else {
        format!("/{}", target.trim_start_matches('/'))
    }
}

#[component]
pub fn ContentHandlePage() -> impl IntoView {
    let pathname = use_location().pathname;
    // The page's own path: content has one language, /en only changes the interface.
    let path = Memo::new(move |_| strip_lang(&pathname.get()).to_string());
    let lang = use_language();
    let loc = use_localize();
    let t = use_translations();
    // Set here, synchronously, because the headers are sent before any resource resolves.
    #[cfg(feature = "ssr")]
    {
        let handle = path.get_untracked();
        let found = with_context::<std::sync::Arc<::api::store::Content>, _>(|content| {
            ::api::page::find_page(&content.db, &handle).is_some()
        });
        if found != Some(true)
            && let Some(res) = use_context::<leptos_actix::ResponseOptions>()
        {
            res.set_status(actix_web::http::StatusCode::NOT_FOUND);
        }
        // `quest.redirect`: the page stands for another doc, send the visitor there.
        let redirect = with_context::<std::sync::Arc<::api::store::Content>, _>(|content| {
            ::api::page::find_page(&content.db, &handle)
                .and_then(|entry| entry.quest.as_ref()?.redirect.clone())
        })
        .flatten();
        if let Some(target) = redirect {
            leptos_actix::redirect(&loc(&quest_redirect_url(&target)));
        }
    }

    let page_data = Resource::new(
        move || (path.get(), lang.get().content()),
        |(pathname, lang)| api::page(pathname, lang),
    );
    // Keyed on "is a docs page" so it loads once, and never on blog pages.
    let docs_nav = Resource::new(
        move || path.with(|p| p.starts_with("/docs")),
        |is_docs: bool| async move {
            if is_docs {
                api::doc_nav().await.unwrap_or_default()
            } else {
                Vec::new()
            }
        },
    );
    let docs_stack = Resource::new(
        move || path.with(|p| p.starts_with("/docs")),
        |is_docs: bool| async move {
            if is_docs {
                api::doc_stack().await.unwrap_or_default()
            } else {
                Vec::new()
            }
        },
    );
    let on_docs = move || path.with(|p| p.starts_with("/docs"));

    view! {
        <section class=move || if on_docs() { "min-h-[calc(100svh-3.5rem)]" } else { "min-h-[calc(100svh-3.5rem)] cyber-grid-bg" }>
            <div class=move || if on_docs() { "" } else { "w-full mx-auto px-5 sm:px-8 2xl:px-16 py-16" }>
                <Suspense fallback=move || {
                    view! {
                        <Card class="p-5">
                            <p class="text-sm text-muted-foreground">
                                {move || t.get().content_loading}
                            </p>
                        </Card>
                    }
                }>
                    <Show when=move || {
                        page_data.get().is_some() && page_data.get().flatten().is_none()
                    }>
                        <crate::pages::not_found::NotFoundPage />
                    </Show>

                    <Show when=move || {
                        page_data.get().flatten().is_some()
                    }>
                        {move || {
                            page_data
                                .get()
                                .flatten()
                                .map(|page| {
                                    let PageResponse {
                                        title,
                                        description,
                                        handle,
                                        source_path,
                                        created_at,
                                        updated_at,
                                        blog,
                                        project,
                                        doc,
                                        tags,
                                        techno,
                                        image,
                                        reading_time_minutes,
                                        content,
                                        minia,
                                        quest,
                                        links,
                                        lang: content_lang,
                                        languages,
                                    } = page;
                                    let content_lang = content_lang.as_str();
                                    // Client-side navigation skips the server redirect.
                                    #[cfg(not(feature = "ssr"))]
                                    if let Some(target) = quest.as_ref().and_then(|q| q.redirect.as_deref())
                                        && let Some(window) = web_sys::window()
                                            && let Err(err) = window.location().replace(&quest_redirect_url(target)) {
                                                leptos::logging::warn!("quest redirect to {target} failed: {err:?}");
                                            }
                                    let kind_label = if blog {
                                        "blog"
                                    } else if project {
                                        "project"
                                    } else if doc {
                                        "doc"
                                    } else {
                                        "content"
                                    };
                                    let docs_index = {
                                        let mut out = Vec::new();
                                        let nav = docs_nav.get().unwrap_or_default();
                                        flatten_doc_index(&nav, &mut out);
                                        out
                                    };
                                    let is_blog = blog;
                                    let is_doc = doc;
                                    let back_href = loc(if is_blog { "/blog" } else { "/projects" });
                                    let back_btn_class = ButtonClass {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                    }
                                        .to_class();
                                    let edit_btn_class = ButtonClass {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                    }
                                        .to_class();
                                    let (previous_doc, next_doc) = if is_doc {
                                        find_doc_neighbors(&handle, &docs_index)
                                    } else {
                                        (None, None)
                                    };
                                    let header_image = resolve_header_image(&image);
                                    let edit_url = edit_in_git_url(&source_path);
                                    let footer_note = format!(
                                        "Since 2000 - {} with love and coffee",
                                        current_year_utc(),
                                    );
                                    let created_at_raw_doc = created_at.clone();
                                    let updated_at_raw_doc = updated_at.clone();
                                    let created_at_raw_default = created_at.clone();
                                    let updated_at_raw_default = updated_at.clone();
                                    let page_title = format!("{title} | Maxime Leriche");
                                    let page_description = if description.trim().is_empty() {
                                        "Page de contenu de Maxime Leriche".to_string()
                                    } else {
                                        description.clone()
                                    };
                                    // A page that exists in both languages has one URL per language.
                                    let bilingual = languages.len() > 1;
                                    let canonical = if bilingual && lang.get() == crate::i18n::Language::En {
                                        canonical_url(&format!("en/{handle}"))
                                    } else {
                                        canonical_url(&handle)
                                    };
                                    let alternates = bilingual.then(|| {
                                        let fr = canonical_url(&handle);
                                        let en = canonical_url(&format!("en/{handle}"));
                                        view! {
                                            <Link rel="alternate" hreflang="fr" href=fr.clone() />
                                            <Link rel="alternate" hreflang="en" href=en />
                                            <Link rel="alternate" hreflang="x-default" href=fr />
                                        }
                                    });
                                    let image_url = if image.trim().is_empty() {
                                        DEFAULT_OG_IMAGE.to_string()
                                    } else if image.starts_with("https://") {
                                        image
                                    } else if image.starts_with("http://") {
                                        format!("https://{}", image.trim_start_matches("http://"))
                                    } else if let Some(file_name) = image.strip_prefix("media#") {
                                        canonical_url(file_name)
                                    } else {
                                        canonical_url(image.trim_start_matches('/'))
                                    };

                                    view! {
                                        <Title text=page_title.clone() />
                                        <Meta name="description" content=page_description.clone() />
                                        <Link rel="canonical" href=canonical.clone() />
                                        {alternates}
                                        <Meta
                                            property="og:type"
                                            content=if is_blog { "article" } else { "website" }
                                        />
                                        <Meta property="og:title" content=page_title.clone() />
                                        <Meta
                                            property="og:description"
                                            content=page_description.clone()
                                        />
                                        <Meta property="og:url" content=canonical.clone() />
                                        <Meta
                                            property="og:image"
                                            content=minia.clone().unwrap_or(image_url.clone())
                                        />
                                        <Meta name="twitter:card" content="summary_large_image" />
                                        <Meta name="twitter:title" content=page_title.clone() />
                                        <Meta
                                            name="twitter:description"
                                            content=page_description.clone()
                                        />
                                        <Meta
                                            name="twitter:image"
                                            content=minia.clone().unwrap_or(image_url.clone())
                                        />
                                        {if is_doc {
                                            let titles: HashMap<String, String> = docs_index
                                                .iter()
                                                .map(|(title, h)| (h.clone(), title.clone()))
                                                .collect();
                                            let crumbs = breadcrumb(&handle, &titles);
                                            let stack_node = docs_stack
                                                .get()
                                                .unwrap_or_default()
                                                .into_iter()
                                                .find(|n| n.handle == handle);
                                            let nav = docs_nav.get().unwrap_or_default();
                                            let titles_signal = Signal::derive(move || titles.clone());
                                            view! {
                                                <DocsLayout nav=nav>
                                                    <article class="min-w-0">
                                                        <nav aria-label="Breadcrumb" class="mb-4 text-sm text-muted-foreground">
                                                            <ol class="flex flex-wrap items-center gap-x-2 gap-y-1">
                                                                <li><a href=loc("/docs") class="hover:text-foreground transition-colors">"Docs"</a></li>
                                                                {crumbs
                                                                    .into_iter()
                                                                    .map(|(label, href)| view! {
                                                                        <li aria-hidden="true" class="text-foreground/30">"/"</li>
                                                                        <li>
                                                                            {match href {
                                                                                Some(href) => view! { <a href=loc(&href) class="hover:text-foreground transition-colors">{label}</a> }.into_any(),
                                                                                None => view! { <span>{label}</span> }.into_any(),
                                                                            }}
                                                                        </li>
                                                                    })
                                                                    .collect_view()}
                                                            </ol>
                                                        </nav>
                                                        <div class="flex items-start gap-4">
                                                            {header_image.clone().map(render_doc_logo)}
                                                            <div class="min-w-0">
                                                                <h1 lang=content_lang class="text-3xl sm:text-4xl font-bold tracking-tight text-balance">{title.clone()}</h1>
                                                                <p class="mt-2 flex flex-wrap gap-x-2 text-sm text-muted-foreground">
                                                                    <span>
                                                                        {move || {
                                                                            let date = format_display_date(&updated_at_raw_doc, lang.get());
                                                                            let date = if date.is_empty() { format_display_date(&created_at_raw_doc, lang.get()) } else { date };
                                                                            format!("{} {}", t.get().content_updated, date)
                                                                        }}
                                                                    </span>
                                                                    <span aria-hidden="true">"·"</span>
                                                                    <span>{format!("{reading_time_minutes} min")}</span>
                                                                    {techno
                                                                        .clone()
                                                                        .into_iter()
                                                                        .map(|item| {
                                                                            let doc_href = find_doc_href_for_techno(&item, &docs_index);
                                                                            view! {
                                                                                <span aria-hidden="true">"·"</span>
                                                                                {match doc_href {
                                                                                    Some(href) => view! { <a href=loc(&href) class="underline decoration-foreground/30 underline-offset-4 hover:text-foreground hover:decoration-primary transition-colors">{item}</a> }.into_any(),
                                                                                    None => view! { <span>{item}</span> }.into_any(),
                                                                                }}
                                                                            }
                                                                        })
                                                                        .collect_view()}
                                                                </p>
                                                                {(!tags.is_empty())
                                                                    .then(|| view! {
                                                                        <ul class="mt-3 flex flex-wrap gap-1.5">
                                                                            {tags
                                                                                .clone()
                                                                                .into_iter()
                                                                                .map(|tag| view! {
                                                                                    <li class="rounded-sm border border-foreground/15 px-2 py-0.5 text-xs text-muted-foreground">
                                                                                        {format!("#{tag}")}
                                                                                    </li>
                                                                                })
                                                                                .collect_view()}
                                                                        </ul>
                                                                    })}
                                                            </div>
                                                        </div>
                                                        {(!description.trim().is_empty())
                                                            .then(|| view! { <p class="mt-5 max-w-[120ch] text-lg text-foreground/90">{description.clone()}</p> })}
                                                        {(!links.is_empty()).then(|| view! { <PageLinks links=links.clone() /> })}
                                                        {stack_node.map(|node| view! { <StackStrip node=node titles=titles_signal /> })}
                                                        {quest.clone().filter(|q| q.kind.is_some()).map(|q| view! {
                                                            <QuestPanel handle=handle.clone() quest=q />
                                                        })}
                                                        <div lang=content_lang class="mt-8">
                                                            <MarkdownWithToc content=without_title_heading(content.clone(), &title) />
                                                        </div>
                                                        <nav class="mt-12 grid gap-3 border-t border-foreground/15 pt-6 sm:grid-cols-2">
                                                            {previous_doc
                                                                .clone()
                                                                .map(|(title, handle)| view! {
                                                                    <a href=loc(&format!("/{}", handle.trim_start_matches('/'))) class="rounded border border-foreground/15 px-4 py-3 hover:border-foreground/40 transition-colors">
                                                                        <span class="block text-xs text-muted-foreground">{move || t.get().content_prev_doc}</span>
                                                                        <span class="text-foreground">{title}</span>
                                                                    </a>
                                                                })}
                                                            {next_doc
                                                                .clone()
                                                                .map(|(title, handle)| view! {
                                                                    <a href=loc(&format!("/{}", handle.trim_start_matches('/'))) class="rounded border border-foreground/15 px-4 py-3 text-right hover:border-foreground/40 transition-colors sm:col-start-2">
                                                                        <span class="block text-xs text-muted-foreground">{move || t.get().content_next_doc}</span>
                                                                        <span class="text-foreground">{title}</span>
                                                                    </a>
                                                                })}
                                                        </nav>
                                                        <a
                                                            href=edit_url.clone()
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="mt-4 inline-block text-sm text-muted-foreground underline decoration-foreground/30 underline-offset-4 hover:text-foreground transition-colors"
                                                        >
                                                            {move || t.get().content_edit_in_git}
                                                        </a>
                                                    </article>
                                                </DocsLayout>
                                            }
                                                .into_any()
                                        } else {
                                            view! {
                                                <PageTitle><span lang=content_lang>{title.clone()}</span></PageTitle>
                                                <Card class="p-5">
                                                    {header_image.map(render_header_image)}
                                                    <p class="text-xs text-muted-foreground uppercase tracking-widest font-mono mb-3">
                                                        {kind_label}
                                                    </p>
                                                    <p class="text-base md:text-lg font-medium text-foreground mb-2">
                                                        {description}
                                                    </p>
                                                    <div class="flex flex-wrap gap-x-4 gap-y-1 mb-3 text-xs text-muted-foreground">
                                                        {move || {
                                                            let created_at_display = format_display_date(
                                                                &created_at_raw_default,
                                                                lang.get(),
                                                            );
                                                            if !created_at_display.is_empty() {
                                                                view! {
                                                                    <span>
                                                                        {move || format!("{} {}", t.get().content_published, created_at_display)}
                                                                    </span>
                                                                }
                                                                    .into_any()
                                                            } else {
                                                                ().into_any()
                                                            }
                                                        }}
                                                        {move || {
                                                            let updated_at_display = format_display_date(
                                                                &updated_at_raw_default,
                                                                lang.get(),
                                                            );
                                                            if !updated_at_display.is_empty() {
                                                                view! {
                                                                    <span>
                                                                        {move || format!("{} {}", t.get().content_updated, updated_at_display)}
                                                                    </span>
                                                                }
                                                                    .into_any()
                                                            } else {
                                                                ().into_any()
                                                            }
                                                        }}
                                                    </div>
                                                    <div class="flex flex-wrap gap-1.5 mb-3">
                                                        {techno
                                                            .into_iter()
                                                            .map(|item| {
                                                                let doc_href = find_doc_href_for_techno(&item, &docs_index);
                                                                view! {
                                                                    {if let Some(href) = doc_href {
                                                                        view! {
                                                                            <a
                                                                                href=loc(&href)
                                                                                class="inline-flex items-center px-2 py-0.5 rounded border border-border text-[0.7rem] text-muted-foreground hover:text-foreground hover:border-primary/50 transition-colors underline-offset-2 hover:underline"
                                                                            >
                                                                                {item}
                                                                            </a>
                                                                        }
                                                                            .into_any()
                                                                    } else {
                                                                        view! {
                                                                            <TagBadge>
                                                                                {item}
                                                                            </TagBadge>
                                                                        }
                                                                            .into_any()
                                                                    }}
                                                                }
                                                            })
                                                            .collect_view()}
                                                        {tags
                                                            .into_iter()
                                                            .map(|item| {
                                                                view! {
                                                                    <TagBadge class="border-primary/30 text-primary">
                                                                        {format!("#{}", item)}
                                                                    </TagBadge>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                    <p class="text-xs text-muted-foreground">
                                                        {move || format!("{} {} min", t.get().content_reading_time, reading_time_minutes)}
                                                    </p>
                                                    {if is_blog {
                                                        view! {
                                                            <div lang=content_lang class="mt-5 border-t border-border pt-4">
                                                                <MarkdownWithToc content=content />
                                                            </div>
                                                        }
                                                            .into_any()
                                                    } else {
                                                        ().into_any()
                                                    }} <div class="mt-4 flex flex-wrap gap-2">
                                                        <a href=back_href class=back_btn_class>
                                                            {move || {
                                                                if is_blog {
                                                                    t.get().content_back_to_blog
                                                                } else {
                                                                    t.get().content_back_to_projects
                                                                }
                                                            }}
                                                        </a>
                                                        <a
                                                            href=edit_url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class=edit_btn_class
                                                        >
                                                            {move || t.get().content_edit_in_git}
                                                        </a>
                                                    </div>
                                                    <p class="mt-6 text-xs text-muted-foreground">
                                                        {footer_note}
                                                    </p>
                                                </Card>
                                            }
                                                .into_any()
                                        }}
                                    }
                                })
                        }}
                    </Show>
                </Suspense>
            </div>
        </section>
    }
}

#[cfg(test)]
mod breadcrumb_tests {
    use super::*;

    #[test]
    fn breadcrumb_links_folders_that_are_pages() {
        let titles = HashMap::from([
            ("docs/techno".to_string(), "Techno".to_string()),
            (
                "docs/techno/infra/application".to_string(),
                "App setup".to_string(),
            ),
        ]);
        let got = breadcrumb("docs/techno/infra/application/forgejo", &titles);
        assert_eq!(
            got,
            vec![
                ("Techno".to_string(), Some("/docs/techno".to_string())),
                ("Infra".to_string(), None),
                (
                    "App setup".to_string(),
                    Some("/docs/techno/infra/application".to_string())
                ),
            ]
        );
    }
}
