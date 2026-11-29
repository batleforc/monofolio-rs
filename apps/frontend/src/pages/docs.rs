use leptos::prelude::*;

use crate::components::doc_tree::DocsLayout;
use crate::components::stack_map::StackMap;
use crate::date_utils::format_display_date;
use crate::i18n::{use_language, use_translations};
use crate::seo::StaticPageSeo;
use crate::services::api;
use model::api::DocStackNode;

// shortcut: the reading paths point at fixed pages; move them to docs/index.md front matter when they change often.
const PATH_WORK: &str = "/docs/project/weebogitops";
const PATH_REPRODUCE: &str = "/docs/project/weebogitops/git/1-setup-forgejo";
const LATEST_COUNT: usize = 5;

fn latest(nodes: &[DocStackNode]) -> Vec<DocStackNode> {
    let mut out = nodes.to_vec();
    // ISO 8601 strings: lexical order is date order (offsets differ by at most hours).
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    out.truncate(LATEST_COUNT);
    out
}

#[component]
pub fn DocsReferencePage() -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let lang = use_language();
    let nav_res = Resource::new(|| (), |_| api::doc_nav());
    let stack_res = Resource::new(|| (), |_| api::doc_stack());

    let rail_link = "text-foreground underline decoration-foreground/30 underline-offset-4 hover:decoration-primary transition-colors";

    view! {
        <StaticPageSeo
            title=move || t.get().seo_docs_title
            description=move || t.get().seo_docs_description
            path="/docs"
        />
        <Suspense fallback=move || view! { <p class="px-5 py-10 text-sm text-muted-foreground">{move || t.get().docs_loading}</p> }>
        {move || {
            let nav = nav_res.get().flatten().unwrap_or_default();
            view! {
        <DocsLayout nav=nav>
            <div class="grid gap-10 xl:grid-cols-[minmax(0,1fr)_15rem]">
                <div class="min-w-0">
                    <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-balance">
                        {move || t.get().docs_title}
                    </h1>
                    <p class="mt-3 mb-8 max-w-[60ch] text-muted-foreground">{move || t.get().docs_subtitle}</p>
                    <Suspense fallback=move || view! { <p class="text-sm text-muted-foreground">{move || t.get().docs_loading}</p> }>
                        {move || {
                            let nodes = stack_res.get().flatten().unwrap_or_default();
                            if nodes.iter().all(|n| n.layer.is_none()) {
                                view! { <p class="text-sm text-muted-foreground">{move || t.get().docs_empty_label}</p> }.into_any()
                            } else {
                                view! { <StackMap nodes=nodes /> }.into_any()
                            }
                        }}
                    </Suspense>
                </div>

                <aside class="flex flex-col gap-8 text-sm xl:pt-2">
                    <section>
                        <h2 class="mb-3 border-b border-foreground/15 pb-2 font-semibold">{move || t.get().docs_paths_title}</h2>
                        <ul class="flex flex-col gap-4">
                            <li>
                                <p class="text-muted-foreground">{move || t.get().docs_path_work}</p>
                                <a href=loc(PATH_WORK) class=rail_link>"Weebo GitOps"</a>
                            </li>
                            <li>
                                <p class="text-muted-foreground">{move || t.get().docs_path_find}</p>
                                <p class="text-foreground/75">{move || t.get().docs_path_find_hint}</p>
                            </li>
                            <li>
                                <p class="text-muted-foreground">{move || t.get().docs_path_reproduce}</p>
                                <a href=loc(PATH_REPRODUCE) class=rail_link>"Forgejo : 1. Mise en place"</a>
                            </li>
                        </ul>
                    </section>
                    <section>
                        <h2 class="mb-3 border-b border-foreground/15 pb-2 font-semibold">{move || t.get().docs_latest_title}</h2>
                        <Suspense fallback=|| ()>
                            <ul class="flex flex-col gap-3">
                                {move || {
                                    latest(&stack_res.get().flatten().unwrap_or_default())
                                        .into_iter()
                                        .map(|n| {
                                            let date = format_display_date(&n.updated_at, lang.get());
                                            view! {
                                                <li>
                                                    <a href=loc(&format!("/{}", n.handle)) class=rail_link>{n.title}</a>
                                                    <p class="font-mono text-xs tabular-nums text-muted-foreground">{date}</p>
                                                </li>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </ul>
                        </Suspense>
                    </section>
                </aside>
            </div>
        </DocsLayout>
            }
        }}
        </Suspense>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_keeps_the_most_recent_first() {
        let node = |h: &str, d: &str| DocStackNode {
            title: h.into(),
            handle: h.into(),
            description: String::new(),
            layer: None,
            depends_on: vec![],
            used_by: vec![],
            updated_at: d.into(),
        };
        let nodes: Vec<_> = (0..7)
            .map(|i| node(&format!("p{i}"), &format!("2026-05-0{i}T00:00:00+02:00")))
            .collect();
        let got: Vec<String> = latest(&nodes).into_iter().map(|n| n.handle).collect();
        assert_eq!(got, vec!["p6", "p5", "p4", "p3", "p2"]);
    }
}
