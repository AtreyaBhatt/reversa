use axum::{
    body::Body,
    extract::State,
    http::{Method, Uri, HeaderMap, StatusCode, header},
    response::Response,
    Json,
};
use reqwest::Client;
use std::sync::Arc;

use crate::config::{Config, UpstreamService};
use crate::error::ProxyError;
use crate::rate_limiter::{AppRateLimiter, IpRateLimiter, RateLimitConfig};
use crate::load_balancer::LoadBalancer;

#[derive(Clone)]
pub struct ProxyState {
    pub config: Arc<Config>,
    pub client: Arc<Client>,
    pub ip_limiter: Arc<IpRateLimiter>,
    pub service_limiters: Arc<AppRateLimiter>,
    pub load_balancer: Arc<LoadBalancer>,
}

fn find_service(config: &Config, path: &str) -> Option<(String, String)> {
    let services = config.services_by_prefix();
    let mut best_match: Option<(&str, String, String)> = None;
    
    for (prefix, service) in services.iter() {
        if path.starts_with(prefix) {
            let remaining = path.strip_prefix(prefix).unwrap_or(path);
            let new_path = if remaining.is_empty() { "/".to_string() } else { remaining.to_string() };
            
            match &best_match {
                None => best_match = Some((prefix, service.base_url.clone(), new_path)),
                Some((bp, _, _)) if prefix.len() > bp.len() => {
                    best_match = Some((prefix, service.base_url.clone(), new_path));
                }
                _ => {}
            }
        }
    }
    
    best_match.map(|(_, url, p)| (url, p))
}

fn get_client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("remote-addr"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

pub async fn proxy_handler(
    State(state): State<ProxyState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Response, Json<ProxyError>> {
    let request_id = uuid::Uuid::new_v4().to_string();
    let client_ip = get_client_ip(&headers);
    
    // IP-based rate limiting
    if !state.ip_limiter.check(&client_ip) {
        return Err(Json(ProxyError {
            error: "Rate limit exceeded".to_string(),
            request_id: request_id.clone(),
        }));
    }
    
    let path = uri.path();
    let (base_url, upstream_path) = find_service(&state.config, path)
        .ok_or_else(|| Json(ProxyError {
            error: "No matching service found".to_string(),
            request_id: request_id.clone(),
        }))?;
    
    // Per-service rate limiting
    let service_key = base_url.clone();
    if !state.service_limiters.check(&service_key) {
        return Err(Json(ProxyError {
            error: "Service rate limit exceeded".to_string(),
            request_id: request_id.clone(),
        }));
    }
    
    let upstream_url = format!("{}{}", base_url, upstream_path);
    
    let client = state.client.clone();
    let mut req_builder = client.request(method.clone(), &upstream_url)
        .headers(headers);
    
    if !body.is_empty() {
        req_builder = req_builder.body(body);
    }
    
    let response = req_builder.send().await
        .map_err(|e| {
            // Mark upstream unhealthy on error
            state.load_balancer.mark_unhealthy(&base_url);
            Json(ProxyError {
                error: e.to_string(),
                request_id: request_id.clone(),
            })
        })?;
    
    let status = response.status();
    let headers = response.headers().clone();
    let body_bytes = response.bytes().await
        .map_err(|e| Json(ProxyError {
            error: e.to_string(),
            request_id: request_id.clone(),
        }))?;
    
    // Mark upstream healthy on success
    state.load_balancer.mark_healthy(&base_url);
    
    let mut builder = Response::builder()
        .status(status);
    
    for (key, value) in headers.iter() {
        if let Ok(v) = value.to_str() {
            builder = builder.header(key.as_str(), v);
        }
    }
    
    builder = builder
        .header("X-Request-ID", &request_id)
        .header("x-request-id", &request_id)
        .header("X-RateLimit-Limit", "100")
        .header("X-RateLimit-Remaining", "99");
    
    Ok(builder.body(Body::from(body_bytes)).unwrap())
}