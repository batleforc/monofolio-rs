use std::collections::HashMap;

use leptos::prelude::*;
use model::StackLayer;
use model::api::DocStackNode;

use crate::i18n::{Translations, use_translations};

pub fn layer_label(t: &Translations, layer: StackLayer) -> &'static str {
    match layer {
        StackLayer::Languages => t.docs_layer_languages,
        StackLayer::Cicd => t.docs_layer_cicd,
        StackLayer::Gitops => t.docs_layer_gitops,
        StackLayer::Applications => t.docs_layer_applications,
        StackLayer::Kubernetes => t.docs_layer_kubernetes,
        StackLayer::Data => t.docs_layer_data,
        StackLayer::Foundation => t.docs_layer_foundation,
    }
}

fn href(handle: &str) -> String {
    format!("/{}", handle.trim_start_matches('/'))
}

/// How a brick relates to the focused one.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Relation {
    Idle,
    Focused,
    Linked,
    Unrelated,
}

fn relation(focused: Option<&DocStackNode>, handle: &str) -> Relation {
    match focused {
        None => Relation::Idle,
        Some(f) if f.handle == handle => Relation::Focused,
        Some(f) if f.depends_on.iter().chain(&f.used_by).any(|h| h == handle) => Relation::Linked,
        // Nothing declared yet: dimming the whole map would look broken.
        Some(f) if f.depends_on.is_empty() && f.used_by.is_empty() => Relation::Idle,
        Some(_) => Relation::Unrelated,
    }
}

