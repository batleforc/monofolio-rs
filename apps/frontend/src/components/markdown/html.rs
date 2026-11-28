use leptos::prelude::*;

use super::MarkdownNode;

/// Raw HTML from markdown is never injected (XSS): comments are dropped, anything
/// else is shown as escaped text so the author sees it was not rendered.
pub fn render_html(node: MarkdownNode) -> impl IntoView {
    let text = node.text.trim();
    (!text.is_empty() && !text.starts_with("<!--")).then(|| node.text.clone())
}
