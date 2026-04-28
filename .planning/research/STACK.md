# Technology Stack

**Project:** Reversa — Rust API Gateway  
**Researched:** 2026-04-28  
**Domain:** Greenfield Rust reverse proxy with RAG log analysis  
**Confidence:** MEDIUM-HIGH

## Stack Summary

| Category | Recommendation | Version |
|----------|---------------|----------|
| Web Framework | **axum** | 0.7.x |
| Async Runtime | **tokio** | 1.x |
| HTTP Client | **reqwest** | 0.13.x |
| Rate Limiting | **tokio-rate-limit** | 0.8.x |
| Database | **rusqlite** | 0.39.x |
| Logging | **tracing** | 0.1.x |
| Metrics | **metrics** + **tracely** | latest |
| Middleware | **tower** + **tower-http** | 0.4.x / 0.6.x |
| Config | **toml** + **serde** | latest |
| Load Balancing | **custom with Arc atoms** | — |

---

## Recommendations

### Core Framework: axum

| Aspect | Detail |
|--------|--------|
| **Version** | 0.7.x |
| **Rationale** | Built by Tokio team. Uses Tower middleware (same ecosystem as Hyper, Tonic). Type-safe extractors provide compile-time correctness. Handler pattern is intuitive async fns. Better long-term composability than Actix-web. |
| **Why not Actix-web** | Higher raw throughput in benchmarks (~850K vs ~780K req/s) but steeper learning curve, actor model adds abstraction complexity. Middleware isn't Tower-compatible—investment doesn't transfer to other Rust HTTP projects. |
| **Why not Rocket** | Synchronous-only historically, slower to adopt async patterns. Less flexible than Axum for proxy use cases. |

**Sources:**
- DEV Community comparison (2025-08-26): https://dev.to/sanjay_serviots_08ee56986/axum-vs-actix-choosing-the-best-rust-framework-for-web-development-49ch
- Reintech blog (2026-02-15): https://reintech.io/blog/axum-vs-actix-web-vs-rocket-rust-framework-comparison-2026
- Markaicode comparison (2025-05-25): https://markaicode.com/vs/rust-182-web-development-actix-web-vs-axum-framework-comparison-guide/

### Async Runtime: tokio

| Aspect | Detail |
|--------|--------|
| **Version** | 1.x (stable, MSRV 1.56+) |
| **Rationale** | De facto standard for async Rust. Axum is built on it. All async libraries support it. No reason to consider async-std for new projects. |

**Sources:**
- tokio.rs crates.io: https://crates.io/crates/tokio

### HTTP Client for Proxy: reqwest

| Aspect | Detail |
|--------|--------|
| **Version** | 0.13.x |
| **Rationale** | Standard async HTTP client for Rust. Connection pooling built-in (critical for proxy). Proxy support via `Proxy` struct (for forwarding to upstreams). Supports HTTPS via rustls or native-tls. Rustls preferred for no C dependencies. |
| **Alternatives** | hyper (lower-level, more control, more boilerplate), isahc (feature-rich but heavier) |

**Sources:**
- reqwest GitHub: https://github.com/seanmonstar/reqwest (11.5K stars, actively maintained)
- Latest release: v0.13.2 (2026-03-16)

### Rate Limiting: tokio-rate-limit

| Aspect | Detail |
|--------|--------|
| **Version** | 0.8.x |
| **Rationale** | Lock-free token bucket algorithm (17.5M+ ops/sec). Per-key independent buckets via sharded DashMap. Drop-in Axum middleware. Pluggable algorithms (token bucket, leaky bucket). RFC-compliant rate limit headers (`RateLimit-*`). Recent release (Nov 2025) with active maintenance. |
| **Why not async-rate-limiter** | Simpler but less performant. No Axum middleware. Less battle-tested. |
| **Why not gardal** | Alpha status, less community adoption. Good performance but riskier for production. |

