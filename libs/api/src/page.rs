use crate::store::ContentStore;
use actix_web::{HttpResponse, Responder, get, web::Data, web::Query};
pub use model::api::{ApiErrorResponse, PageQuery, PageResponse};
use model::{ContentDatabase, ContentEntry, ContentLang};
use tracing::{info, instrument};

/// The visible entry with this handle (leading/trailing `/` ignored).
pub fn find_page<'a>(database: &'a ContentDatabase, handle: &str) -> Option<&'a ContentEntry> {
    let handle = handle.trim_matches('/');
    database
        .entries
        .iter()
        .find(|entry| entry.handle == handle && entry.is_visible())
}

/// Return one page by its content handle, in `lang` when that version exists.
#[utoipa::path(
    tag = "page",
    params(
        ("handle" = String, Path, description = "Content handle, e.g. docs/CICD/portfolio-cicd"),
        ("lang" = Option<ContentLang>, Query, description = "Wanted language; the original is served when the page has no such version")
    ),
    responses(
        (status = 200, description = "Page found.", body = PageResponse),
        (status = 404, description = "Page not found.", body = ApiErrorResponse),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/page/{handle:.*}")]
#[instrument(name = "get_page", skip(store, query))]
pub async fn get_page(
    path: actix_web::web::Path<String>,
    query: Query<PageQuery>,
    store: Data<ContentStore>,
) -> impl Responder {
    let handle = path.into_inner().trim_matches('/').to_string();
    info!(%handle, "Serving page by handle");

    if handle.is_empty() {
        return HttpResponse::NotFound().json(ApiErrorResponse {
            error: "Page not found".to_string(),
        });
    }

    match find_page(&store.current().db, &handle) {
        Some(entry) => HttpResponse::Ok().json(match query.lang {
            Some(lang) => PageResponse::localized(entry, lang),
            None => PageResponse::from(entry),
        }),
        None => HttpResponse::NotFound().json(ApiErrorResponse {
            error: "Page not found".to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, test as actix_test};
    use model::{ContentDatabase, ContentDates, ContentEntry, ContentKind, MarkdownContent};

    fn sample_database() -> ContentDatabase {
        ContentDatabase {
            generated_at_unix: 0,
            entries: vec![ContentEntry {
                stack: None,
                quest: None,
                links: vec![],
                lang: Default::default(),
                translations: vec![],
                title: "Doc page".to_string(),
                description: "A page".to_string(),
                handle: "docs/guide/getting-started".to_string(),
                source_path: "docs/guide/getting-started.md".to_string(),
                minia: None,
                kind: ContentKind {
                    blog: false,
                    project: false,
                    doc: true,
                },
                dates: ContentDates {
                    created_at: "2024-01-01T00:00:00Z".to_string(),
                    updated_at: "2024-01-01T00:00:00Z".to_string(),
                    updated_at_unix: 0,
                    released_at: "2024-01-01".to_string(),
                },
                draft: false,
                tags: vec!["guide".to_string()],
                techno: vec![],
                image: "".to_string(),
                reading_time_minutes: 2,
                toc: vec![],
                content: MarkdownContent {
                    format: "markdown_ast".to_string(),
                    nodes: vec![],
                },
            }],
            sidebar: vec![],
            blog_timeline: vec![],
            technology_map: vec![],
        }
    }

    #[actix_web::test]
    async fn page_response_from_entry() {
        let db = sample_database();
        let resp = PageResponse::from(&db.entries[0]);
        assert_eq!(resp.handle, "docs/guide/getting-started");
        assert!(resp.doc);
    }

    #[actix_web::test]
    async fn get_page_returns_200_when_found() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_page),
        )
        .await;

        let req = actix_test::TestRequest::get()
            .uri("/page/docs/guide/getting-started")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;

        assert!(resp.status().is_success());
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body["handle"], "docs/guide/getting-started");
    }

    #[actix_web::test]
    async fn get_page_returns_404_when_missing() {
        let app = actix_test::init_service(
            App::new()
                .app_data(crate::store::test_store(sample_database()))
                .service(get_page),
        )
        .await;

        let req = actix_test::TestRequest::get()
            .uri("/page/docs/missing")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;

        assert_eq!(resp.status(), actix_web::http::StatusCode::NOT_FOUND);
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body["error"], "Page not found");
    }
}
