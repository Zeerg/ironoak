#![forbid(unsafe_code)]

use axum_taskboard::{app, AppState};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app(AppState::default())).await
}
