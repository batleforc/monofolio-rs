use leptos::prelude::*;

use super::{MarkdownNode, render_children};

pub fn render_paragraph(node: MarkdownNode) -> impl IntoView {
    let class = "mb-4 leading-relaxed";
    // An image renders as <figure>, which a <p> cannot hold: the browser would close
    // the <p> early and hydration would no longer find the server's DOM.
    if node.children.iter().any(|child| child.kind == "image") {
        return view! { <div class=class>{render_children(node.children)}</div> }.into_any();
    }
    view! { <p class=class>{render_children(node.children)}</p> }.into_any()
}
