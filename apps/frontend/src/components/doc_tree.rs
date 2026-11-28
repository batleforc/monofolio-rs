use std::collections::HashSet;

use leptos::prelude::*;
use model::api::{DocSidebarItem, DocSidebarItemKind};

/// The docs tree used by the docs index and the doc pages' sidebar.
pub fn render_doc_tree(
    items: Vec<DocSidebarItem>,
    active_handle: String,
    depth: usize,
    expanded_folders: RwSignal<HashSet<String>>,
) -> impl IntoView {
    let mut sorted = items;
    sorted.sort_by_key(|a| a.order);

    view! {
        <ul class="flex flex-col gap-1.5">
            {sorted
                .into_iter()
                .map(|item| {
                    let indent = match depth {
                        0 => "",
                        1 => "ms-2",
                        2 => "ms-4",
                        3 => "ms-6",
                        _ => "ms-8",
                    };
                    let href = format!("/{}", item.handle.trim_start_matches('/'));
                    let has_children = !item.children.is_empty();
                    let children = item.children.clone();
                    let is_folder = item.kind == DocSidebarItemKind::Folder;
                    let is_folder_with_index = item.kind == DocSidebarItemKind::FolderWithIndex;
                    let is_folder_like = is_folder || is_folder_with_index;
                    let is_active = item.handle == active_handle;
                    let title = item.title.clone();
                    let handle = item.handle.clone();
                    let handle_for_toggle = handle.clone();
                    let handle_for_open = handle.clone();
                    let handle_for_expanded = handle.clone();
                    let active_handle_next = active_handle.clone();
                    view! {
                        <li class=indent>
                            <div class="flex items-center gap-2">
                                {if is_folder_like && has_children {
                                    view! {
                                        <button
                                            type="button"
                                            class="inline-flex h-6 w-6 items-center justify-center rounded border border-border text-muted-foreground hover:text-foreground hover:border-foreground/30 transition-colors"
                                            aria-label=title.clone()
                                            aria-expanded=move || {
                                                (depth == 0
                                                    || expanded_folders
                                                        .with(|open| open.contains(&handle_for_expanded)))
                                                    .to_string()
                                            }
                                            on:click=move |_| {
                                                if depth == 0 {
                                                    return;
                                                }
                                                expanded_folders
                                                    .update(|open| {
                                                        if open.contains(&handle_for_toggle) {
                                                            open.remove(&handle_for_toggle);
                                                        } else {
                                                            open.insert(handle_for_toggle.clone());
                                                        }
                                                    });
                                            }
                                        >
                                            <span aria-hidden="true">
                                                {move || {
                                                    if depth == 0
                                                        || expanded_folders
                                                            .with(|open| open.contains(&handle_for_open))
                                                    {
                                                        "▾"
                                                    } else {
                                                        "▸"
                                                    }
                                                }}
                                            </span>
                                        </button>
                                    }
                                        .into_any()
                                } else {
                                    view! { <span class="inline-flex h-6 w-6"></span> }.into_any()
                                }}
                                {if is_folder_with_index {
                                    view! {
                                        <a
                                            href=href
                                            class=if is_active {
                                                "text-sm font-semibold text-primary underline"
                                            } else {
                                                "text-sm font-semibold text-foreground hover:text-primary transition-colors"
                                            }
                                        >
                                            {title.clone()}
                                        </a>
                                    }
                                        .into_any()
                                } else if is_folder {
                                    view! {
                                        <span class="text-xs uppercase tracking-wide text-muted-foreground">
                                            {title}
                                        </span>
                                    }
                                        .into_any()
                                } else {
                                    view! {
                                        <a
                                            href=href
                                            class=if is_active {
                                                "text-sm font-semibold text-primary underline"
                                            } else {
                                                "text-sm font-medium text-primary hover:text-foreground underline-offset-2 hover:underline"
                                            }
                                        >
                                            {title}
                                        </a>
                                    }
                                        .into_any()
                                }}
                            </div>

                            {move || {
                                let is_open = depth == 0
                                    || expanded_folders.with(|open| open.contains(&handle));
                                if has_children && is_open {
                                    view! {
                                        <div class="mt-2">
                                            {render_doc_tree(
                                                children.clone(),
                                                active_handle_next.clone(),
                                                depth + 1,
                                                expanded_folders,
                                            )}
                                        </div>
                                    }
                                        .into_any()
                                } else {
                                    ().into_any()
                                }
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
