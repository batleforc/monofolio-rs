use leptos::prelude::*;

use super::{MarkdownNode, render_children};

pub fn render_emphasis(node: MarkdownNode) -> impl IntoView {
    view! { <em class="italic">{render_children(node.children)}</em> }
}
