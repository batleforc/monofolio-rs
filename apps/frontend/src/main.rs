#![recursion_limit = "512"]
#[cfg(feature = "ssr")]
use actix_web::{HttpResponse, Responder, get, web::Data};
use actix_web::{dev::Service, http::header};
#[cfg(feature = "ssr")]
use model::{ContentDatabase, SITE_URL, escape_xml};
use tracing_actix_web::RequestId;

#[cfg(feature = "ssr")]
fn build_sitemap_xml(database: &ContentDatabase) -> String {
    let mut urls: Vec<String> = [
        "/",
        "/about",
        "/projects",
        "/technologies",
        "/blog",
        "/docs",
        "/contact",
    ]
    .iter()
    // Each static page has an English twin under /en.
    .flat_map(|path| {
        [
            format!("{SITE_URL}{path}"),
            format!("{SITE_URL}/en{}", path.trim_end_matches('/')),
        ]
    })
    .collect();
    urls.extend(
        database
            .entries
            .iter()
            .filter(|entry| entry.is_visible())
            .flat_map(|entry| {
                let handle = entry.handle.trim_start_matches('/');
                // A translated page has its own URL under /en.
                let en =
                    (!entry.translations.is_empty()).then(|| format!("{SITE_URL}/en/{handle}"));
                std::iter::once(format!("{SITE_URL}/{handle}")).chain(en)
            }),
    );
    urls.sort();
    urls.dedup();

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#,
    );
    for url in urls {
        xml.push_str("<url><loc>");
        xml.push_str(&escape_xml(&url));
        xml.push_str("</loc></url>");
    }
    xml.push_str("</urlset>");
    xml
}

#[cfg(feature = "ssr")]
#[get("/sitemap.xml")]
async fn get_sitemap(store: Data<api::store::ContentStore>) -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/xml; charset=utf-8")
        .body(build_sitemap_xml(&store.current().db))
}

/// Crawlers only look for robots.txt at the root; the assets copy is not enough.
#[cfg(feature = "ssr")]
#[get("/robots.txt")]
async fn get_robots() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .body(include_str!("../public/robots.txt"))
}

/// CSP sent on every page. `None` under `cargo leptos watch`, whose live-reload
/// websocket runs on another port.
#[cfg(feature = "ssr")]
fn build_content_security_policy(tracking_script_src: Option<&str>) -> Option<header::HeaderValue> {
    if std::env::var_os("LEPTOS_WATCH").is_some() {
        return None;
    }
    // Origin (scheme://host[:port]) of the analytics script, allowed for script and beacon.
    let tracking_origin = tracking_script_src
        .and_then(|src| {
            let (scheme, rest) = src.split_once("://")?;
            let host = rest.split('/').next().filter(|h| !h.is_empty())?;
            Some(format!(" {scheme}://{host}"))
        })
        .unwrap_or_default();
    // shortcut: 'unsafe-inline' scripts because Leptos hydration and the Shiki loader are
    // inline <script>s; switch to a per-request nonce (leptos::nonce) to drop it.
    let policy = format!(
        "default-src 'self'; \
         script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'{tracking_origin}; \
         style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: https:; \
         connect-src 'self'{tracking_origin}; \
         font-src 'self' data:; \
         object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'"
    );
    header::HeaderValue::from_str(&policy).ok()
}

/// Unhashed names (/assets, /media): a known lifetime instead of the browser's guess.
#[cfg(feature = "ssr")]
const ONE_DAY: &str = "public, max-age=86400";
/// Names carrying a content hash (/pkg in the image) never change content.
// shortcut: wasm-bindgen `pkg/snippets/` are not hashed by cargo-leptos; there are none
// today, exclude them here if a dependency adds some.
#[cfg(feature = "ssr")]
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// Files of `dir` under `mount`, with a `Cache-Control` on success only: a 404 from a pod
/// of the previous release must not be cached. `try_compressed` sends the .br/.gz files
/// `cargo leptos build --precompress` wrote, instead of compressing on every request.
#[cfg(feature = "ssr")]
fn static_files(
    mount: &str,
    dir: String,
    cache_control: Option<&'static str>,
) -> impl actix_web::dev::HttpServiceFactory {
    actix_web::web::scope(mount)
        .wrap_fn(move |req, srv| {
            let fut = srv.call(req);
            async move {
                let mut res = fut.await?;
                if let Some(value) = cache_control
                    && res.status().is_success()
                {
                    res.headers_mut().insert(
                        header::CACHE_CONTROL,
                        header::HeaderValue::from_static(value),
                    );
                }
                Ok(res)
            }
        })
        .service(actix_files::Files::new("/", dir).try_compressed())
}

