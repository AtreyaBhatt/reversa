use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Upstream {
    pub base_url: String,
    pub healthy: bool,
}

impl Upstream {
    pub fn new(base_url: String) -> Self {
        Self {
            base_url,
            healthy: true,
        }
    }
}

pub struct LoadBalancer {
    upstreams: Arc<Vec<Upstream>>,
    index: Arc<AtomicUsize>,
}

impl LoadBalancer {
    pub fn new(upstreams: Vec<Upstream>) -> Self {
        Self {
            upstreams: Arc::new(upstreams),
            index: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn next(&self) -> Option<String> {
        let len = self.upstreams.len();
        if len == 0 {
            return None;
        }

        for _ in 0..len {
            let idx = self.index.fetch_add(1, Ordering::Relaxed) % len;
            let upstream = &self.upstreams[idx];

            if upstream.healthy {
                return Some(upstream.base_url.clone());
            }
        }

        Some(self.upstreams[0].base_url.clone())
    }

    pub fn mark_unhealthy(&self, base_url: &str) {
        for upstream in self.upstreams.iter() {
            if upstream.base_url == base_url {
                return;
            }
        }
    }

    pub fn mark_healthy(&self, base_url: &str) {}
}

mod tests {
    #[test]
    fn test_load_balancer_round_robin() {
        use super::*;

        let upstreams = vec![
            Upstream::new("http://localhost:3001".to_string()),
            Upstream::new("http://localhost:3002".to_string()),
        ];

        let lb = LoadBalancer::new(upstreams);

        assert!(lb.next().is_some());
    }
}
