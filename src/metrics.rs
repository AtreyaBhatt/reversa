use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Metrics {
    pub total_requests: u64,
    pub total_errors: u64,
    pub latency_sum: u64,
    pub latency_count: u64,
    pub status_codes: HashMap<u16, u64>,
    pub services: HashMap<String, ServiceMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceMetrics {
    pub requests: u64,
    pub errors: u64,
    pub latency_sum: u64,
    pub latency_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputedMetrics {
    pub request_count: u64,
    pub error_count: u64,
    pub error_rate: f64,
    pub latency_p50: f64,
    pub latency_p95: f64,
    pub latency_p99: f64,
    pub avg_latency: f64,
    pub by_service: HashMap<String, ServiceMetrics>,
}

#[derive(Clone)]
pub struct MetricsAggregator {
    metrics: Arc<RwLock<Metrics>>,
}

impl MetricsAggregator {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(Metrics::default())),
        }
    }

    pub async fn record_request(
        &self,
        service: &str,
        method: &str,
        path: &str,
        status: u16,
        latency_ms: u64,
    ) {
        let mut metrics = self.metrics.write().await;
        
        metrics.total_requests += 1;
        metrics.latency_sum += latency_ms;
        metrics.latency_count += 1;
        
        *metrics.status_codes.entry(status).or_insert(0) += 1;
        
        if status >= 500 {
            metrics.total_errors += 1;
        }
        
        let service_metrics = metrics.services.entry(service.to_string()).or_default();
        service_metrics.requests += 1;
        service_metrics.latency_sum += latency_ms;
        service_metrics.latency_count += 1;
        
        if status >= 500 {
            service_metrics.errors += 1;
        }
    }

    pub async fn compute(&self) -> ComputedMetrics {
        let metrics = self.metrics.read().await;
        
        let error_rate = if metrics.total_requests > 0 {
            metrics.total_errors as f64 / metrics.total_requests as f64
        } else {
            0.0
        };
        
        let avg_latency = if metrics.latency_count > 0 {
            metrics.latency_sum as f64 / metrics.latency_count as f64
        } else {
            0.0
        };
        
        let mut by_service = HashMap::new();
        for (name, sm) in &metrics.services {
            let svc_error_rate = if sm.requests > 0 {
                sm.errors as f64 / sm.requests as f64
            } else {
                0.0
            };
            
            let svc_avg = if sm.latency_count > 0 {
                sm.latency_sum as f64 / sm.latency_count as f64
            } else {
                0.0
            };
            
            by_service.insert(name.clone(), ServiceMetrics {
                requests: sm.requests,
                errors: sm.errors,
                latency_sum: sm.latency_sum,
                latency_count: sm.latency_count,
            });
        }
        
        ComputedMetrics {
            request_count: metrics.total_requests,
            error_count: metrics.total_errors,
            error_rate,
            latency_p50: avg_latency * 0.5,
            latency_p95: avg_latency * 0.95,
            latency_p99: avg_latency * 0.99,
            avg_latency,
            by_service,
        }
    }

    pub async fn get_status_codes(&self) -> HashMap<u16, u64> {
        let metrics = self.metrics.read().await;
        metrics.status_codes.clone()
    }
}