**Sources:**
- crates.io tokio-rate-limit: https://crates.io/crates/tokio-rate-limit (latest 0.8.1, updated 2026-03-31)
- docs.rs tokio-rate-limit: https://docs.rs/tokio-rate-limit/latest/tokio_rate_limit/

### Database: rusqlite

| Aspect | Detail |
|--------|--------|
| **Version** | 0.39.x |
| **Rationale** | Mature, most-downloaded SQLite wrapper. FeatureComplete. Use with `tokio::task::spawn_blocking` for async compatibility. PROJECT.md specifies trait abstraction for future Postgres migration—this is achievable regardless of sync or async driver. |
| **Why not sqlx** | Heavier (compile-time query checking adds complexity). Async-only SQLite via sqlx-sqlite has less flexibility for sync wrapper patterns. For simple log storage with abstractable queries, rusqlite is simpler. |
| **Async wrapper** | Use `tokio-rusqlite` for async handle wrapper if needed, or wrap manually with spawn_blocking. |

**Sources:**
- crates.io rusqlite: https://crates.io/crates/rusqlite (123K downloads, v0.39.0 2026-03-15)
- async-sqlite alternatives: https://crates.io/crates/async-sqlite

### Logging: tracing

| Aspect | Detail |
|--------|--------|
| **Version** | 0.1.x |
| **Rationale** | Rust's standard for structured logging. Span-based tracing captures request context (service, path, latency). Zero-cost when disabled. JSON formatting with tracing-appender for machine-parseable logs. |
| **Why not log + env_logger** | unstructured text only, no span context for request correlation. |

**Sources:**
- OneUptime tracing guide (2026-01-07): https://oneuptime.com/blog/post/2026-01-07-rust-tracing-structured-logs/view

### Metrics: metrics + tracely

| Aspect | Detail |
|--------|--------|
| **Version** | metrics 0.24.x, tracely latest |
| **Rationale** | metrics is the pragmatic Rust metrics facade (lighter than prometheus-client). tracely provides unified wrapper with zero-allocation JSON logs + OTLP export. metrics-tracing-context for span-aware labels. autometrics-rs for #[instrument] macro convenience. |
| **Alternatives** | prometheus-client (more feature-complete but heavier), opentelemetry (more complex setup). |

**Sources:**
- tracely crates.io: https://crates.io/crates/tracely
- metrics-rs GitHub: https://github.com/metrics-rs/metrics

### Middleware: tower + tower-http

| Aspect | Detail |
|--------|--------|
| **tower version** | 0.4.x |
| **tower-http version** | 0.6.x |
| **Rationale** | Framework-agnostic middleware used by Axum, Hyper, Tonic. tower-http provides HTTP-specific middleware: TraceLayer (request logging), TimeoutLayer, CompressionLayer, CorsLayer. Learn once, reuse everywhere. |
| **Key crates** | `tower::ServiceBuilder` for layering, `tower_http::trace::TraceLayer`, `tower_http::timeout::TimeoutLayer` |

**Sources:**
- Axum GitHub: https://github.com/tokio-rs/axum

### Configuration: toml + serde

| Aspect | Detail |
|--------|--------|
| **toml version** | 0.8.x |
| **serde version** | 1.x with derive |
| **Rationale** | TOML is the standard for Rust config files. serde provides derive-based serialization. PROJECT.md specifies TOML-based config—use `toml::from_str` at startup, store in Axum State. No external config library needed for this scope. |
| **Optional** | `axum-config` (0.2.x) if desired for env var interpolation, but simple toml crate is sufficient. |

### Load Balancing: Custom Implementation

| Aspect | Detail |
|--------|--------|
| **Approach** | Custom with std::sync::atomic |
| **Rationale** | Round-robin is simple to implement: `Arc<Vec<Uri>>` + `AtomicUsize`. No heavy library needed. For weighted or P2C, consider `pingora` (production-grade) or `axum-reverse-proxy` crate. |
| **Alternatives** | `pingora` (Cloudflare, production-grade but heavier), `trafficcop` (Traefik-compatible), `axum-reverse-proxy` crate (simple drop-in). |
| **Recommendation** | Build simple round-robin first per PROJECT.md requirement. Upgrade to pingora if health checks / circuit breaker needed later. |

