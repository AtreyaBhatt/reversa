use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct UpstreamClient {
    client: Client,
}

impl UpstreamClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .pool_max_idle_per_host(10)
            .pool_idle_timeout(Duration::from_secs(90))
            .connect_timeout(Duration::from_secs(30))
            .read_timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to build HTTP client");

        Self { client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn get(&self) -> &Client {
        &self.client
    }
}

impl Default for UpstreamClient {
    fn default() -> Self {
        Self::new()
    }
}
