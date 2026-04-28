use axum::{
    extract::{State, Query},
    response::Json,
    routing::get,
    Router,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::metrics::{ComputedMetrics, MetricsAggregator};
use crate::storage::SqliteStorage;

#[derive(Clone)]
pub struct ApiState {
    pub metrics: MetricsAggregator,
    pub storage: Arc<SqliteStorage>,
}

pub fn create_api_router(state: ApiState) -> Router {
    Router::new()
        .route("/api/metrics", get(metrics_handler))
        .route("/api/logs", get(logs_handler))
        .route("/api/health", get(health_handler))
        .with_state(state)
}

async fn metrics_handler(
    State(state): State<ApiState>,
) -> Json<ComputedMetrics> {
    let metrics = state.metrics.compute().await;
    Json(metrics)
}

#[derive(Deserialize)]
pub struct LogsParams {
    limit: Option<usize>,
    offset: Option<usize>,
}

async fn logs_handler(
    State(state): State<ApiState>,
    Query(params): Query<LogsParams>,
) -> Json<Vec<crate::log::LogEntry>> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    
    match state.storage.get_logs(limit, offset).await {
        Ok(logs) => Json(logs),
        Err(_) => Json(vec![]),
    }
}

#[derive(serde::Serialize)]
pub struct HealthResponse {
    status: String,
    version: String,
}

async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}