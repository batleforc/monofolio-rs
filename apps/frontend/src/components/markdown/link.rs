use leptos::prelude::*;

use super::{MarkdownNode, render_children};

pub fn render_link(node: MarkdownNode) -> impl IntoView {
    let href = node
        .attrs
        .get("url")
        .or_else(|| node.attrs.get("href"))
        .cloned()
        .unwrap_or_default();
    let title = node.attrs.get("title").cloned();
    // Links between pages keep the reader in the language they chose.
    let href = crate::i18n::use_localize()(&href);

    view! {
        <a
            href=href
            title=title
            class="text-primary hover:text-foreground underline underline-offset-2 break-words"
        >
            {render_children(node.children)}
        </a>
    }
}
