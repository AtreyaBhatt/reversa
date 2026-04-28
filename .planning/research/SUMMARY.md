# Project Research Summary

**Project:** Reversa  
**Domain:** Rust API Gateway with RAG Log Analysis  
**Researched:** 2026-04-28  
**Confidence:** HIGH

## Executive Summary

Reversa is a high-performance internal microservices gateway combining a Rust-based reverse proxy with Python-powered RAG log analysis. The architecture follows a 3-service pattern: Gateway Service (Rust/Axum), RAG Service (Python), and Dashboard (React/Vue). The gateway handles routing, rate limiting, and observability while the RAG service transforms logs into searchable embeddings via Milvus, enabling natural language log analysis.

Research strongly recommends using **axum 0.7.x** as the core framework (built by Tokio team, Tower-compatible ecosystem), **tokio-rate-limit 0.8.x** for lock-free rate limiting, and **rusqlite** for log storage with a trait abstraction for future Postgres migration. The key risk is over-engineering the gateway—keep it dumb (routing, forwarding, infrastructure rate limiting) and push business logic to backend services. Rate limiting must come BEFORE authentication in the middleware stack to prevent DDoS on the auth layer. The 7-phase build order prioritizes the proxy core first, then adds resilience, logging, metrics, RAG capabilities, and finally the dashboard.

## Key Findings

### Recommended Stack

The technology stack is well-established with high confidence. Axum 0.7.x is the clear winner for the web framework—built by the Tokio team, uses Tower middleware (same ecosystem as Hyper and Tonic), and provides type-safe extractors with compile-time correctness. Tokio 1.x is the de facto standard async runtime with no reason to consider async-std. For HTTP proxying, reqwest 0.13.x provides connection pooling critical for proxy workloads with rustls for TLS.

**Core technologies:**
- **axum 0.7.x**: Web framework — built by Tokio team, Tower-compatible, type-safe extractors
- **tokio 1.x**: Async runtime — de facto standard, no reason to consider alternatives
- **reqwest 0.13.x**: HTTP client — connection pooling built-in, critical for proxy workloads
- **tokio-rate-limit 0.8.x**: Rate limiting — lock-free token bucket (17.5M+ ops/sec), drop-in Axum middleware
- **rusqlite 0.39.x**: Database — mature, simple for log storage, trait-abstractable for Postgres migration
- **tracing 0.1.x**: Logging — span-based structured logging, zero-cost when disabled
- **tower 0.4.x + tower-http 0.6.x**: Middleware — framework-agnostic, learn once reuse everywhere
- **Custom load balancer**: Round-robin with Arc + AtomicUsize — simple to implement, upgrade to pingora if circuit breaker needed

### Expected Features

**Must have (table stakes):**
- Reverse proxy core (HTTP forwarding) — the fundamental value proposition
- Load balancing (round-robin) — distribute across N upstream instances
- Rate limiting (token bucket) — per-IP and per-service keys, thread-safe and non-blocking
- TOML-based configuration — services, routes, rate limits in declarative config
- Structured request logging — timestamp, service, method, path, status, latency, upstream, client IP
- SQLite log storage — async log sink via tokio::mpsc
- /api/metrics and /api/logs endpoints — basic telemetry and log querying

**Should have (competitive differentiators):**
- RAG ingest pipeline (logs → embed → Milvus) — transforms logs into searchable embeddings
- RAG query pipeline (question → embed → search → LLM) — natural language log analysis
- Vue dashboard — metrics charts, log table, RAG chat panel
- Per-service rate limiting — fine-grained control per API consumer
- Health-aware routing — detect failed upstreams, skip them in rotation

**Defer (v2+):**
- GraphQL support, OAuth integrated auth, multi-region deployment, WebSocket proxying, plugin extensibility (Lua/WASM), gRPC proxying, request/response transformation, API monetization

### Architecture Approach

The architecture separates the high-performance Rust proxy from the compute-intensive Python RAG pipeline. Gateway Service handles cross-cutting concerns (routing, rate limiting, load balancing, logging). RAG Service handles embedding generation, vector storage (Milvus), and LLM-powered query answering. Dashboard provides visualization and chat interface.

**Major components:**
1. **Gateway Router (Axum)** — Path-based request routing to upstream services
2. **Rate Limiter (flurry)** — Token bucket rate limiting per IP and per service key
3. **Load Balancer** — Round-robin distribution across multiple upstreams
4. **Log Collector** — Structured log capture via tokio::mpsc channel
5. **RAG Service (Python)** — Log ingest, embedding, Milvus operations, query pipeline
6. **Dashboard (Vue)** — Metrics panel, log table, RAG chat panel

