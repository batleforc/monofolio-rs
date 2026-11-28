use actix_web::{HttpResponse, Responder, get, web::Data};
use tracing::{info, instrument};

use crate::store::ContentStore;

/// Serve the pre-built RSS 2.0 feed.
#[utoipa::path(
    tag = "rss",
    responses(
        (status = 200, description = "RSS 2.0 feed.", content_type = "application/rss+xml"),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/rss.xml")]
#[instrument(name = "get_rss", skip(store))]
pub async fn get_rss(store: Data<ContentStore>) -> impl Responder {
    info!("Serving RSS feed");
    HttpResponse::Ok()
        .content_type("application/rss+xml; charset=utf-8")
        .body(store.current().rss.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, test};

    #[actix_web::test]
    async fn get_rss_returns_xml_content_type() {
        let app = test::init_service(
            App::new()
                .app_data(crate::store::test_store(crate::store::empty_database()))
                .service(get_rss),
        )
        .await;

        let req = test::TestRequest::get().uri("/rss.xml").to_request();
        let resp = test::call_service(&app, req).await;

        assert!(resp.status().is_success());
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        assert!(content_type.contains("application/rss+xml"));
    }
}
