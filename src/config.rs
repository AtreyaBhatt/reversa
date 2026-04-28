use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub services: Vec<UpstreamService>,
    #[serde(default)]
    pub rate_limit: RateLimitDefaults,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct UpstreamService {
    pub name: String,
    pub base_url: String,
    pub prefix: String,
    #[serde(default)]
    pub rate_limits: Option<RateLimitConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RateLimitConfig {
    pub requests_per_second: u32,
    pub burst: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct RateLimitDefaults {
    #[serde(default = "default_requests_per_second")]
    pub requests_per_second: u32,
    #[serde(default = "default_burst")]
    pub burst: u32,
}

fn default_requests_per_second() -> u32 {
    100
}

fn default_burst() -> u32 {
    200
}

impl Config {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn services_by_prefix(&self) -> HashMap<String, UpstreamService> {
        self.services
            .iter()
            .map(|s| (s.prefix.clone(), s.clone()))
            .collect()
    }

    pub fn get_rate_limit(&self, service_name: &str) -> RateLimitConfig {
        for service in &self.services {
            if service.name == service_name {
                if let Some(ref limits) = service.rate_limits {
                    return limits.clone();
                }
            }
        }
        RateLimitConfig {
            requests_per_second: self.rate_limit.requests_per_second,
            burst: self.rate_limit.burst,
        }
    }
}