### Critical Pitfalls

1. **Gateway as "God Object"** — Over-engineering the gateway with business logic blocks traffic and tanks performance. Prevention: Keep gateway dumb—restrict to routing, forwarding, rate limiting, and observability. Push auth, transforms, and business logic to backend services.

2. **Rate Limiting After Authentication** — Rate limiting checks happening after auth validates JWTs or API keys allows attackers to consume resources before being rejected. Prevention: Check rate limit first using IP address, then authenticate, then apply per-client limits.

3. **Fail-Closed Without Fallback** — Using Redis for distributed counters; when Redis is unreachable, gateway rejects ALL requests. Prevention: Implement fail-open with local in-memory fallback when rate limit store is unavailable.

4. **Connection Pooling Not Configured** — Every proxied request creates new TCP connection to backends, causing 10x-100x latency increase. Prevention: Configure connection pooling with `pool_max_idle_per_host` from the start.

5. **Single Point of Failure** — Single gateway instance means complete outage when it crashes. Prevention: Design for at least two instances, implement health checks, graceful shutdown with connection draining.

## Implications for Roadmap

Based on research, a 7-phase approach is recommended. The build order respects component dependencies and enables incremental validation. Each phase delivers a working system increment.

### Phase 1: Gateway Core (Foundational)
**Rationale:** The proxy is the core value. Without request forwarding, nothing else matters. Start simple, validate forwarding works before adding complexity.

**Delivers:** Functional reverse proxy with basic routing
**Features:** Reverse proxy (HTTP forwarding), TOML configuration, connection pooling, basic health check
**Uses:** axum 0.7.x, tokio, hyper (via reqwest), toml + serde
**Implements:** ConfigLoader, Router, UpstreamClient
**Avoids:** Pitfall 5 (connection pooling), Pitfall 6 (timeout mismatch), Pitfall 2 (single point of failure—implement graceful shutdown)
**Pitfalls to address:** Configure connection pooling from start; measure backend response times for timeout calibration; implement graceful shutdown; establish observability (structured logging, health endpoint) from day one

### Phase 2: Rate Limiting & Load Balancing
**Rationale:** Rate limiting requires the router to be functional. Load balancing requires multiple upstreams. Both are essential for production readiness.

**Delivers:** Abuse prevention and horizontal scaling support
**Features:** Rate limiting (token bucket), round-robin load balancing, per-service rate limits
**Uses:** tokio-rate-limit 0.8.x, tower middleware
**Implements:** RateLimiter, LoadBalancer, middleware wiring
**Avoids:** Pitfall 3 (rate limiting after auth—verify middleware order), Pitfall 4 (fail-closed), Pitfall 12 (fixed window burst—use token bucket), Pitfall 13 (LB without health checks)
**Pitfalls to address:** Verify rate limiting middleware BEFORE authentication; implement in-memory fallback when rate limit store is unavailable; return X-RateLimit-* headers on all responses

### Phase 3: Structured Logging & Storage
**Rationale:** Logging depends on routing and response capture. Must have request/response flow before logging makes sense.

**Delivers:** Persistent observability foundation
**Features:** Structured logging, SQLite storage, /api/logs endpoint with pagination
**Uses:** rusqlite 0.39.x, tracing, tokio::mpsc
**Implements:** LogCollector, SQLite integration, LogEndpoint
**Avoids:** Pitfall 9 (Rust async state machine bugs—use battle-tested crates), async channel for non-blocking log writes
**Pitfalls to address:** Async log sink must handle backpressure; implement spawn_blocking for sync rusqlite

### Phase 4: Metrics Endpoint
**Rationale:** Metrics depend on having traffic (Phase 3) and rate limiting (Phase 2). Deliver dashboard data source.

**Delivers:** Observable system for dashboard
**Features:** Metrics aggregator, /api/metrics endpoint
**Uses:** metrics 0.24.x, tracely
**Implements:** MetricsAggregator, MetricsEndpoint
**Avoids:** Pitfall 10 (poor observability at startup)
**Pitfalls to address:** Implement Prometheus-style metrics before first production deployment; include request count, latency histogram, error rates by type

### Phase 5: RAG Service - Log Ingestion
**Rationale:** RAG ingestion needs the Gateway's log output (Phase 3). Establish the pipeline before building the query side.

**Delivers:** Vector embedding pipeline for log analysis
**Features:** Log ingest endpoint, embedding service, Milvus integration
**Uses:** Python, OpenRouter embeddings API, Milvus (pymilvus)
**Implements:** LogIngest, Chunking logic, EmbeddingService, MilvusClient
**Avoids:** Anti-pattern (Gateway knowing about ML infrastructure—Gateway POSTs JSON, RAG handles embedding)
**Pitfalls to address:** Batch embeddings to avoid per-request latency; implement time-windowed flush from Gateway

