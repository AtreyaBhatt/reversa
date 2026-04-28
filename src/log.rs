use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: Option<i64>,
    pub timestamp: DateTime<Utc>,
    pub service: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub latency_ms: u64,
    pub upstream: String,
    pub client_ip: String,
    pub request_id: String,
}

impl LogEntry {
    pub fn new(
        service: String,
        method: String,
        path: String,
        status: u16,
        latency_ms: u64,
        upstream: String,
        client_ip: String,
        request_id: String,
    ) -> Self {
        Self {
            id: None,
            timestamp: Utc::now(),
            service,
            method,
            path,
            status,
            latency_ms,
            upstream,
            client_ip,
            request_id,
        }
    }
}