/// Reload the store whenever `db.json` changes (content-build writes it last, atomically).
#[cfg(feature = "ssr")]
async fn reload_content_on_change(store: std::sync::Arc<api::store::ContentStore>) {
    let db_path = store.dir().join("db.json");
    let modified = || std::fs::metadata(&db_path).and_then(|m| m.modified()).ok();
    let mut last = modified();
    let mut tick = tokio::time::interval(std::time::Duration::from_millis(500));
    loop {
        tick.tick().await;
        let now = modified();
        if now == last {
            continue;
        }
        last = now;
        match store.reload() {
            Ok(()) => tracing::info!("Content reloaded from {}", store.dir().display()),
            Err(e) => tracing::warn!("Content reload failed, keeping the previous one: {e}"),
        }
    }
}

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use actix_web::{App, HttpServer, middleware::Compress, web::Data};
    use anyhow::Context as _;
    use api::{
        ApiDoc, api_v1_scope,
        public::{PublicRoot, public_scope},
        store::ContentStore,
    };
    use leptos::prelude::*;
    use leptos_actix::{LeptosRoutes, generate_route_list};
    use leptos_meta::HashedStylesheet;
    use std::net::Ipv4Addr;
    use trace::{Context, shutdown_tracing, start_tracing};
    use tracing_actix_web::TracingLogger;
    use utoipa::OpenApi;
    use utoipa_actix_web::AppExt;
    use utoipa_scalar::{Scalar, Servable};

    let tracing_output = start_tracing(&Context {
        pod_name: std::env::var("POD_NAME").unwrap_or_else(|_| "not_a_pod".to_string()),
        service_name: "monofolio".to_string(),
    });

    let content_base_path =
        std::env::var("CONTENT_DB_PATH").unwrap_or_else(|_| "target/content-build".to_string());
    // One shared store: `Data` is an Arc, cloned per worker; each render takes a snapshot.
    let store =
        Data::new(ContentStore::load(&content_base_path).with_context(|| {
            format!("Failed to load the built content from {content_base_path}")
        })?);
    // Dev only: pick up what content-watch rebuilds; cargo leptos reloads the browser
    // (watch-additional-files), no recompile.
    if std::env::var_os("LEPTOS_WATCH").is_some() {
        tokio::spawn(reload_content_on_change(store.clone().into_inner()));
    }
    let public_root = PublicRoot(std::path::PathBuf::from(format!(
        "{content_base_path}/public"
    )));

    let conf = leptos::config::get_configuration(None)
        .context("Failed to read the Leptos configuration (Cargo.toml / LEPTOS_* env)")?;
    let addr = conf.leptos_options.site_addr;
    let routes = generate_route_list(frontend::App);
    let tracking_script_src = std::env::var("TRACKING_SCRIPT_SRC").ok();
    let tracking_site_id = std::env::var("TRACKING_SITE_ID").ok();
    let content_security_policy = build_content_security_policy(tracking_script_src.as_deref());

    let mut api_doc = ApiDoc::openapi();
    api_doc.info.version = env!("CARGO_PKG_VERSION").to_string();

    let server = HttpServer::new(move || {
        let leptos_options = conf.leptos_options.clone();
        let site_root = leptos_options.site_root.clone();
        let hash_files = leptos_options.hash_files;
        let media_path =
            std::env::var("MEDIA_PATH").unwrap_or_else(|_| "contents/media".to_string());
        let tracking_script_src = tracking_script_src.clone();
        let tracking_site_id = tracking_site_id.clone();
        let content_security_policy = content_security_policy.clone();

        let (app, api) = App::new()
            .into_utoipa_app()
            .openapi(api_doc.clone())
            .map(|app| {
                app.wrap_fn(move |mut req, srv| {
                    let request_id_asc = req.extract::<RequestId>();
                    // Scalar (/api/docs) loads its UI from a CDN, so it is left out of the CSP.
                    let csp = content_security_policy
                        .clone()
                        .filter(|_| !req.path().starts_with("/api/docs"));
                    let fut = srv.call(req);
                    async move {
                        let mut res = fut.await?;
                        let request_id = request_id_asc.await.ok().and_then(|id| {
                            header::HeaderValue::from_str(&id.to_string()).ok()
                        });
                        let headers = res.headers_mut();
                        if let Some(request_id) = request_id {
                            headers.insert(header::HeaderName::from_static("x-request-id"), request_id);
                        }
                        headers.insert(
                            header::HeaderName::from_static("x-api-doc-version"),
                            header::HeaderValue::from_static(env!("CARGO_PKG_VERSION")),
                        );
                        headers.insert(header::X_FRAME_OPTIONS, header::HeaderValue::from_static("SAMEORIGIN"));
                        headers.insert(header::X_CONTENT_TYPE_OPTIONS, header::HeaderValue::from_static("nosniff"));
                        headers.insert(
                            header::REFERRER_POLICY,
                            header::HeaderValue::from_static("strict-origin-when-cross-origin"),
                        );
                        if let Some(csp) = csp {
                            headers.insert(header::CONTENT_SECURITY_POLICY, csp);
                        }
                        // Sent unconditionally: browsers ignore HSTS received over plain HTTP, and
                        // the scheme seen here depends on what the proxy forwards.
                        headers.insert(
                            header::STRICT_TRANSPORT_SECURITY,
                            header::HeaderValue::from_static("max-age=31536000"),
                        );
                        Ok(res)
                    }
                })
            })
            .map(|app| app.wrap(TracingLogger::default()))
            .map(|app| app.wrap(Compress::default()))
            .app_data(store.clone())
            .app_data(Data::new(public_root.clone()))
            .app_data(Data::new(leptos_options.clone()))
            .service(api_v1_scope())
            .service(api::rss::get_rss)
            .split_for_parts();

        app.service(public_scope())
            .service(Scalar::with_url("/api/docs", api))
            .service(get_sitemap)
            .service(get_robots)
            .service(static_files("/assets", site_root.to_string(), Some(ONE_DAY)))
            .service(static_files(
                "/pkg",
                format!("{site_root}/pkg"),
                hash_files.then_some(IMMUTABLE),
            ))
            .service(static_files("/media", media_path.clone(), Some(ONE_DAY)))
            .leptos_routes(routes.clone(), {
                let leptos_options = leptos_options.clone();
                let store = store.clone();
                move || {
                    use frontend::App;
                    provide_context(store.current());
                    view! {
                        <!DOCTYPE html>
                        <html>
                            <head>
                                // Plain tags, not leptos_meta components: those are hydrated by
                                // position after the MetaTags marker, and tags the browser never
                                // renders would shift every page tag onto the wrong element.
                                <meta name="viewport" content="width=device-width, initial-scale=1" />
                                <meta charset="UTF-8" />
                                <HashedStylesheet options=leptos_options.clone() />
                                <link rel="shortcut icon" href="/assets/favicon.ico" />
                                <link
                                    rel="icon"
                                    href="/assets/favicon-96x96.png"
                                    sizes="96x96"
                                    type="image/png"
                                />
                                <link
                                    rel="apple-touch-icon"
                                    sizes="180x180"
                                    href="/assets/apple-touch-icon.png"
                                />
                                <link rel="manifest" href="/assets/manifest.json" />
                                <leptos_meta::MetaTags />
                                {
                                    let tracking_script_src = tracking_script_src.clone();
                                    let tracking_site_id = tracking_site_id.clone();
                                    move || {
                                        match (
                                            tracking_script_src.clone(),
                                            tracking_site_id.clone(),
                                        ) {
                                            (Some(src), Some(site_id)) => {
                                                Some(
                                                    view! {
                                                        <script src=src data-site-id=site_id defer></script>
                                                    },
                                                )
                                            }
                                            _ => None,
                                        }
                                    }
                                }
                                <AutoReload options=leptos_options.clone() />
                                <HydrationScripts options=leptos_options.clone() />
                            </head>
                            <body>
                                <App />
                            </body>
                        </html>
                    }
                }
            })
    })
    // HTTP/1.x only: actix-web is built without its `http2` feature (workspace Cargo.toml),
    // so h2 0.3 and RUSTSEC-2026-0258 are not compiled in. The reverse proxy terminates
    // HTTP/2 and speaks HTTP/1.1 to us.
    .bind((Ipv4Addr::UNSPECIFIED, addr.port()))?;

    server.run().await?;

    if let Err(e) = shutdown_tracing(tracing_output) {
        eprintln!("Error during shutdown of tracing: {e}");
    }
    Ok(())
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::build_sitemap_xml;
    use model::{ContentDatabase, ContentDates, ContentEntry, ContentKind, MarkdownContent};

    #[test]
    fn sitemap_contains_static_and_content_urls() {
        let database = ContentDatabase {
            generated_at_unix: 0,
            entries: vec![ContentEntry {
                stack: None,
                quest: None,
                links: vec![],
                lang: Default::default(),
                translations: vec![],
                title: "Post".to_string(),
                description: String::new(),
                handle: "blogs/test".to_string(),
                source_path: "blogs/test.md".to_string(),
                minia: None,
                kind: ContentKind {
                    blog: true,
                    project: false,
                    doc: false,
                },
                dates: ContentDates {
                    created_at: "2024-01-01T00:00:00Z".to_string(),
                    updated_at: "2024-01-02T00:00:00Z".to_string(),
                    updated_at_unix: 0,
                    released_at: "2024-01-01".to_string(),
                },
                draft: false,
                tags: vec![],
                techno: vec![],
                image: String::new(),
                reading_time_minutes: 1,
                toc: vec![],
                content: MarkdownContent {
                    format: "markdown_ast".to_string(),
                    nodes: vec![],
                },
            }],
            sidebar: vec![],
            blog_timeline: vec![],
            technology_map: vec![],
        };

        let mut database = database;
        let mut draft = database.entries[0].clone();
        draft.handle = "blogs/secret-draft".to_string();
        draft.draft = true;
        database.entries.push(draft);

        let xml = build_sitemap_xml(&database);
        assert!(!xml.contains("secret-draft"));
        assert!(xml.contains("<loc>https://maxleriche.net/</loc>"));
        assert!(xml.contains("<loc>https://maxleriche.net/about</loc>"));
        assert!(xml.contains("<loc>https://maxleriche.net/en</loc>"));
        assert!(xml.contains("<loc>https://maxleriche.net/en/about</loc>"));
        assert!(xml.contains("<loc>https://maxleriche.net/technologies</loc>"));
        assert!(xml.contains("<loc>https://maxleriche.net/blogs/test</loc>"));
    }
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // The WASM entry point is handled by leptos hydration.
}