### Phase 6: RAG Service - Query Pipeline
**Rationale:** Query pipeline depends on Milvus having data (Phase 5). This is the final RAG capability.

**Delivers:** Natural language log analysis
**Features:** Query pipeline, /api/query endpoint, LLM-powered answers
**Uses:** OpenRouter chat API, Milvus similarity search
**Implements:** QueryPipeline, LLMClient
**Avoids:** Storing raw logs in vector DB (Milvus is for embeddings, not full-text)
**Pitfalls to address:** Proper prompt engineering for log analysis context

### Phase 7: Dashboard
**Rationale:** Dashboard consumes APIs built in Phases 3-6. Build the backend first, then wire the frontend.

**Delivers:** User interface for metrics, logs, and chat
**Features:** Vue dashboard with metrics panel, log table, RAG chat panel
**Uses:** Vue/Vite, Axum static file serving
**Implements:** MetricsPanel, LogTable, RAGChatPanel
**Avoids:** Dashboard coupled to proxy origin
**Pitfalls to address:** Single origin CORS configuration for API calls

### Phase Ordering Rationale

- **Proxy core first**: Nothing else matters without request forwarding. Validate the hot path before adding features.
- **Rate limiting before logging**: Rate limiting is infrastructure, logs are observability. Infrastructure first.
- **RAG ingest before query**: Need vectors in Milvus before queries work. Pipeline order matters.
- **Dashboard last**: Frontend depends on backend APIs. Build the data layer first.
- **Observability from Phase 1**: Don't defer monitoring. Implement structured logging, health checks, and metrics before production.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 5 (RAG Ingestion)**: Milvus schema design, batching strategy, embedding model selection. NVIDIA and production RAG architectures suggest this needs careful design.
- **Phase 6 (RAG Query)**: LLM prompt engineering for log analysis, context window management. Sparse documentation for this specific use case.
- **Phase 7 (Dashboard)**: Vue component architecture, real-time updates (WebSocket vs polling). Standard patterns exist but RAG chat integration is novel.

Phases with standard patterns (skip research-phase):
- **Phase 1 (Core Proxy)**: Axum routing, hyper client, connection pooling—well-documented with official examples.
- **Phase 2 (Rate Limiting)**: Tower middleware patterns, token bucket algorithm—established patterns.
- **Phase 3 (Logging)**: tokio::mpsc, rusqlite with spawn_blocking—standard Rust async patterns.
- **Phase 4 (Metrics)**: Prometheus metrics pattern—universal standard.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Verified via crates.io (2026-04), ecosystem consensus, multiple comparisons agree |
| Features | HIGH | Based on Kong, Zuplo, APIScout feature comparisons; well-established categories |
| Architecture | HIGH | Official Axum examples, NVIDIA/industry RAG architectures, production patterns |
| Pitfalls | HIGH | Multiple industry sources agree on core pitfalls; Rust async bugs medium confidence |

**Overall confidence:** HIGH

### Gaps to Address

- **Circuit breaker pattern**: Not in current scope but needed for production resilience. Flag for Phase 2+ implementation.
- **Multi-tenant isolation**: Out of scope for v1 but architecture should not preclude it. Add as architectural note.
- **Phase-specific routing beyond path matching**: Header-based routing, content-type routing not covered. Needs validation if needed.
- **Service mesh integration**: Future consideration for east-west traffic, not addressed in research.

## Sources

### Primary (HIGH confidence)
- crates.io package pages — Stack verification (version, maintenance status, community adoption)
- GitHub repositories — reqwest (11.5K stars), axum official examples
- Official docs.rs — tokio-rate-limit, tower, tower-http
- NVIDIA Developer Blog — RAG architecture patterns (October 2025)
- Rolling Out an API Gateway (Medium) — Gateway pitfalls and solutions
- API Gateway Common Mistakes (Syncloop) — Versioning, observability, security

### Secondary (MEDIUM confidence)
- DEV Community comparison — Axum vs Actix (2025-08-26)
- Reintech blog — Rust framework comparison (2026-02-15)
- Fly.io — Rust async proxy bugs (specific patterns, fewer sources)
- CodeWheel AI — RAG architecture guide (hybrid search patterns)

### Tertiary (LOW confidence)
- Projections for 10K/1M users — General principles, needs validation at scale
- Specific rate limiter crate (tokio-rate-limit 0.8.x) — Newer crate (Nov 2025), verify in production

---

*Research completed: 2026-04-28*
*Ready for roadmap: yes*