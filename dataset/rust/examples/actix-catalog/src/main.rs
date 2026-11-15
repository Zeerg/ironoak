#![forbid(unsafe_code)]

use actix_catalog::{configure, CatalogState};
use actix_web::{web, App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = web::Data::new(CatalogState::default());
    HttpServer::new(move || App::new().app_data(state.clone()).configure(configure))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
