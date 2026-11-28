use leptos::prelude::*;

use super::{MarkdownNode, render_children};

pub fn render_strong(node: MarkdownNode) -> impl IntoView {
    view! { <strong class="font-bold">{render_children(node.children)}</strong> }
}
