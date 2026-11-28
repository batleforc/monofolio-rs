pub mod content_db;
pub mod doc;
pub mod health;
pub mod home;
pub mod nav;
pub mod page;
pub mod public;
pub mod rss;
pub mod store;

pub use doc::ApiDoc;

/// Register all `/api/v1` routes on a [`utoipa_actix_web`] app.
///
/// Returns a configured scope ready to be passed to `UtoipaApp::service`.
pub fn api_v1_scope()
-> impl actix_web::dev::HttpServiceFactory + utoipa_actix_web::OpenApiFactory + 'static {
    utoipa_actix_web::scope("/api/v1")
        .service(health::health)
        .service(health::ready)
        .service(home::get_home)
        .service(content_db::get_content_database_status)
        .service(nav::get_blog_nav)
        .service(nav::get_doc_nav)
        .service(nav::get_doc_stack)
        .service(nav::get_projects_nav)
        .service(nav::get_technology_mindmap)
        .service(nav::get_search_index)
        .service(page::get_page)
}

#[cfg(test)]
mod tests {
    use actix_web::{App, http::StatusCode, test};
    use utoipa_actix_web::AppExt;

    /// Every route is mounted under /api/v1 and documented in the OpenAPI spec.
    #[actix_web::test]
    async fn v1_scope_mounts_and_documents_routes() {
        let mut db = crate::store::empty_database();
        db.entries.push(crate::store::sample_entry());
        let (app, spec) = App::new()
            .into_utoipa_app()
            .app_data(crate::store::test_store(db))
            .service(super::api_v1_scope())
            .split_for_parts();
        let app = test::init_service(app).await;

        for uri in [
            "/api/v1/health",
            "/api/v1/health/ready",
            "/api/v1/page/docs/guide/getting-started",
        ] {
            let resp =
                test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
            assert_eq!(resp.status(), StatusCode::OK, "{uri}");
        }
        assert!(spec.paths.paths.contains_key("/api/v1/health/ready"));
    }
}
