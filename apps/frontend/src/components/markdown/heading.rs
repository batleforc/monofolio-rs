use leptos::prelude::*;

use super::{MarkdownNode, extract_text, heading_anchor_id, render_children, slugify};

pub fn render_heading(node: MarkdownNode) -> impl IntoView {
    let level = node
        .attrs
        .get("level")
        .and_then(|l| l.parse::<u8>().ok())
        .unwrap_or(1);

    let base_id = node
        .attrs
        .get("id")
        .cloned()
        .unwrap_or_else(|| slugify(&extract_text(&node.children)));
    let id = heading_anchor_id(&base_id);

    let href = format!("#{id}");
    let children = render_children(node.children);

    let anchor_class = "anchor-link opacity-0 group-hover:opacity-100 transition-opacity ml-2 text-muted-foreground hover:text-foreground no-underline";

    match level {
        // The page title (PageTitle) is the route's only <h1>; markdown `#` and `##` both become <h2>.
        // Anchors are a mouse shortcut: hidden from screen readers and out of the tab order (RGAA 7.1).
        1 | 2 => view! {
            <h2 id=id.clone() class="group text-2xl font-bold text-balance mt-10 mb-3">
                {children}
                <a href=href class=anchor_class aria-hidden="true" tabindex="-1">
                    "#"
                </a>
            </h2>
        }
        .into_any(),
        3 => view! {
            <h3 id=id.clone() class="group text-xl font-bold text-balance mt-8 mb-2">
                {children}
                <a href=href class=anchor_class aria-hidden="true" tabindex="-1">
                    "#"
                </a>
            </h3>
        }
        .into_any(),
        4 => view! {
            <h4 id=id.clone() class="group text-lg font-bold text-balance mt-6 mb-2">
                {children}
                <a href=href class=anchor_class aria-hidden="true" tabindex="-1">
                    "#"
                </a>
            </h4>
        }
        .into_any(),
        5 => view! {
            <h5 id=id.clone() class="group text-base font-bold mt-3 mb-2">
                {children}
                <a href=href class=anchor_class aria-hidden="true" tabindex="-1">
                    "#"
                </a>
            </h5>
        }
        .into_any(),
        _ => view! {
            <h6 id=id.clone() class="group text-sm font-bold mt-3 mb-2">
                {children}
                <a href=href class=anchor_class aria-hidden="true" tabindex="-1">
                    "#"
                </a>
            </h6>
        }
        .into_any(),
    }
}
