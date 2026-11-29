//! One function per `/api/v1` endpoint, the only place that knows where data comes from.
//!
//! On the server each one answers from the in-memory data (no HTTP round trip); in the
//! browser it fetches the endpoint. Wrapped in a `Resource`, the server value is serialised
//! into the page, so hydration does not fetch again: only client-side navigation does.
//!
//! The server branch reads the context before returning the future, because a resource
//! fetcher's future may be polled outside the reactive owner.

use std::future::Future;

use model::api::{
    BlogSidebarEntry, DocSidebarItem, DocStackNode, HomeResponse, PageResponse, ProjectSummary,
    SearchEntry, TechnologyMindmapNode,
};

/// `/api/v1/home`
pub fn home() -> impl Future<Output = Option<HomeResponse>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value =
            leptos::prelude::with_context::<std::sync::Arc<api::store::Content>, _>(|content| {
                HomeResponse::from(content.home.clone())
            });
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/home".to_string())
}

/// `/api/v1/page/{handle}`: a visible blog post or doc page.
pub fn page(
    handle: String,
    lang: model::ContentLang,
) -> impl Future<Output = Option<PageResponse>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(|db| {
            api::page::find_page(db, &handle).map(|entry| PageResponse::localized(entry, lang))
        })
        .flatten();
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch(format!(
        "/api/v1/page/{}?lang={}",
        handle.trim_matches('/'),
        lang.as_str()
    ))
}

/// `/api/v1/nav/blog`
pub fn blog_nav() -> impl Future<Output = Option<Vec<BlogSidebarEntry>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_blog_nav);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/nav/blog".to_string())
}

/// `/api/v1/nav/doc`
pub fn doc_nav() -> impl Future<Output = Option<Vec<DocSidebarItem>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_doc_sidebar);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/nav/doc".to_string())
}

/// `/api/v1/nav/doc-stack`
pub fn doc_stack() -> impl Future<Output = Option<Vec<DocStackNode>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_doc_stack);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/nav/doc-stack".to_string())
}

/// `/api/v1/nav/projects`
pub fn projects_nav() -> impl Future<Output = Option<Vec<ProjectSummary>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_projects_nav);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/nav/projects".to_string())
}

/// `/api/v1/nav/technologies`
pub fn technology_mindmap() -> impl Future<Output = Option<Vec<TechnologyMindmapNode>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_technology_mindmap);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/nav/technologies".to_string())
}

/// `/api/v1/search`
#[cfg_attr(
    feature = "ssr",
    expect(dead_code, reason = "loaded lazily, in the browser only")
)]
pub fn search_index() -> impl Future<Output = Option<Vec<SearchEntry>>> + Send {
    #[cfg(feature = "ssr")]
    {
        let value = with_db(api::nav::build_search_index);
        async move { value }
    }
    #[cfg(not(feature = "ssr"))]
    fetch("/api/v1/search".to_string())
}

#[cfg(feature = "ssr")]
fn with_db<T>(build: impl FnOnce(&model::ContentDatabase) -> T) -> Option<T> {
    leptos::prelude::with_context::<std::sync::Arc<api::store::Content>, _>(|content| {
        build(&content.db)
    })
}

/// GET `url` and decode its JSON body; `None` on any network, status or decoding error.
#[cfg(not(feature = "ssr"))]
fn fetch<T>(url: String) -> impl Future<Output = Option<T>> + Send
where
    T: serde::de::DeserializeOwned + Send + 'static,
{
    // gloo futures are not Send, which `Resource` requires: run the request on the
    // local executor and hand the result back through a Send channel.
    let (tx, rx) = futures::channel::oneshot::channel::<Option<T>>();
    wasm_bindgen_futures::spawn_local(async move {
        let value = async {
            let resp = gloo_net::http::Request::get(&url).send().await.ok()?;
            if !resp.ok() {
                return None;
            }
            resp.json::<T>().await.ok()
        }
        .await;
        // Err means the caller dropped its future (navigated away): nobody to deliver to.
        if tx.send(value).is_err() {
            leptos::logging::debug_warn!("api: response dropped, its caller is gone");
        }
    });
    async move { rx.await.ok().flatten() }
}
