use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProxyError {
    pub error: String,
    pub request_id: String,
}
