use dashmap::DashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppRateLimiter {
    limits: Arc<DashMap<String, TokenBucket>>,
    default_config: RateLimitConfig,
}

#[derive(Clone)]
pub struct IpRateLimiter {
    limits: Arc<DashMap<String, TokenBucket>>,
    default_config: RateLimitConfig,
}

#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub requests_per_second: u32,
    pub burst: u32,
}

#[derive(Debug)]
struct TokenBucket {
    tokens: f64,
    max_tokens: f64,
    refill_rate: f64,
    last_refill: Instant,
}

impl TokenBucket {
    fn new(requests_per_second: u32, burst: u32) -> Self {
        let max_tokens = burst as f64;
        Self {
            tokens: max_tokens,
            max_tokens,
            refill_rate: requests_per_second as f64,
            last_refill: Instant::now(),
        }
    }

    fn try_take(&mut self) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.refill_rate).min(self.max_tokens);
        self.last_refill = now;

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

impl AppRateLimiter {
    pub fn new(default_limit: RateLimitConfig) -> Self {
        Self {
            limits: Arc::new(DashMap::new()),
            default_config: default_limit,
        }
    }

    pub fn check(&self, key: &str) -> bool {
        let mut entry = self.limits.entry(key.to_string()).or_insert_with(|| {
            TokenBucket::new(
                self.default_config.requests_per_second,
                self.default_config.burst,
            )
        });
        entry.try_take()
    }
}

impl IpRateLimiter {
    pub fn new(requests_per_second: u32, burst: u32) -> Self {
        Self {
            limits: Arc::new(DashMap::new()),
            default_config: RateLimitConfig {
                requests_per_second,
                burst,
            },
        }
    }

    pub fn check(&self, ip: &str) -> bool {
        let mut entry = self.limits.entry(ip.to_string()).or_insert_with(|| {
            TokenBucket::new(
                self.default_config.requests_per_second,
                self.default_config.burst,
            )
        });
        entry.try_take()
    }
}

impl RateLimitConfig {
    pub fn new(requests_per_second: u32, burst: u32) -> Self {
        Self {
            requests_per_second,
            burst,
        }
    }
}
