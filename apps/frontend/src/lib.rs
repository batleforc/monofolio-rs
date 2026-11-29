#![recursion_limit = "512"]
use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title, provide_meta_context};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

mod components;
mod date_utils;
mod i18n;
mod media;
mod pages;
mod seo;
mod services;

use components::{footer::SiteFooter, navbar::NavBar};
use i18n::{provide_i18n, use_language, use_translations};
use pages::{
    about::AboutPage, blog::BlogReferencePage, contact::ContactPage, content::ContentHandlePage,
    docs::DocsReferencePage, home::HomePage, not_found::NotFoundPage, projects::ProjectsPage,
    teapot::TeapotPage, technologies::TechnologiesPage,
};

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}

/// Root application component.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text="Maxime Leriche - Portfolio" />
        <Meta name="apple-mobile-web-app-title" content="Maxime Leriche Portfolio" />
        <Link rel="alternate" type_="application/rss+xml" title="RSS" href="/rss.xml" />
        <Router>
            <Shell />
        </Router>
    }
}

/// Everything under the router: the language comes from the URL.
#[component]
fn Shell() -> impl IntoView {
    provide_i18n();
    let lang = use_language();
    let t = use_translations();

    view! {
        <Html {..} lang=move || lang.get().as_str() />
        <a
            href="#main"
            class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-[60] focus:rounded focus:bg-primary focus:px-4 focus:py-2 focus:font-mono focus:text-sm focus:text-primary-foreground"
        >
            {move || t.get().skip_to_content}
        </a>
        <NavBar />
        <main id="main" tabindex="-1" class="focus:outline-none">
            <Routes fallback=|| view! { <NotFoundPage /> }>
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/404") view=NotFoundPage />
                <Route path=path!("/418") view=TeapotPage />
                <Route path=path!("/about") view=AboutPage />
                <Route path=path!("/projects") view=ProjectsPage />
                <Route path=path!("/technologies") view=TechnologiesPage />
                <Route path=path!("/blogs/*any") view=ContentHandlePage />
                <Route path=path!("/blog") view=BlogReferencePage />
                <Route path=path!("/docs") view=DocsReferencePage />
                <Route path=path!("/docs/*any") view=ContentHandlePage />
                <Route path=path!("/contact") view=ContactPage />
                // The same pages in English: the language is the first path segment.
                <Route path=path!("/en") view=HomePage />
                <Route path=path!("/en/404") view=NotFoundPage />
                <Route path=path!("/en/418") view=TeapotPage />
                <Route path=path!("/en/about") view=AboutPage />
                <Route path=path!("/en/projects") view=ProjectsPage />
                <Route path=path!("/en/technologies") view=TechnologiesPage />
                <Route path=path!("/en/blogs/*any") view=ContentHandlePage />
                <Route path=path!("/en/blog") view=BlogReferencePage />
                <Route path=path!("/en/docs") view=DocsReferencePage />
                <Route path=path!("/en/docs/*any") view=ContentHandlePage />
                <Route path=path!("/en/contact") view=ContactPage />
                <Route path=path!("/*any") view=NotFoundPage />
            </Routes>
        </main>
        <SiteFooter />
    }
}
