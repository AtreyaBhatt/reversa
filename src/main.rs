mod config;
mod client;
mod proxy;
mod error;
mod rate_limiter;
mod load_balancer;
mod log;
mod storage;

use axum::{routing::any, Router};
use std::sync::Arc;

use config::Config;
use proxy::ProxyState;
use rate_limiter::{AppRateLimiter, IpRateLimiter, RateLimitConfig};
use load_balancer::LoadBalancer;

#[tokio::main]
async fn main() {
    let config = Config::load("config.toml")
        .expect("Failed to load config.toml");
    
    let client = reqwest::Client::new();
    
    let ip_limiter = IpRateLimiter::new(100, 200);
    let service_limiters = AppRateLimiter::new(
        RateLimitConfig::new(100, 200)
    );
    let load_balancer = LoadBalancer::new(vec![]);
    
    let state = ProxyState {
        config: Arc::new(config),
        client: Arc::new(client),
        ip_limiter: Arc::new(ip_limiter),
        service_limiters: Arc::new(service_limiters),
        load_balancer: Arc::new(load_balancer),
    };
    
    let app = Router::new()
        .route("/{*path}", any(proxy::proxy_handler))
        .route("/", any(proxy::proxy_handler))
        .with_state(state);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}