/// The docs home's map: one band per layer, each brick a doc page. Focusing a brick
/// lights what it depends on and what uses it.
#[component]
pub fn StackMap(nodes: Vec<DocStackNode>) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let by_handle: StoredValue<HashMap<String, DocStackNode>> = StoredValue::new(
        nodes
            .iter()
            .map(|n| (n.handle.clone(), n.clone()))
            .collect(),
    );
    let focused: RwSignal<Option<String>> = RwSignal::new(None);
    let focused_node = move || {
        focused
            .get()
            .and_then(|h| by_handle.with_value(|m| m.get(&h).cloned()))
    };
    let title_of = move |h: &String| {
        by_handle
            .with_value(|m| m.get(h).map(|n| n.title.clone()))
            .unwrap_or_default()
    };

    let bands = StackLayer::ALL
        .into_iter()
        .filter_map(|layer| {
            let mut bricks: Vec<DocStackNode> =
                nodes.iter().filter(|n| n.layer == Some(layer)).cloned().collect();
            if bricks.is_empty() {
                return None;
            }
            bricks.sort_by_key(|n| n.title.to_lowercase());
            let count = bricks.len();
            Some(view! {
                <li class="grid gap-2 border-b border-foreground/10 px-4 py-3 last:border-b-0 sm:grid-cols-[11rem_minmax(0,1fr)] sm:items-center sm:gap-4">
                    <h3 class="flex items-baseline justify-between gap-3 text-sm font-semibold tracking-wide [font-variant-caps:all-small-caps] text-muted-foreground">
                        {move || layer_label(t.get(), layer)}
                        <span class="font-mono font-normal tabular-nums">{count}</span>
                    </h3>
                    <ul class="flex flex-wrap gap-1.5">
                        {bricks
                            .into_iter()
                            .map(|brick| {
                                let handle = brick.handle.clone();
                                let has_relations = !brick.depends_on.is_empty() || !brick.used_by.is_empty();
                                let h_enter = handle.clone();
                                let h_focus = handle.clone();
                                let class = move || {
                                    let base = "inline-block rounded-sm border px-2 py-1 text-[0.8125rem] leading-tight transition-[color,border-color,background-color,opacity] duration-150";
                                    let state = match relation(focused_node().as_ref(), &handle) {
                                        Relation::Idle => "border-foreground/20 text-foreground/90 hover:border-foreground/50",
                                        Relation::Focused => "border-primary bg-primary/15 text-foreground",
                                        Relation::Linked => "border-accent bg-accent/10 text-foreground",
                                        Relation::Unrelated => "border-foreground/10 text-muted-foreground opacity-50",
                                    };
                                    format!("{base} {state}")
                                };
                                view! {
                                    <li>
                                        <a
                                            href=loc(&href(&brick.handle))
                                            class=class
                                            on:mouseenter=move |_| focused.set(Some(h_enter.clone()))
                                            on:focus=move |_| focused.set(Some(h_focus.clone()))
                                        >
                                            {brick.title}
                                            {has_relations
                                                .then(|| view! { <span aria-hidden="true" class="ml-1.5 inline-block h-1.5 w-1.5 -translate-y-px rounded-full bg-accent"></span> })}
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </li>
            })
        })
        .collect_view();

    let names =
        move |handles: &[String]| handles.iter().map(title_of).collect::<Vec<_>>().join(", ");

    view! {
        <figure class="m-0" on:mouseleave=move |_| focused.set(None)>
            <ol
                aria-label=move || t.get().docs_map_label
                class="rounded border border-foreground/15 bg-[radial-gradient(color-mix(in_oklch,var(--color-foreground)_9%,transparent)_1px,transparent_1px)] [background-size:14px_14px]"
            >
                {bands}
            </ol>
            <figcaption aria-live="polite" class="mt-3 min-h-[3rem] text-sm leading-relaxed text-muted-foreground">
                {move || match focused_node() {
                    None => view! {
                        <p class="[@media(hover:none)]:hidden">{move || t.get().docs_map_hint}</p>
                        <p class="hidden [@media(hover:none)]:block">{move || t.get().docs_map_hint_touch}</p>
                    }
                        .into_any(),
                    Some(node) => {
                        let deps = names(&node.depends_on);
                        let users = names(&node.used_by);
                        view! {
                            <p>
                                <span class="font-medium text-foreground">{node.title.clone()}</span>
                                {(!node.description.is_empty()).then(|| format!(" · {}", node.description))}
                            </p>
                            {(deps.is_empty() && users.is_empty())
                                .then(|| view! { <p>{move || t.get().docs_no_relations}</p> })}
                            <p>
                                {(!deps.is_empty())
                                    .then(|| view! {
                                        <span class="mr-4">
                                            {move || t.get().docs_depends_on} " : "
                                            <span class="text-accent">{deps.clone()}</span>
                                        </span>
                                    })}
                                {(!users.is_empty())
                                    .then(|| view! {
                                        <span>
                                            {move || t.get().docs_used_by} " : "
                                            <span class="text-accent">{users.clone()}</span>
                                        </span>
                                    })}
                            </p>
                        }
                            .into_any()
                    }
                }}
            </figcaption>
        </figure>
    }
}

/// A doc page's place in the stack: the layer strip, then its relations as links.
#[component]
pub fn StackStrip(
    node: DocStackNode,
    #[prop(into)] titles: Signal<HashMap<String, String>>,
) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let Some(layer) = node.layer else {
        return ().into_any();
    };
    let relation_row = move |label: fn(&Translations) -> &'static str, handles: Vec<String>| {
        (!handles.is_empty()).then(|| {
            view! {
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="mr-1 w-full text-sm text-muted-foreground sm:w-24">{move || label(t.get())}</span>
                    {handles
                        .into_iter()
                        .map(|h| {
                            let h_title = h.clone();
                            view! {
                                <a
                                    href=loc(&href(&h))
                                    class="rounded-sm border border-accent/60 px-2 py-0.5 text-[0.8125rem] text-foreground hover:border-accent hover:bg-accent/10 transition-colors"
                                >
                                    {move || titles.with(|m| m.get(&h_title).cloned()).unwrap_or_else(|| h_title.clone())}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            }
        })
    };
    view! {
        <section aria-label=move || t.get().docs_stack_position class="my-8 flex flex-col gap-3 border-y border-foreground/15 py-4">
            <ol class="grid grid-cols-7 gap-1">
                {StackLayer::ALL
                    .into_iter()
                    .map(|l| {
                        let here = l == layer;
                        view! {
                            <li
                                class=if here {
                                    "border-t-2 border-primary pt-1.5 text-[0.7rem] font-semibold text-foreground"
                                } else {
                                    "border-t-2 border-foreground/15 pt-1.5 text-[0.7rem] text-muted-foreground"
                                }
                                aria-current=here.then_some("location")
                            >
                                <span class=if here { "block sm:truncate whitespace-nowrap" } else { "sr-only sm:not-sr-only sm:block sm:truncate" }>
                                    {move || layer_label(t.get(), l)}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            {relation_row(|t| t.docs_depends_on, node.depends_on)}
            {relation_row(|t| t.docs_used_by, node.used_by)}
        </section>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(handle: &str, deps: &[&str], users: &[&str]) -> DocStackNode {
        DocStackNode {
            title: handle.into(),
            handle: handle.into(),
            description: String::new(),
            layer: Some(StackLayer::Applications),
            depends_on: deps.iter().map(|s| s.to_string()).collect(),
            used_by: users.iter().map(|s| s.to_string()).collect(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn relation_marks_both_directions() {
        let f = node("forgejo", &["vault"], &["gitops"]);
        assert_eq!(relation(None, "vault"), Relation::Idle);
        assert_eq!(relation(Some(&f), "forgejo"), Relation::Focused);
        assert_eq!(relation(Some(&f), "vault"), Relation::Linked);
        assert_eq!(relation(Some(&f), "gitops"), Relation::Linked);
        assert_eq!(relation(Some(&f), "kafka"), Relation::Unrelated);
        let lone = node("kafka", &[], &[]);
        assert_eq!(relation(Some(&lone), "vault"), Relation::Idle);
    }
}
