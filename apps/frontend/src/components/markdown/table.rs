use leptos::prelude::*;

use super::{MarkdownNode, render_children};

fn render_cells(row: MarkdownNode, header: bool) -> impl IntoView {
    row.children
        .into_iter()
        .map(|cell| {
            let content = render_children(cell.children);
            if header {
                view! { <th scope="col" class="px-3 py-2 text-left font-semibold">{content}</th> }
                    .into_any()
            } else {
                view! { <td class="px-3 py-2 align-top">{content}</td> }.into_any()
            }
        })
        .collect_view()
}

pub fn render_table(node: MarkdownNode) -> impl IntoView {
    // The parser gives the header cells directly under `table_head`, then one `table_row` per line.
    let (head, body): (Vec<_>, Vec<_>) = node
        .children
        .into_iter()
        .partition(|child| child.kind == "table_head");
    view! {
        // Focusable so a keyboard user can scroll a table wider than the screen.
        <div tabindex="0" class="mb-4 overflow-x-auto border border-border rounded">
            <table class="w-full text-sm">
                <thead class="border-b border-border bg-foreground/5">
                    {head
                        .into_iter()
                        .map(|row| view! { <tr>{render_cells(row, true)}</tr> })
                        .collect_view()}
                </thead>
                <tbody>
                    {body
                        .into_iter()
                        .map(|row| {
                            view! {
                                <tr class="border-b border-border last:border-0">
                                    {render_cells(row, false)}
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
}
