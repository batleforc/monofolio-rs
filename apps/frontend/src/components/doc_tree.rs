use std::collections::HashSet;

use leptos::prelude::*;
use leptos_router::hooks::use_location;
use model::api::{DocSidebarItem, DocSidebarItemKind};

use crate::i18n::use_translations;

/// The wrapper `docs/` folder is skipped: its sections are the tree's first level.
fn tree_roots(nav: Vec<DocSidebarItem>) -> Vec<DocSidebarItem> {
    match <[DocSidebarItem; 1]>::try_from(nav) {
        Ok([only]) if only.kind != DocSidebarItemKind::Markdown => only.children,
        Ok(one) => one.into(),
        Err(many) => many,
    }
}

fn chevron(open: bool) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 16 16"
            class=if open { "h-3.5 w-3.5 rotate-90 transition-transform" } else { "h-3.5 w-3.5 transition-transform" }
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            aria-hidden="true"
        >
            <path d="M6 4l4 4-4 4" />
        </svg>
    }
}

/// The docs tree used by the docs home and the doc pages' sidebar.
pub fn render_doc_tree(
    items: Vec<DocSidebarItem>,
    active_handle: String,
    depth: usize,
    expanded_folders: RwSignal<HashSet<String>>,
) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let mut sorted = items;
    sorted.sort_by_key(|a| a.order);
    let list_class = if depth == 0 {
        "flex flex-col gap-0.5"
    } else {
        "mt-0.5 ml-[0.6875rem] flex flex-col gap-0.5 border-l border-foreground/15 pl-2"
    };

    view! {
        <ul class=list_class>
            {sorted
                .into_iter()
                .map(|item| {
                    let href = loc(&format!("/{}", item.handle.trim_start_matches('/')));
                    let has_children = !item.children.is_empty();
                    let children = item.children.clone();
                    let is_folder_like = item.kind != DocSidebarItemKind::Markdown;
                    let is_active = item.handle == active_handle;
                    let title = item.title.clone();
                    let handle = item.handle.clone();
                    let handle_for_toggle = handle.clone();
                    let handle_for_expanded = handle.clone();
                    let handle_for_icon = handle.clone();
                    let active_handle_next = active_handle.clone();
                    let is_open = move |h: &String| expanded_folders.with(|open| open.contains(h));
                    let link_class = match (is_active, is_folder_like) {
                        (true, _) => "block flex-1 rounded px-1.5 py-1 text-sm font-medium text-foreground bg-primary/10 shadow-[inset_1px_0_0_var(--color-primary)]",
                        (false, true) => "block flex-1 rounded px-1.5 py-1 text-sm text-foreground hover:bg-foreground/5 transition-colors",
                        (false, false) => "block flex-1 rounded px-1.5 py-1 text-sm text-muted-foreground hover:text-foreground hover:bg-foreground/5 transition-colors",
                    };
                    view! {
                        <li>
                            <div class="flex items-center gap-0.5">
                                {if is_folder_like && has_children {
                                    view! {
                                        <button
                                            type="button"
                                            class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground hover:text-foreground hover:bg-foreground/5 transition-colors"
                                            aria-label=title.clone()
                                            aria-expanded=move || is_open(&handle_for_expanded).to_string()
                                            on:click=move |_| {
                                                expanded_folders
                                                    .update(|open| {
                                                        if !open.remove(&handle_for_toggle) {
                                                            open.insert(handle_for_toggle.clone());
                                                        }
                                                    });
                                            }
                                        >
                                            {move || chevron(is_open(&handle_for_icon))}
                                        </button>
                                    }
                                        .into_any()
                                } else {
                                    view! { <span class="inline-flex h-6 w-6 shrink-0"></span> }.into_any()
                                }}
                                {if item.kind == DocSidebarItemKind::Folder {
                                    view! { <span class="block flex-1 px-1.5 py-1 text-sm text-foreground">{title}</span> }
                                        .into_any()
                                } else {
                                    view! {
                                        <a
                                            href=href
                                            class=link_class
                                            aria-current=is_active.then_some("page")
                                        >
                                            {title}
                                        </a>
                                    }
                                        .into_any()
                                }}
                            </div>

                            {move || {
                                (has_children && is_open(&handle))
                                    .then(|| {
                                        render_doc_tree(
                                            children.clone(),
                                            active_handle_next.clone(),
                                            depth.saturating_add(1),
                                            expanded_folders,
                                        )
                                        .into_any()
                                    })
                            }}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// Folders on the path to `active_handle`, to open them in the tree.
pub fn collect_active_path_folders(
    items: &[DocSidebarItem],
    active_handle: &str,
    out: &mut HashSet<String>,
) -> bool {
    for item in items {
        let self_matches = item.handle == active_handle;
        let child_matches = collect_active_path_folders(&item.children, active_handle, out);
        if self_matches || child_matches {
            if !item.children.is_empty() {
                out.insert(item.handle.clone());
            }
            return true;
        }
    }
    false
}

/// Every docs route: the sidebar tree on the left (a disclosure on small screens), the page beside it.
/// `nav` is plain data, rendered once: each page builds its own layout. A reactive `nav` or URL
/// here re-ran the tree while the previous page was disposed on client navigation (panic, endless loading).
#[component]
pub fn DocsLayout(nav: Vec<DocSidebarItem>, children: Children) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let active = use_location()
        .pathname
        .with_untracked(|p| crate::i18n::strip_lang(p).trim_matches('/').to_string());
    let on_home = active == "docs";
    let mut open = HashSet::new();
    collect_active_path_folders(&nav, &active, &mut open);
    // Folders on the path to the current page start open; the reader can toggle any of them.
    let expanded_folders: RwSignal<HashSet<String>> = RwSignal::new(open);
    let roots = tree_roots(nav);

    let sidebar = move || {
        view! {
            <a
                href=loc("/docs")
                class=if on_home {
                    "mb-2 block rounded px-1.5 py-1 text-sm font-medium text-foreground bg-primary/10 shadow-[inset_1px_0_0_var(--color-primary)]"
                } else {
                    "mb-2 block rounded px-1.5 py-1 text-sm font-medium text-foreground hover:bg-foreground/5 transition-colors"
                }
                aria-current=on_home.then_some("page")
            >
                {move || t.get().docs_overview}
            </a>
            {render_doc_tree(roots.clone(), active.clone(), 0, expanded_folders)}
        }
    };

    view! {
        <div class="w-full mx-auto px-5 sm:px-8 2xl:px-16 lg:grid lg:grid-cols-[16rem_minmax(0,1fr)] 2xl:grid-cols-[18rem_minmax(0,1fr)] lg:gap-10">
            <details class="group lg:hidden mt-6 rounded border border-foreground/15">
                <summary class="flex cursor-pointer select-none list-none items-center gap-2 px-4 py-2.5 text-sm text-foreground [&::-webkit-details-marker]:hidden">
                    <svg viewBox="0 0 16 16" class="h-3.5 w-3.5 transition-transform group-open:rotate-90" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
                        <path d="M6 4l4 4-4 4" />
                    </svg>
                    {move || t.get().docs_sidebar_label}
                </summary>
                <nav aria-label=move || t.get().docs_sidebar_label class="max-h-[60svh] overflow-auto border-t border-foreground/15 p-3">
                    {sidebar.clone()()}
                </nav>
            </details>
            <nav
                aria-label=move || t.get().docs_sidebar_label
                class="hidden lg:block sticky top-14 self-start max-h-[calc(100svh-3.5rem)] overflow-auto border-r border-foreground/15 py-10 pr-4"
            >
                {sidebar()}
            </nav>
            <div class="min-w-0 py-10">{children()}</div>
        </div>
    }
}
