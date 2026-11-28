use std::collections::HashSet;
#[cfg(feature = "ssr")]
use std::time::{SystemTime, UNIX_EPOCH};

use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::hooks::use_location;
use model::api::{DocSidebarItem, DocSidebarItemKind, PageResponse};
use tw_merge::IntoTailwindClass;

use crate::components::doc_tree::{collect_active_path_folders, render_doc_tree};
use crate::components::markdown::toc::{extract_headings, TableOfContents};
use crate::components::markdown::MarkdownWithToc;
use crate::components::ui::{ButtonClass, ButtonSize, ButtonVariant, Card, PageTitle, TagBadge};
use crate::date_utils::format_display_date;
use crate::i18n::{use_language, Language};
use crate::seo::{canonical_url, DEFAULT_OG_IMAGE};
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

    let previous = if index > 0 {
        docs_index.get(index - 1).cloned()
    } else {
        None
    };

    let next = docs_index.get(index + 1).cloned();

    (previous, next)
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

fn current_year_utc() -> i32 {
    #[cfg(not(feature = "ssr"))]
    {
        js_sys::Date::new_0().get_utc_full_year() as i32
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

#[component]
pub fn ContentHandlePage() -> impl IntoView {
    let location = use_location();
    let lang = use_language();
    // Set here, synchronously, because the headers are sent before any resource resolves.
    #[cfg(feature = "ssr")]
    {
        let handle = location.pathname.get_untracked();
        let found = with_context::<std::sync::Arc<model::ContentDatabase>, _>(|db| {
            ::api::page::find_page(db, &handle).is_some()
        });
        if found != Some(true) {
            if let Some(res) = use_context::<leptos_actix::ResponseOptions>() {
                res.set_status(actix_web::http::StatusCode::NOT_FOUND);
            }
        }
    }

    let page_data = Resource::new(
        move || location.pathname.get(),
        |pathname: String| api::page(pathname),
    );
    // Keyed on "is a docs page" so it loads once, and never on blog pages.
    let docs_nav = Resource::new(
        move || location.pathname.with(|p| p.starts_with("/docs")),
        |is_docs: bool| async move {
            if is_docs {
                api::doc_nav().await.unwrap_or_default()
            } else {
                Vec::new()
            }
        },
    );
    let expanded_folders: RwSignal<HashSet<String>> = RwSignal::new(HashSet::new());
    Effect::new(move |_| {
        let handle = location.pathname.get().trim_start_matches('/').to_string();
        let nav_data = docs_nav.get().unwrap_or_default();
        if !handle.starts_with("docs/") && handle != "docs" {
            expanded_folders.set(HashSet::new());
            return;
        }

        let mut open = HashSet::new();
        collect_active_path_folders(&nav_data, &handle, &mut open);
        expanded_folders.set(open);
    });

    view! {
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <div class="max-w-[96rem] mx-auto px-5 py-16">
                <Suspense fallback=move || {
                    view! {
                        <Card class="p-5">
                            <p class="text-sm text-muted-foreground">
                                {move || match lang.get() {
                                    Language::Fr => "Chargement de la page...",
                                    Language::En => "Loading page...",
                                }}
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
                                    } = page;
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
                                    let back_href = if is_blog { "/blog" } else { "/projects" };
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
                                    let doc_nav_btn_class = ButtonClass {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Default,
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
                                    let canonical = canonical_url(&handle);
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
                                        <PageTitle>{title.clone()}</PageTitle>

                                        {if is_doc {
                                            let handle_for_sidebar = handle.clone();
                                            let handle_for_mobile_sidebar = handle.clone();
                                            let toc_entries = extract_headings(&content.nodes);
                                            let has_toc_entries = !toc_entries.is_empty();
                                            view! {
                                                <div class="lg:hidden sticky top-14 z-40 mb-4">
                                                    <Card class="p-2 border-border/80 bg-background/95 backdrop-blur-md">
                                                        <div class="grid grid-cols-2 gap-2">
                                                            <details>
                                                                <summary class="list-none cursor-pointer select-none rounded border border-border px-3 py-2 text-xs font-mono uppercase tracking-widest text-muted-foreground hover:text-foreground hover:border-primary/40 transition-colors">
                                                                    {move || match lang.get() {
                                                                        Language::Fr => "Navigation",
                                                                        Language::En => "Navigation",
                                                                    }}
                                                                </summary>
                                                                <div class="mt-2 rounded border border-border p-3 max-h-[55svh] overflow-auto">
                                                                    {move || {
                                                                        render_doc_tree(
                                                                                docs_nav.get().unwrap_or_default(),
                                                                                handle_for_mobile_sidebar.clone(),
                                                                                0,
                                                                                expanded_folders,
                                                                            )
                                                                            .into_any()
                                                                    }}
                                                                </div>
                                                            </details>

                                                            {if has_toc_entries {
                                                                view! {
                                                                    <details>
                                                                        <summary class="list-none cursor-pointer select-none rounded border border-border px-3 py-2 text-xs font-mono uppercase tracking-widest text-muted-foreground hover:text-foreground hover:border-primary/40 transition-colors">
                                                                            {move || match lang.get() {
                                                                                Language::Fr => "Sommaire",
                                                                                Language::En => "Contents",
                                                                            }}
                                                                        </summary>
                                                                        <div class="mt-2 rounded border border-border p-3 max-h-[55svh] overflow-auto">
                                                                            <TableOfContents entries=toc_entries.clone() />
                                                                        </div>
                                                                    </details>
                                                                }
                                                                    .into_any()
                                                            } else {
                                                                view! {
                                                                    <div class="rounded border border-dashed border-border/70 px-3 py-2 text-xs text-muted-foreground">
                                                                        {move || match lang.get() {
                                                                            Language::Fr => "Pas de sommaire",
                                                                            Language::En => "No table of contents",
                                                                        }}
                                                                    </div>
                                                                }
                                                                    .into_any()
                                                            }}
                                                        </div>
                                                    </Card>
                                                </div>

                                                <div class="grid grid-cols-1 lg:grid-cols-[15rem_minmax(0,1fr)] xl:grid-cols-[18rem_minmax(0,1fr)] gap-5">
                                                    <aside class="min-w-0 lg:sticky lg:top-16 self-start">
                                                        <Card class="p-4 max-h-[calc(100svh-6rem)] overflow-auto">
                                                            <p class="text-xs uppercase tracking-widest font-mono text-muted-foreground mb-3">
                                                                {move || match lang.get() {
                                                                    Language::Fr => "Navigation docs",
                                                                    Language::En => "Docs navigation",
                                                                }}
                                                            </p>
                                                            {move || {
                                                                render_doc_tree(
                                                                        docs_nav.get().unwrap_or_default(),
                                                                        handle_for_sidebar.clone(),
                                                                        0,
                                                                        expanded_folders,
                                                                    )
                                                                    .into_any()
                                                            }}
                                                        </Card>
                                                    </aside>

                                                    <Card class="p-5 min-w-0">
                                                        {header_image.clone().map(render_header_image)}
                                                        <p class="text-xs text-muted-foreground uppercase tracking-widest font-mono mb-2">
                                                            {kind_label}
                                                        </p>
                                                        <p class="text-base md:text-lg font-medium text-foreground mb-2">
                                                            {description.clone()}
                                                        </p>
                                                        <div class="flex flex-wrap gap-x-4 gap-y-1 mb-3 text-xs text-muted-foreground">
                                                            {move || {
                                                                let created_at_display = format_display_date(
                                                                    &created_at_raw_doc,
                                                                    lang.get(),
                                                                );
                                                                if !created_at_display.is_empty() {
                                                                    view! {
                                                                        <span>
                                                                            {move || match lang.get() {
                                                                                Language::Fr => format!("Publié : {}", created_at_display),
                                                                                Language::En => format!("Published: {}", created_at_display),
                                                                            }}
                                                                        </span>
                                                                    }
                                                                        .into_any()
                                                                } else {
                                                                    ().into_any()
                                                                }
                                                            }}
                                                            {move || {
                                                                let updated_at_display = format_display_date(
                                                                    &updated_at_raw_doc,
                                                                    lang.get(),
                                                                );
                                                                if !updated_at_display.is_empty() {
                                                                    view! {
                                                                        <span>
                                                                            {move || match lang.get() {
                                                                                Language::Fr => {
                                                                                    format!("Mis a jour : {}", updated_at_display)
                                                                                }
                                                                                Language::En => format!("Updated: {}", updated_at_display),
                                                                            }}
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
                                                                .clone()
                                                                .into_iter()
                                                                .map(|item| {
                                                                    let doc_href = find_doc_href_for_techno(&item, &docs_index);
                                                                    view! {
                                                                        {if let Some(href) = doc_href {
                                                                            view! {
                                                                                <a
                                                                                    href=href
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
                                                                .clone()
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
                                                            {move || match lang.get() {
                                                                Language::Fr => {
                                                                    format!("Temps de lecture : {} min", reading_time_minutes)
                                                                }
                                                                Language::En => {
                                                                    format!("Reading time: {} min", reading_time_minutes)
                                                                }
                                                            }}
                                                        </p> <div class="mt-5 border-t border-border pt-4">
                                                            <MarkdownWithToc content=content.clone() />
                                                        </div>
                                                        <div class="mt-4 flex flex-wrap gap-2">
                                                            {previous_doc
                                                                .clone()
                                                                .map(|(title, handle)| {
                                                                    let href = format!("/{}", handle.trim_start_matches('/'));
                                                                    let title_label = title.clone();
                                                                    view! {
                                                                        <a href=href class=doc_nav_btn_class.clone()>
                                                                            {move || {
                                                                                let prefix = match lang.get() {
                                                                                    Language::Fr => "Doc précédent",
                                                                                    Language::En => "Previous doc",
                                                                                };
                                                                                format!("{}: {}", prefix, title_label)
                                                                            }}
                                                                        </a>
                                                                    }
                                                                })}
                                                            {next_doc
                                                                .clone()
                                                                .map(|(title, handle)| {
                                                                    let href = format!("/{}", handle.trim_start_matches('/'));
                                                                    let title_label = title.clone();
                                                                    view! {
                                                                        <a href=href class=doc_nav_btn_class.clone()>
                                                                            {move || {
                                                                                let prefix = match lang.get() {
                                                                                    Language::Fr => "Doc suivant",
                                                                                    Language::En => "Next doc",
                                                                                };
                                                                                format!("{}: {}", prefix, title_label)
                                                                            }}
                                                                        </a>
                                                                    }
                                                                })}
                                                        </div> <div class="mt-2 flex flex-wrap gap-2">
                                                            <a href=back_href class=back_btn_class.clone()>
                                                                {move || {
                                                                    if is_blog {
                                                                        match lang.get() {
                                                                            Language::Fr => "Retour au blog",
                                                                            Language::En => "Back to blog",
                                                                        }
                                                                    } else {
                                                                        match lang.get() {
                                                                            Language::Fr => "Retour aux projets",
                                                                            Language::En => "Back to projects",
                                                                        }
                                                                    }
                                                                }}
                                                            </a>
                                                            <a
                                                                href=edit_url.clone()
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                                class=edit_btn_class.clone()
                                                            >
                                                                {move || match lang.get() {
                                                                    Language::Fr => "Modifier sur Git",
                                                                    Language::En => "Edit in Git",
                                                                }}
                                                            </a>
                                                        </div>
                                                        <p class="mt-6 text-xs text-muted-foreground">
                                                            {footer_note.clone()}
                                                        </p>
                                                    </Card>
                                                </div>
                                            }
                                                .into_any()
                                        } else {
                                            view! {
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
                                                                        {move || match lang.get() {
                                                                            Language::Fr => format!("Publié : {}", created_at_display),
                                                                            Language::En => format!("Published: {}", created_at_display),
                                                                        }}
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
                                                                        {move || match lang.get() {
                                                                            Language::Fr => {
                                                                                format!("Mis a jour : {}", updated_at_display)
                                                                            }
                                                                            Language::En => format!("Updated: {}", updated_at_display),
                                                                        }}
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
                                                                                href=href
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
                                                        {move || match lang.get() {
                                                            Language::Fr => {
                                                                format!("Temps de lecture : {} min", reading_time_minutes)
                                                            }
                                                            Language::En => {
                                                                format!("Reading time: {} min", reading_time_minutes)
                                                            }
                                                        }}
                                                    </p>
                                                    {if is_blog {
                                                        view! {
                                                            <div class="mt-5 border-t border-border pt-4">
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
                                                                    match lang.get() {
                                                                        Language::Fr => "Retour au blog",
                                                                        Language::En => "Back to blog",
                                                                    }
                                                                } else {
                                                                    match lang.get() {
                                                                        Language::Fr => "Retour aux projets",
                                                                        Language::En => "Back to projects",
                                                                    }
                                                                }
                                                            }}
                                                        </a>
                                                        <a
                                                            href=edit_url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class=edit_btn_class
                                                        >
                                                            {move || match lang.get() {
                                                                Language::Fr => "Modifier sur Git",
                                                                Language::En => "Edit in Git",
                                                            }}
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