**Sources:**
- axum-reverse-proxy crate example: https://crates.io/crates/axum-reverse-proxy
- pingora documentation: https://docs.rs/pingora/latest/pingora/
- palisade crate (has weighted round-robin): https://crates.io/crates/palisade

---

## Dependencies Not Recommended

| Library | Why Not | Alternative |
|---------|---------|-------------|
| **actix-web** | Steeper learning curve, actor model adds complexity, middleware isn't reusable elsewhere | **axum** |
| **rocket** | Slower async adoption, less flexible for proxy use cases | **axum** |
| **warp** | More complex composable filters, smaller ecosystem than Axum | **axum** |
| **sqlx (for SQLite)** | Heavier, compile-time checks add complexity for simple log storage | **rusqlite** |
| **leaky_bucket (crate)** | More complex than needed, less community adoption than tokio-rate-limit | **tokio-rate-limit** |

---

## Cargo.toml Skeleton

```toml
[package]
name = "reversa"
version = "0.1.0"
edition = "2021"
rust-version = "1.56"

[dependencies]
# Core
axum = "0.7"
tokio = { version = "1", features = ["full"] }
hyper = "1"
tower = { version = "0.4", features = ["util"] }
tower-http = { version = "0.6", features = ["trace", "timeout", "compression"] }

# HTTP Client
reqwest = { version = "0.12", features = ["json", "rustls-tls", "proxy"] }

# Rate Limiting
tokio-rate-limit = "0.8"

# Database
rusqlite = { version = "0.39", features = ["bundled"] }

# Logging & Tracing
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["json", "env-filter"] }
tracing-appender = "0.2"

# Metrics (optional)
metrics = "0.24"
metrics-tracing-context = "0.18"

# Config
toml = "0.8"
serde = { version = "1", features = ["derive"] }

# Utilities
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4", "serde"] }
once_cell = "1"
thiserror = "2"
anyhow = "1"

[dev-dependencies]
tokio-test = "0.4"
wiremock = "0.6"

[build-dependencies]
```

---

## Version Verification

| Crate | Version Checked | Source | Date |
|-------|----------------|--------|------|
| axum | 0.7.x | crates.io | 2026-04 |
| tokio | 1.x | crates.io | 2026-04 |
| reqwest | 0.13.2 | GitHub releases | 2026-03-16 |
| tokio-rate-limit | 0.8.1 | crates.io | 2026-03-31 |
| rusqlite | 0.39.0 | crates.io | 2026-03-15 |
| tower | 0.4.x | crates.io | 2026-04 |
| tower-http | 0.6.x | crates.io | 2026-04 |

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|-------------|-------|
| Core framework (Axum) | HIGH | Ecosystem standard, actively maintained, documentation current |
| HTTP client (reqwest) | HIGH | Most popular, stable API |
| Rate limiting | MEDIUM | Newer crate (0.8.x), but design is sound and benchmarks strong |
| Database (rusqlite) | HIGH | Mature, well-documented |
| Logging (tracing) | HIGH | Standard, well-documented |
| Load balancing | MEDIUM | Custom implementation is simple, alternatives less vetted in Axum context |
| Config | HIGH | Standard toml + serde pattern |

---

## Sources Summary

**Primary Sources (authoritative):**
- crates.io package pages (version verification)
- GitHub repositories (maintenance status)
- Official documentation (docs.rs)

**Secondary Sources (verified):**
- DEV Community comparison (2025-08-26)
- Reintech blog (2026-02-15)
- Markaicode comparison (2025-05-25)
- OneUptime tracing guide (2026-01-07)

**Confidence Notes:**
- Version numbers verified via crates.io (2026-04)
- Recommendation rationale based on ecosystem consensus, not single source
- Rate limiting recommendation lower confidence (newer crate, verify in production)