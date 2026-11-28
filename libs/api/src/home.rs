use crate::store::ContentStore;
use actix_web::{HttpResponse, Responder, get, web::Data};
pub use model::api::{HistoryEntryResponse, HomeResponse, SocialLinkResponse};
use tracing::{info, instrument};

/// Return the home-page configuration data.
#[utoipa::path(
    tag = "home",
    responses(
        (status = 200, description = "Home page data.", body = HomeResponse),
        (status = 500, description = "Internal server error.")
    )
)]
#[get("/home")]
#[instrument(name = "get_home", skip(store))]
pub async fn get_home(store: Data<ContentStore>) -> impl Responder {
    info!("Serving home config");
    let response = HomeResponse::from(store.current().home.clone());
    HttpResponse::Ok().json(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, test};

    fn sample_config() -> model::HomeConfig {
        model::HomeConfig {
            name: "Max".to_string(),
            presentation: "Hello".to_string(),
            presentation_en: Some("Hello EN".to_string()),
            short_description: "Dev".to_string(),
            short_description_en: None,
            cover_title: vec!["Ops, Back, Front.".to_string()],
            cover_title_en: None,
            cv_url: "cv.pdf".to_string(),
            contact_email: Some("contact@example.dev".to_string()),
            contact_location: Some("Niort, France".to_string()),
            current_work: Some(
                "Ingénieur Socle de fabrication / Couche d'échange à la Macif".to_string(),
            ),
            contact_availability: Some("Disponible".to_string()),
            contact_availability_en: Some("Available".to_string()),
            url: vec![],
            useful_links: vec![],
            history: vec![],
        }
    }

    #[actix_web::test]
    async fn home_response_from_config() {
        let cfg = sample_config();
        let resp = HomeResponse::from(cfg);
        assert_eq!(resp.name, "Max");
        assert_eq!(resp.cv_url, "cv.pdf");
        assert_eq!(resp.presentation_en, Some("Hello EN".to_string()));
    }

    #[actix_web::test]
    async fn get_home_returns_json() {
        let app = test::init_service(
            App::new()
                .app_data(crate::store::test_store_with_home(sample_config()))
                .service(get_home),
        )
        .await;
        let req = test::TestRequest::get().uri("/home").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["name"], "Max");
        assert_eq!(body["presentation_en"], "Hello EN");
    }
}
