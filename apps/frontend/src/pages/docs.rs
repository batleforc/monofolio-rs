use std::collections::HashSet;

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::components::doc_tree::{collect_active_path_folders, render_doc_tree};
use crate::components::ui::{Card, PageTitle, SectionInner};
use crate::i18n::{use_language, Language};
use crate::seo::StaticPageSeo;
use crate::services::api;
use model::api::{DocSidebarItem, DocSidebarItemKind};

fn collect_index_entries(items: &[DocSidebarItem], out: &mut Vec<DocSidebarItem>) {
    for item in items {
        if item.kind == DocSidebarItemKind::Markdown {
            out.push(item.clone());
        }
        collect_index_entries(&item.children, out);
    }
}

fn collect_folder_with_index_sections(
    items: &[DocSidebarItem],
    out: &mut Vec<(DocSidebarItem, Vec<DocSidebarItem>)>,
) {
    for item in items {
        if item.kind == DocSidebarItemKind::FolderWithIndex {
            let mut entries = Vec::new();
            collect_index_entries(&item.children, &mut entries);
            entries.sort_by_key(|a| a.order);
            out.push((item.clone(), entries));
        }
        collect_folder_with_index_sections(&item.children, out);
    }
}

#[component]
pub fn DocsReferencePage() -> impl IntoView {
    let location = use_location();
    let lang = use_language();
    let docs_nav_res = Resource::new(|| (), |_| api::doc_nav());
    let docs_nav = Signal::derive(move || docs_nav_res.get().flatten().unwrap_or_default());
    let expanded_folders: RwSignal<HashSet<String>> = RwSignal::new(HashSet::new());

    // Effects only run in the browser.
    Effect::new(move |_| {
        let handle = location.pathname.get().trim_start_matches('/').to_string();
        let nav_data = docs_nav.get();
        if !handle.starts_with("docs/") && handle != "docs" {
            expanded_folders.set(HashSet::new());
            return;
        }

        let mut open = HashSet::new();
        collect_active_path_folders(&nav_data, &handle, &mut open);
        expanded_folders.set(open);
    });

    let title = move || match lang.get() {
        Language::Fr => "Documentation",
        Language::En => "Documentation",
    };

    let subtitle = move || match lang.get() {
        Language::Fr => "Guides et références techniques, organisés par section.",
        Language::En => "Technical guides and references, organised by section.",
    };

    let empty_label = move || match lang.get() {
        Language::Fr => "Aucune documentation publiée pour le moment.",
        Language::En => "No documentation published yet.",
    };

    let sidebar_label = move || match lang.get() {
        Language::Fr => "Navigation docs",
        Language::En => "Docs navigation",
    };

    let index_label = move || match lang.get() {
        Language::Fr => "Index rapide",
        Language::En => "Quick index",
    };

    let index_hint = move || match lang.get() {
        Language::Fr => "Accès direct aux sections qui ont une page d'index.",
        Language::En => "Jump straight to sections that have an index page.",
    };

    let index_empty = move || match lang.get() {
        Language::Fr => "Aucune section avec page d'index pour le moment.",
        Language::En => "No section with an index page yet.",
    };

    view! {
        <StaticPageSeo
            title="Documentation | Maxime Leriche"
            description="Index de la documentation technique et navigation rapide."
            path="/docs"
        />
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <SectionInner>
                <PageTitle>{move || title()}</PageTitle>
                <p class="text-muted-foreground mb-6">{move || subtitle()}</p>

                <Suspense fallback=move || {
                    view! {
                        <Card class="p-5">
                            <p class="text-sm text-muted-foreground">
                                {move || match lang.get() {
                                    Language::Fr => "Chargement de la documentation...",
                                    Language::En => "Loading documentation...",
                                }}
                            </p>
                        </Card>
                    }
                }>
                {move || {
                    if docs_nav.get().is_empty() {
                        return view! {
                            <Card class="p-5">
                                <p class="text-sm text-muted-foreground">{move || empty_label()}</p>
                            </Card>
                        }
                            .into_any();
                    }
                    let nav_data = docs_nav.get();
                    let mut index_sections: Vec<(DocSidebarItem, Vec<DocSidebarItem>)> = Vec::new();
                    collect_folder_with_index_sections(&nav_data, &mut index_sections);
                    let nav_data_for_mobile = nav_data.clone();
                    let nav_data_for_desktop = nav_data.clone();
                    let index_sections_for_mobile = index_sections.clone();

                    view! {
                        <div class="lg:hidden sticky top-14 z-40 mb-4">
                            <Card class="p-2 border-border/80 bg-background/95 backdrop-blur-md">
                                <div class="grid grid-cols-2 gap-2">
                                    <details>
                                        <summary class="list-none cursor-pointer select-none rounded border border-border px-3 py-2 text-xs font-mono uppercase tracking-widest text-muted-foreground hover:text-foreground hover:border-primary/40 transition-colors">
                                            {move || sidebar_label()}
                                        </summary>
                                        <div class="mt-2 rounded border border-border p-3 max-h-[55svh] overflow-auto">
                                            {move || {
                                                render_doc_tree(
                                                        nav_data_for_mobile.clone(),
                                                        location
                                                            .pathname
                                                            .get()
                                                            .trim_start_matches('/')
                                                            .to_string(),
                                                        0,
                                                        expanded_folders,
                                                    )
                                                    .into_any()
                                            }}
                                        </div>
                                    </details>

                                    <details>
                                        <summary class="list-none cursor-pointer select-none rounded border border-border px-3 py-2 text-xs font-mono uppercase tracking-widest text-muted-foreground hover:text-foreground hover:border-primary/40 transition-colors">
                                            {move || index_label()}
                                        </summary>
                                        <div class="mt-2 rounded border border-border p-3 max-h-[55svh] overflow-auto">
                                            {if index_sections_for_mobile.is_empty() {
                                                view! {
                                                    <p class="text-sm text-muted-foreground">
                                                        {move || index_empty()}
                                                    </p>
                                                }
                                                    .into_any()
                                            } else {
                                                view! {
                                                    <div class="flex flex-col gap-4">
                                                        {index_sections_for_mobile
                                                            .clone()
                                                            .into_iter()
                                                            .map(|(section, entries)| {
                                                                let section_href = format!(
                                                                    "/{}",
                                                                    section.handle.trim_start_matches('/'),
                                                                );
                                                                let section_title = section.title.clone();
                                                                view! {
                                                                    <div>
                                                                        <a
                                                                            href=section_href
                                                                            class="text-sm font-semibold text-foreground hover:text-primary transition-colors"
                                                                        >
                                                                            {section_title}
                                                                        </a>
                                                                        <div class="grid grid-cols-1 gap-1 mt-2">
                                                                            {entries
                                                                                .into_iter()
                                                                                .take(16)
                                                                                .map(|item| {
                                                                                    let href = format!(
                                                                                        "/{}",
                                                                                        item.handle.trim_start_matches('/'),
                                                                                    );
                                                                                    let label = item.title.clone();
                                                                                    view! {
                                                                                        <a
                                                                                            href=href
                                                                                            class="text-sm text-primary hover:text-foreground underline-offset-2 hover:underline truncate"
                                                                                        >
                                                                                            {label}
                                                                                        </a>
                                                                                    }
                                                                                })
                                                                                .collect_view()}
                                                                        </div>
                                                                    </div>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                }
                                                    .into_any()
                                            }}
                                        </div>
                                    </details>
                                </div>
                            </Card>
                        </div>

                        <div class="grid grid-cols-1 lg:grid-cols-[18rem_1fr] gap-5">
                            <aside class="hidden lg:block lg:sticky lg:top-16 self-start">
                                <Card class="p-4 max-h-[calc(100svh-6rem)] overflow-auto">
                                    <p class="text-xs uppercase tracking-widest font-mono text-muted-foreground mb-3">
                                        {move || sidebar_label()}
                                    </p>
                                    {move || {
                                        render_doc_tree(
                                                nav_data_for_desktop.clone(),
                                                location
                                                    .pathname
                                                    .get()
                                                    .trim_start_matches('/')
                                                    .to_string(),
                                                0,
                                                expanded_folders,
                                            )
                                            .into_any()
                                    }}
                                </Card>
                            </aside>

                            <Card class="p-5">
                                <p class="text-sm font-semibold">{move || index_label()}</p>
                                <p class="text-xs text-muted-foreground mt-1 mb-4">
                                    {move || index_hint()}
                                </p>

                                {if index_sections.is_empty() {
                                    view! {
                                        <p class="text-sm text-muted-foreground">
                                            {move || index_empty()}
                                        </p>
                                    }
                                        .into_any()
                                } else {
                                    view! {
                                        <div class="flex flex-col gap-5">
                                            {index_sections
                                                .into_iter()
                                                .map(|(section, entries)| {
                                                    let section_href = format!(
                                                        "/{}",
                                                        section.handle.trim_start_matches('/'),
                                                    );
                                                    let section_title = section.title.clone();
                                                    view! {
                                                        <div>
                                                            <a
                                                                href=section_href
                                                                class="text-sm font-semibold text-foreground hover:text-primary transition-colors"
                                                            >
                                                                {section_title}
                                                            </a>
                                                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 mt-2">
                                                                {entries
                                                                    .into_iter()
                                                                    .take(24)
                                                                    .map(|item| {
                                                                        let href = format!(
                                                                            "/{}",
                                                                            item.handle.trim_start_matches('/'),
                                                                        );
                                                                        let label = item.title.clone();
                                                                        view! {
                                                                            <a
                                                                                href=href
                                                                                class="text-sm text-primary hover:text-foreground underline-offset-2 hover:underline truncate"
                                                                            >
                                                                                {label}
                                                                            </a>
                                                                        }
                                                                    })
                                                                    .collect_view()}
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }
                                        .into_any()
                                }}
                            </Card>
                        </div>
                    }
                        .into_any()
                }}
                </Suspense>
            </SectionInner>
        </section>
    }
}
