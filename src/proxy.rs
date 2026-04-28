use axum::{
    body::Body,
    extract::State,
    http::{Method, Uri, HeaderMap},
    response::Response,
    Json,
};
use reqwest::Client;
use std::sync::Arc;

use crate::config::{Config, UpstreamService};
use crate::error::ProxyError;

#[derive(Clone)]
pub struct ProxyState {
    pub config: Arc<Config>,
    pub client: Arc<Client>,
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

pub async fn proxy_handler(
    State(state): State<ProxyState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Response, Json<ProxyError>> {
    let request_id = uuid::Uuid::new_v4().to_string();
    
    let path = uri.path();
    let (base_url, upstream_path) = find_service(&state.config, path)
        .ok_or_else(|| Json(ProxyError {
            error: "No matching service found".to_string(),
            request_id: request_id.clone(),
        }))?;
    
    let upstream_url = format!("{}{}", base_url, upstream_path);
    
    let client = state.client.clone();
    let mut req_builder = client.request(method.clone(), &upstream_url)
        .headers(headers);
    
    if !body.is_empty() {
        req_builder = req_builder.body(body);
    }
    
    let response = req_builder.send().await
        .map_err(|e| Json(ProxyError {
            error: e.to_string(),
            request_id: request_id.clone(),
        }))?;
    
    let status = response.status();
    let headers = response.headers().clone();
    let body_bytes = response.bytes().await
        .map_err(|e| Json(ProxyError {
            error: e.to_string(),
            request_id: request_id.clone(),
        }))?;
    
    let mut builder = Response::builder()
        .status(status);
    
    for (key, value) in headers.iter() {
        if let Ok(v) = value.to_str() {
            builder = builder.header(key.as_str(), v);
        }
    }
    
    builder = builder
        .header("X-Request-ID", &request_id)
        .header("x-request-id", &request_id);
    
    Ok(builder.body(Body::from(body_bytes)).unwrap())
}