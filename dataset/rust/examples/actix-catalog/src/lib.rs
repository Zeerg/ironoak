#![forbid(unsafe_code)]

mod error;
mod handlers;
pub mod model;
mod state;

use actix_web::{error::JsonPayloadError, http::StatusCode, web};

use error::ApiError;
pub use state::CatalogState;

pub fn configure(config: &mut web::ServiceConfig) {
    config
        .app_data(
            web::JsonConfig::default()
                .limit(16 * 1024)
                .error_handler(|error, _| {
                    let status = match error {
                        JsonPayloadError::ContentType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
                        JsonPayloadError::Overflow { .. }
                        | JsonPayloadError::OverflowKnownLength { .. } => {
                            StatusCode::PAYLOAD_TOO_LARGE
                        }
                        _ => StatusCode::BAD_REQUEST,
                    };
                    ApiError::new(status, "invalid_json", "Send a valid JSON product.").into()
                }),
        )
        .app_data(web::QueryConfig::default().error_handler(|_, _| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_query",
                "Invalid product query.",
            )
            .into()
        }))
        .app_data(web::PathConfig::default().error_handler(|_, _| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_path",
                "Product ID must be an unsigned integer.",
            )
            .into()
        }))
        .service(
            web::resource("/health")
                .route(web::get().to(handlers::health))
                .default_service(web::route().to(handlers::method_not_allowed)),
        )
        .service(
            web::resource("/products")
                .route(web::get().to(handlers::list))
                .route(web::post().to(handlers::create))
                .default_service(web::route().to(handlers::method_not_allowed)),
        )
        .service(
            web::resource("/products/{id}")
                .route(web::get().to(handlers::get))
                .route(web::put().to(handlers::replace))
                .route(web::delete().to(handlers::delete))
                .default_service(web::route().to(handlers::method_not_allowed)),
        )
        .service(web::resource("/{tail:.*}").to(handlers::not_found));
}
