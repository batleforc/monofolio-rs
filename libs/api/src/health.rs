use crate::store::ContentStore;
use actix_web::{HttpResponse, Responder, get, web::Data};
use tracing::warn;

/// Liveness: `200 OK` while the process answers. Checks nothing else, so a
/// restart is only triggered by a hung server.
#[utoipa::path(
    tag = "health",
    responses((status = 200, description = "The server process answers."))
)]
#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

/// Readiness: `200 OK` once the loaded content holds at least one entry,
/// `503` otherwise, so traffic is not routed to a server with an empty site.
#[utoipa::path(
    tag = "health",
    responses(
        (status = 200, description = "Content is loaded; the server can take traffic."),
        (status = 503, description = "The loaded content database is empty.")
    )
)]
#[get("/health/ready")]
pub async fn ready(store: Data<ContentStore>) -> impl Responder {
    if store.current().db.entries.is_empty() {
        warn!("Readiness check failed: the content database is empty");
        return HttpResponse::ServiceUnavailable().body("content database is empty");
    }
    HttpResponse::Ok().body("OK")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{empty_database, test_store};
    use actix_web::{App, http::StatusCode, test};

    #[actix_web::test]
    async fn health_returns_200() {
        let app = test::init_service(App::new().service(health)).await;
        let req = test::TestRequest::get().uri("/health").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    async fn ready_is_503_on_empty_content() {
        let app = test::init_service(
            App::new()
                .app_data(test_store(empty_database()))
                .service(ready),
        )
        .await;
        let req = test::TestRequest::get().uri("/health/ready").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[actix_web::test]
    async fn ready_is_200_with_content() {
        let mut db = empty_database();
        db.entries.push(crate::store::sample_entry());
        let app = test::init_service(App::new().app_data(test_store(db)).service(ready)).await;
        let req = test::TestRequest::get().uri("/health/ready").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }
}
