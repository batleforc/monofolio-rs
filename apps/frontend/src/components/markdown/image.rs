use leptos::prelude::*;

use super::MarkdownNode;

pub fn render_image(node: MarkdownNode) -> impl IntoView {
    let src = node
        .attrs
        .get("url")
        .or_else(|| node.attrs.get("src"))
        .cloned()
        .unwrap_or_default();
    let alt = node.attrs.get("alt").cloned().unwrap_or_default();
    let title = node.attrs.get("title").cloned();
    let is_mermaid = src.contains("/public/mermaid/") || src.contains("/mermaid/");

    let figure_class = if is_mermaid {
        "mb-6 rounded-lg border border-border/70 bg-card/60 p-3 overflow-x-auto focus-visible:outline-2 focus-visible:outline-primary"
    } else {
        "mb-4"
    };

    let image_class = if is_mermaid {
        "block h-auto max-w-none rounded"
    } else {
        "rounded-lg max-w-full h-auto"
    };

    // A wide diagram scrolls sideways: focusable so the keyboard can scroll it (RGAA 7.3).
    let scroll_tabindex = is_mermaid.then_some("0");
    let scroll_label = is_mermaid.then(|| alt.clone());

    view! {
        <figure class=figure_class tabindex=scroll_tabindex aria-label=scroll_label>
            <img
                src=src
                alt=alt.clone()
                title=title
                class=image_class
                loading="lazy"
                decoding="async"
            />
            {if !alt.is_empty() {
                view! { <figcaption aria-hidden="true" class="text-xs text-muted-foreground mt-1">{alt}</figcaption> }
                    .into_any()
            } else {
                ().into_any()
            }}
        </figure>
    }
}
