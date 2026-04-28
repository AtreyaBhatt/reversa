mod config;
mod client;
mod proxy;
mod error;

use axum::{routing::any, Router};
use std::sync::Arc;

use config::Config;
use proxy::ProxyState;

#[tokio::main]
async fn main() {
    let config = Config::load("config.toml")
        .expect("Failed to load config.toml");
    
    let client = reqwest::Client::new();
    
    let state = ProxyState {
        config: Arc::new(config),
        client: Arc::new(client),
    };
    
    let app = Router::new()
        .route("/{*path}", any(proxy::proxy_handler))
        .route("/", any(proxy::proxy_handler))
        .with_state(state);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}