# Phase 2 Research: Rate Limiting & Load Balancing

**Researched:** 2026-04-28
**Phase:** 2 - Rate Limiting & Load Balancing

## Domain Overview

Phase 2 adds two critical resilience features to the gateway:
1. **Rate Limiting** - Token bucket algorithm to prevent abuse
2. **Load Balancing** - Round-robin distribution across multiple upstreams

## Key Technical Findings

### Rate Limiting (tokio-rate-limit 0.8.x)

**Library:** `tokio-rate-limit` is the recommended crate per STACK.md
- Lock-free token bucket (17.5M+ ops/sec)
- Per-key independent buckets via sharded DashMap
- Drop-in Axum middleware with `RateLimitLayer::new()`
- RFC-compliant headers (`RateLimit-Limit`, `RateLimit-Remaining`)

**Configuration:**
```rust
// Per-service rate limits in config.toml
[[services.rate_limits]]
requests_per_second = 100
burst = 200

// Axum middleware usage
use tokio_rate_limit::{RateLimiter, middleware::RateLimitLayer};
let limiter = Arc::new(
    RateLimiter::builder()
        .requests_per_second(100)
        .burst(200)
        .build()
        .unwrap()
);
Router::new()
    .route("/", get(handler))
    .layer(RateLimitLayer::new(limiter))
```

**Key Requirements to Address:**
- RATE-01: Token bucket per client IP address
- PROXY-05: Token bucket per service key
- RATE-02: Rate limit headers in responses
- RATE-03: Fail-open with in-memory fallback

**Pitfalls to Avoid (from PITFALLS.md):**
- Pitfall 3: Rate limiting AFTER authentication (must be BEFORE)
- Pitfall 4: Fail-closed without fallback (must fail-open)
- Pitfall 12: Fixed window burst (use token bucket)

### Load Balancing (Custom Implementation)

**Approach:** Custom with Arc<AtomicUsize> per STACK.md recommendation
- Simple round-robin: `Arc<Vec<Uri>>` + `AtomicUsize`
- No heavy library needed for v1

**Implementation Pattern:**
```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct LoadBalancer {
    upstreams: Arc<Vec<String>>,
    index: Arc<AtomicUsize>,
}

impl LoadBalancer {
    pub fn new(upstreams: Vec<String>) -> Self {
        Self {
            upstreams: Arc::new(upstreams),
            index: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn next(&self) -> String {
        let idx = self.index.fetch_add(1, Ordering::Relaxed);
        let upstream = self.upstreams[idx % self.upstreams.len()].clone();
        upstream
    }
}
```

**Key Requirements to Address:**
- LB-01: Round-robin distribution
- LB-02: Service health awareness (skip unhealthy)
- LB-03: Graceful handling when all upstreams unhealthy

## Integration with Phase 1

Phase 1 created:
- `src/config.rs` - Config loading with services
- `src/client.rs` - HTTP client with pooling
- `src/proxy.rs` - Proxy handler with X-Request-ID

Phase 2 needs to extend:
- Add rate limits to config.toml and Config struct
- Add rate limiter middleware to Router
- Add load balancer to proxy handler
- Add per-service rate limiting

## Configuration Schema Extension

```toml
[[services]]
name = "api"
base_url = "http://localhost:3001"
prefix = "/api"

[[services.rate_limits]]
requests_per_second = 100
burst = 200
```

## Architecture Decision Points

1. **Fail-open vs fail-closed:** Use in-memory fallback when rate limiter unavailable
2. **Middleware ordering:** Rate limit BEFORE auth (IP-based first, then per-client)
3. **Health checking:** Simple active check or passive observation?

## Dependencies to Add

```toml
tokio-rate-limit = { version = "0.8", features = ["middleware", "observability"] }
```

---

**Research complete.** Ready for planning.