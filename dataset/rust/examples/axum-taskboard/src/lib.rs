#![forbid(unsafe_code)]

mod error;
mod handlers;
pub mod model;
mod state;

use axum::{extract::DefaultBodyLimit, routing::get, Router};

pub use state::AppState;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/tasks", get(handlers::list).post(handlers::create))
        .route(
            "/tasks/{id}",
            get(handlers::get)
                .patch(handlers::update)
                .delete(handlers::delete),
        )
        .fallback(handlers::not_found)
        .method_not_allowed_fallback(handlers::method_not_allowed)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(state)
}
