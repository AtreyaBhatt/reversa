use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub services: Vec<UpstreamService>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpstreamService {
    pub name: String,
    pub base_url: String,
    pub prefix: String,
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
}
