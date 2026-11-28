use leptos::prelude::*;

use super::MarkdownNode;
use crate::i18n::use_translations;

fn extract_code_title(raw: &str) -> Option<String> {
    for key in ["title=\"", "title='"] {
        if let Some(start) = raw.find(key) {
            let quote = key.chars().last().unwrap_or('"');
            let rest = raw
                .get(start.saturating_add(key.len())..)
                .unwrap_or_default();
            if let Some(value) = rest.split(quote).next().filter(|_| rest.contains(quote)) {
                let value = value.trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }

    // Support compact form: title=MySnippet
    if let Some(start) = raw.find("title=") {
        let tail = raw
            .get(start.saturating_add("title=".len())..)
            .unwrap_or_default();
        let word = tail.split(char::is_whitespace).next().unwrap_or_default();
        let value = word.trim_matches(|c| c == '{' || c == '}' || c == '"' || c == '\'');
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }

    None
}

fn clean_language(raw: &str) -> String {
    raw.split(|c: char| c.is_whitespace() || c == '{' || c == '}')
        .find(|part| !part.trim().is_empty() && !part.starts_with("title="))
        .unwrap_or("txt")
        .trim()
        .to_lowercase()
}

fn append_code_text(nodes: &[MarkdownNode], out: &mut String) {
    for child in nodes {
        match child.kind.as_str() {
            "text" | "code" | "html" => out.push_str(&child.text),
            "soft_break" | "hard_break" => out.push('\n'),
            _ => append_code_text(&child.children, out),
        }
    }
}

pub fn render_code_block(node: MarkdownNode) -> impl IntoView {
    let raw_language = node.attrs.get("language").cloned().unwrap_or_default();
    let language = clean_language(&raw_language);
    let title = node
        .attrs
        .get("title")
        .cloned()
        .or_else(|| extract_code_title(&raw_language));

    let code_class = if language.is_empty() {
        "language-text".to_string()
    } else {
        format!("language-{}", language)
    };

    let mut code_text = if node.text.is_empty() {
        String::new()
    } else {
        node.text.clone()
    };
    if code_text.is_empty() {
        append_code_text(&node.children, &mut code_text);
    }

    let copied = RwSignal::new(false);
    let t = use_translations();
    #[cfg(not(feature = "ssr"))]
    let copy_text = code_text.clone();

    #[cfg(not(feature = "ssr"))]
    let on_copy = move |_| {
        let copy_text = copy_text.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Some(window) = web_sys::window() else {
                return;
            };
            let promise = window.navigator().clipboard().write_text(&copy_text);
            if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
                copied.set(true);
                set_timeout(move || copied.set(false), std::time::Duration::from_secs(2));
            }
        });
    };

    #[cfg(feature = "ssr")]
    let on_copy = move |_| {};

    // After hydration: highlight with the Shiki bundle, loaded on the first page that has code.
    // A <script src> tag rather than eval, which the production CSP forbids.
    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| highlight_code_blocks());

    view! {
        <div class="mb-4 border border-border rounded-lg overflow-hidden">
            <div class="px-3 py-2 bg-muted/60 border-b border-border flex items-center justify-between gap-3">
                <div class="flex items-center gap-2 min-w-0">
                    <span class="text-[0.65rem] uppercase tracking-wider font-mono px-2 py-0.5 rounded bg-background border border-border text-muted-foreground">
                        {language.clone()}
                    </span>
                    {title
                        .as_ref()
                        .map(|value| {
                            view! {
                                <span class="text-xs text-foreground/90 truncate">
                                    {value.clone()}
                                </span>
                            }
                        })}
                </div>
                <button
                    type="button"
                    on:click=on_copy
                    aria-live="polite"
                    class="text-xs px-2 py-1 rounded border border-border text-muted-foreground hover:text-foreground hover:border-foreground/30 transition-colors"
                >
                    {move || if copied.get() { t.get().code_copied } else { t.get().code_copy }}
                </button>
            </div>

            <pre data-language=language class="mb-0 bg-muted rounded-b-lg p-4 overflow-x-auto">
                <code class=code_class>{code_text}</code>
            </pre>
        </div>
    }
}

#[cfg(not(feature = "ssr"))]
fn highlight_code_blocks() {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return;
    };
    // The bundle defines window.__mfHighlightAll and runs it once when it loads.
    if let Ok(highlight) = js_sys::Reflect::get(&window, &"__mfHighlightAll".into()) {
        if let Ok(highlight) = highlight.dyn_into::<js_sys::Function>() {
            if let Err(err) = highlight.call0(&window) {
                // Highlighting is cosmetic: the code stays readable unstyled.
                leptos::logging::warn!("code highlight failed: {err:?}");
            }
            return;
        }
    }
    let Some(document) = window.document() else {
        return;
    };
    if document.get_element_by_id("mf-shiki").is_some() {
        return;
    }
    let (Ok(script), Some(head)) = (document.create_element("script"), document.head()) else {
        return;
    };
    script.set_id("mf-shiki");
    // Highlighting is cosmetic: on failure the code stays readable unstyled.
    if let Err(err) = script.set_attribute("src", "/assets/js/shiki.bundle.js") {
        leptos::logging::warn!("shiki script src: {err:?}");
        return;
    }
    if let Err(err) = head.append_child(&script) {
        leptos::logging::warn!("shiki script append: {err:?}");
    }
}
