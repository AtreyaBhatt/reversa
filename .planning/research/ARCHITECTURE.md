# Architecture Patterns

**Domain:** API Gateway with RAG Log Analysis  
**Project:** Reversa  
**Researched:** 2026-04-28  

## Executive Summary

Reversa is a production-grade internal microservices gateway combining a Rust-based reverse proxy with Python-powered RAG log analysis. The architecture follows a **3-service pattern**: Gateway Service (Rust/Axum), RAG Service (Python), and Dashboard (React). Each service has distinct responsibilities with clear boundaries and communication protocols. Data flows bidirectionally: client requests through the gateway to upstreams, and logs from gateway to RAG pipeline for intelligent analysis.

This document establishes the component boundaries, data flow patterns, and recommended build order. The architecture prioritizes separation of concerns between the high-performance proxy layer and the compute-intensive ML pipeline.

---

## Architecture Overview

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              External Clients                                │
│                    (Browser, Mobile App, Services)                          │
└─────────────────────────────────────┬───────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                         GATEWAY SERVICE (RUST)                               │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Router    │→ │Rate Limiter │→ │Load Balancer│→ │  Upstream Client   │ │
│  │  (Axum)     │  │ (flurry)    │  │ (round-robin│  │  (hyper)           │ │
│  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────────────┘ │
│           │                                                          │       │
│           ▼                                                          ▼       │
│  ┌─────────────────────────────────┐                      ┌───────────────┐ │
│  │    Log Collector                │                      │ Upstream      │ │
│  │    (tokio::mpsc channel)       │                      │ Services      │ │
│  └─────────────────────────────────┘                      └───────────────┘ │
│           │                                                           │       │
└───────────┼───────────────────────────────────────────────────────────┼───────┘
            │                                                           │
            │ HTTP (JSON logs)                                         │
            ▼                                                           │
┌─────────────────────────────────────────────────────────────────────────────┐
│                          RAG SERVICE (PYTHON)                                │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Log Ingest  │→ │ Embedding   │→ │  Milvus     │→ │  Query Pipeline     │ │
│  │ (batcher)   │  │ (OpenRouter│  │ (vector DB) │  │  (retrieval + LLM)  │ │
│  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────────────┘ │
│                                                                              │
└─────────────────────────────────────┬───────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                         DASHBOARD (REACT/VITE)                              │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                         │
│  │  Metrics    │  │   Log UI   │  │  RAG Chat   │                         │
│  │   Panel     │  │   Table    │  │   Panel     │                         │
│  └─────────────┘  └─────────────┘  └─────────────┘                         │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Component Boundaries

### Gateway Service (Rust/Axum)

The Gateway Service handles all cross-cutting concerns: routing, authentication enforcement (via API keys), rate limiting, load balancing, and request logging. It sits between external clients and upstream services, acting as the single entry point.

| Component | Responsibility | Public API | Communicates With |
|-----------|---------------|------------|-------------------|
| **Router** | Path-based request routing to upstream services | Axum Router with nested routes | RateLimiter, LoadBalancer, LogCollector |
| **RateLimiter** | Token bucket rate limiting per IP and per service key | Middleware layer, async acquire() | UpstreamClient (for 429 responses) |
| **LoadBalancer** | Round-robin distribution across multiple upstreams | Selects upstream from pool | UpstreamClient |
| **UpstreamClient** | HTTP client for forwarding requests to upstreams | hyper Client with connection pooling | Upstream services |
| **LogCollector** | Structured log capture via tokio::mpsc | Async channel receiver, writes to SQLite | SQLite, RAG Service (via HTTP) |
| **ConfigLoader** | TOML-based configuration management | Loads services, rate limits, routing rules | All components |
| **MetricsEndpoint** | /api/metrics REST endpoint | JSON metrics export | Dashboard |
| **LogEndpoint** | /api/logs REST endpoint | Paginated log JSON | Dashboard |

### RAG Service (Python)

The RAG Service handles log ingestion, embedding generation, vector storage, and query answering. It transforms raw logs into semantic embeddings for intelligent search and analysis.

| Component | Responsibility | Public API | Communicates With |
|-----------|---------------|------------|-------------------|
| **LogIngest** | Batch processing of incoming logs from Gateway | POST /api/ingest endpoint | Gateway Service |
| **Chunker** | Splits logs into context windows for embedding | Internal function | EmbeddingService |
| **EmbeddingService** | Generates vector embeddings via OpenRouter | OpenRouter embedding API | Chunker, Milvus |
| **MilvusClient** | Vector database operations (upsert, search) | Python pymilvus API | EmbeddingService, QueryPipeline |
| **QueryPipeline** | Embed query → search Milvus → generate answer | POST /api/query endpoint | Milvus, LLM |
| **LLMClient** | Generates natural language answers from context | OpenRouter chat API | QueryPipeline |

### Dashboard (React/Vite)

The Dashboard provides visualization of metrics, logs, and an interactive chat interface for RAG queries. It consumes the Gateway's REST endpoints and the RAG Service's query endpoint.

| Component | Responsibility | Public API | Communicates With |
|-----------|---------------|------------|-------------------|
| **MetricsPanel** | Display request counts, latency histograms, rate limit hits | React components reading /api/metrics | Gateway Service |
| **LogTable** | Paginated log viewer with filtering | React table with /api/logs | Gateway Service |
| **RAGChatPanel** | Chat interface for log queries | Form submission to /api/query | RAG Service |

---

## Data Flow

### Request-Response Flow (Proxy Path)

```
1. Client Request
   ↓
2. Router (Axum) - matches path to service route
   ↓
3. RateLimiter - checks token bucket, rejects with 429 if exceeded
   ↓
4. LoadBalancer - selects upstream from pool (round-robin)
   ↓
5. UpstreamClient - forwards request to selected upstream
   ↓
6. Upstream Response
   ↓
7. LogCollector - captures structured log (timestamp, service, method, 
                   path, status, latency, upstream, client_ip)
   ↓
8. SQLite (async write via tokio::mpsc)
   ↓
9. Response to Client
```

### Log Ingestion Flow (RAG Path)

```
1. LogCollector buffers logs in memory
   ↓
2. Batch trigger (time-based or size-based)
   ↓
3. HTTP POST to RAG Service /api/ingest
   ↓
4. LogIngest receives JSON logs
   ↓
5. Chunker creates fixed-size text windows
   ↓
6. EmbeddingService calls OpenRouter embeddings API
   ↓
7. MilvusClient upserts vectors with metadata
   ↓
8. Acknowledgment to Gateway
```

### RAG Query Flow (Analysis Path)

```
1. User types question in Dashboard chat panel
   ↓
2. RAGChatPanel POSTs to RAG Service /api/query
   ↓
3. QueryPipeline embeds question via EmbeddingService
   ↓
4. MilvusClient performs similarity search (top-k)
   ↓
5. Retrieved context passed to LLMClient
   ↓
6. OpenRouter generates natural language answer
   ↓
7. Response to Dashboard
```

### Dashboard Data Flow (Metrics/Logs Path)

```
1. Dashboard loads on user visit
   ↓
2. MetricsPanel fetches GET /api/metrics from Gateway
   ↓
3. LogTable fetches GET /api/logs?page=N&limit=50
   ↓
4. Gateway queries SQLite, returns JSON
   ↓
5. Dashboard renders components
```

---

## Inter-Service Communication Protocols

| Path | Protocol | Format | Notes |
|------|----------|--------|-------|
| Client → Gateway | HTTP/1.1 | Raw HTTP | Terminated at Gateway |
| Gateway → Upstream | HTTP/1.1 | Raw HTTP | Forwarded as-is |
| Gateway → RAG | HTTP POST | JSON | Batch log push |
| Gateway → Dashboard | HTTP (via proxy) | HTML/JS/CSS | Gateway routes /dashboard to static |
| Dashboard → Gateway APIs | HTTP GET/POST | JSON | Fetched via fetch() in browser |
| Dashboard → RAG | HTTP POST | JSON | Direct API call (or proxied through Gateway) |
| RAG → Milvus | gRPC (pymilvus) | Binary protocol | Localhost connection |
| RAG → OpenRouter | HTTPS REST | JSON | External API |

---

## Data Storage Boundaries

| Storage | Owner | Purpose | Schema |
|---------|-------|---------|--------|
| **SQLite** | Gateway | Structured request logs | logs(id, timestamp, service, method, path, status, latency_ms, upstream_url, client_ip) |
| **Milvus** | RAG | Log embeddings | collection(logs) with vector field + metadata (timestamp, service, level) |

---

## Suggested Build Order

The build order respects component dependencies and enables incremental validation:

### Phase 1: Gateway Core (Foundational)

**Goal:** Functional reverse proxy with basic routing.

```
1. ConfigLoader - TOML parsing for services/upstreams
2. Router - Axum router with path-based routing
3. UpstreamClient - hyper HTTP client with connection pooling
4. Basic request forwarding (no rate limiting yet)
5. Manual testing: curl → Gateway → upstream service
```

**Why first:** The proxy is the core value. Without it, nothing else matters. Start simple, validate forwarding works before adding complexity.

**Validation:** `curl http://localhost:4000/api/users` proxies to configured upstream.

### Phase 2: Rate Limiting & Load Balancing

**Goal:** Abuse prevention and horizontal scaling.

```
6. RateLimiter - Token bucket with flurry (lock-free concurrent hashmap)
7. LoadBalancer - Round-robin across multiple upstreams per service
8. Middleware wiring - Rate limit wraps router
```

**Why second:** Rate limiting requires the router to be functional. Load balancing requires multiple upstreams to be configured. Both are essential for production readiness.

**Validation:** Send >rate limit requests, verify 429. Configure 2 upstreams, verify round-robin.

### Phase 3: Structured Logging & Storage

**Goal:** Log persistence for analysis.

```
9. LogCollector - tokio::mpsc channel for async logging
10. SQLite integration with sqlx
11. Structured log model (timestamp, service, method, path, status, latency, upstream, client_ip)
12. Log endpoint - /api/logs with pagination
```

**Why third:** Logging depends on routing and response capture. Must have request/response flow before logging makes sense.

**Validation:** Make 100 requests, query /api/logs, verify all recorded.

### Phase 4: Metrics Endpoint

**Goal:** Observable system for dashboard.

```
13. MetricsAggregator - In-memory counters (request_count, latency histogram, rate_limit_hits)
14. /api/metrics endpoint - JSON export
15. Integration with tracing crate for structured logging output
```

**Why fourth:** Metrics depend on having traffic (Phase 3) and rate limiting (Phase 2) to measure. Deliver dashboard data source.

**Validation:** /api/metrics returns JSON with request counts and latency p50/p95/p99.

### Phase 5: RAG Service - Log Ingestion

**Goal:** Vector embedding pipeline.

```
16. LogIngest endpoint - POST /api/ingest
17. Chunking logic - split logs into context windows
18. EmbeddingService - OpenRouter embedding API integration
19. MilvusClient - upsert vectors with metadata
20. Batch processing from Gateway (time-windowed flush)
```

**Why fifth:** RAG ingestion needs the Gateway's log output (Phase 3). Establish the pipeline before building the query side.

**Validation:** Push 1000 logs, query Milvus directly, verify vectors exist.

### Phase 6: RAG Service - Query Pipeline

**Goal:** Natural language log analysis.

```
21. QueryPipeline - embed + search + generate
22. /api/query endpoint - POST with question
23. LLMClient - OpenRouter chat API with context injection
24. Basic prompt engineering for log analysis
```

**Why sixth:** Query pipeline depends on Milvus having data (Phase 5). This is the final RAG capability.

**Validation:** Ask "show me error logs from the past hour", get natural language answer.

### Phase 7: Dashboard

**Goal:** User interface for metrics, logs, and chat.

```
25. React app setup with Vite
26. MetricsPanel - request count, latency charts
27. LogTable - paginated log viewer with service/level filtering
28. RAGChatPanel - chat interface to RAG Service
29. Proxy dashboard static files through Gateway
```

**Why seventh:** Dashboard consumes APIs built in Phases 3-6. Build the backend first, then wire the frontend.

**Validation:** Open dashboard, see live metrics, browse logs, ask RAG a question.

---

## Component Dependency Matrix

| Component | Depends On | Required For Phase |
|-----------|-----------|-------------------|
| Router | ConfigLoader | 1 |
| UpstreamClient | - | 1 |
| RateLimiter | Router | 2 |
| LoadBalancer | UpstreamClient | 2 |
| LogCollector | Router, UpstreamClient | 3 |
| SQLite | LogCollector | 3 |
| LogEndpoint | SQLite | 3 |
| MetricsAggregator | Router, RateLimiter | 4 |
| MetricsEndpoint | MetricsAggregator | 4 |
| LogIngest | LogCollector (data source) | 5 |
| EmbeddingService | LogIngest | 5 |
| MilvusClient | EmbeddingService | 5 |
| QueryPipeline | MilvusClient | 6 |
| LLMClient | QueryPipeline | 6 |
| Dashboard | All endpoints | 7 |

---

## Scalability Considerations

### At 100 Users (Current Scope)

- **Gateway:** Single Axum instance sufficient. SQLite for logs is fine.
- **RAG:** Single Python process, embedded Milvus (or local milvus-lite).
- **Dashboard:** Single React dev server.

### At 10,000 Users (Medium Term)

- **Gateway:** Consider multiple Gateway instances behind a load balancer. SQLite may bottleneck on writes → migrate to PostgreSQL (abstracted behind trait).
- **RAG:** Scale Python workers horizontally. Move to standalone Milvus cluster.
- **Dashboard:** Build production bundle, serve via Gateway.

### At 1,000,000 Users (Long Term)

- **Gateway:** Kubernetes deployment with horizontal pod autoscaling. Rate limiting state moves to Redis (shared state).
- **RAG:** Multiple embedding workers, milvus cluster with read replicas. Consider caching frequent queries.
- **Dashboard:** CDN for static assets, API gateway handling dashboard traffic.

---

## Anti-Patterns to Avoid

### 1. Gateway as Database

**What:** Storing application state in the Gateway.
**Why bad:** Complicates scaling, introduces coupling, risks data loss on restart.
**Instead:** Gateway remains stateless; external databases handle state.

### 2. Synchronous Logging Blocking Request Path

**What:** Waiting for database write before responding to client.
**Why bad:** Latency spikes when DB is slow.
**Instead:** Use tokio::mpsc channel, fire-and-forget log write.

### 3. Tight Coupling Between Gateway and RAG

**What:** Gateway directly calls RAG embed function.
**Why bad:** Gateway should not know about ML infrastructure.
**Instead:** Gateway POSTs JSON to RAG Service; RAG handles embedding internally.

### 4. Storing Raw Logs in Vector Database

**Why bad:** Milvus is optimized for embeddings, not full-text search.
**Instead:** Store in SQLite + Milvus for embeddings only.

### 5. No Request Tracing

**What:** Missing correlation IDs across services.
**Why bad:** Impossible to trace a request through Gateway → RAG → LLM.
**Instead:** Include trace_id in all log metadata, pass via HTTP headers.

---

## Configuration-Driven Architecture

The Gateway uses TOML for declarative configuration. This keeps the architecture flexible without code changes:

```toml
# services.conf
[[services]]
name = "users"
upstreams = ["http://localhost:3001", "http://localhost:3002"]
path_prefix = "/api/users"

[[services.rate_limits]]
key = "ip"           # per-IP limiting
requests = 100       # tokens per window
window_seconds = 60 # window duration

[[services.rate_limits]]
key = "api_key"     # per-API-key limiting  
requests = 1000
window_seconds = 60
```

This design allows:
- Adding new services without deployment
- Adjusting rate limits without restart
- Changing upstream pools dynamically

---

## Sources

### API Gateway Patterns

- **ASOasis** - "API Gateway Design Patterns: A Practical, High-Performance Guide" (March 2026) - HIGH confidence
- **Zylos Research** - "API Gateway Patterns and Architecture: Design, Tools, and Best Practices in 2026" (February 2026) - HIGH confidence
- **APIScout** - "API Gateway Patterns for Microservices 2026" (March 2026) - HIGH confidence
- **ToolBrew** - "API Gateway Patterns: Complete Guide to Designing Scalable Microservices Architecture" (January 2025) - MEDIUM confidence

### Rust Reverse Proxy Implementation

- **axum-reverse-proxy crate** - Tom Lubenow (December 2024) - HIGH confidence - Actual Rust implementation patterns
- **tokio-rs/axum examples** - Official examples (2021) - HIGH confidence
- **GitHub co42/axum-reverse-proxy** - Alternative implementation reference (2025) - MEDIUM confidence

### RAG Pipeline Architecture

- **NVIDIA Developer Blog** - "Build a Log Analysis Multi-Agent Self-Corrective RAG System" (October 2025) - HIGH confidence
- **Nic Chin** - "RAG Architecture in Production: Building a 12-Component System at 96.8% Accuracy" (February 2026) - HIGH confidence
- **CodeWheel AI** - "RAG Architecture Guide: Hybrid Search & Security" (June 2025) - MEDIUM confidence

### Rate Limiting

- **tokio-rate-limit crate** - Daniel Curtis (November 2025) - HIGH confidence - Token bucket with lock-free design
- **async-rate-limiter crate** - Community (August 2024) - MEDIUM confidence - Alternative implementation

### Structured Logging

- **OneUptime** - "How to Structure Logs Properly in Rust with tracing" (January 2026) - HIGH confidence
- **OpenTelemetry in Rust** - Dev.to (April 2026) - HIGH confidence
- **tokio-rs/tracing-opentelemetry** - Official crate - HIGH confidence

---

## Confidence Assessment

| Area | Confidence | Reason |
|------|------------|--------|
| API Gateway patterns | HIGH | Multiple sources agree on core patterns; well-established in production |
| Rust reverse proxy architecture | HIGH | Official Axum examples + multiple crate implementations validate patterns |
| RAG pipeline components | HIGH | Industry references (NVIDIA, production architectures) confirm 12-component model |
| Rate limiting in Rust | HIGH | Multiple crates implement token bucket with similar patterns |
| Build order | MEDIUM | Derived from dependencies; no single canonical source |
| Scalability projections | LOW | Projections based on general principles; need validation at scale |

---

## Research Gaps

- **Phase-specific routing:** How to implement content-based routing beyond path matching (e.g., header-based, GraphQL operation type)
- **Circuit breaker pattern:** Not included in current scope but needed for production resilience
- **Service mesh integration:** Future consideration for east-west traffic
- **Multi-tenant isolation:** Out of scope for v1 but architecture should not preclude it

---

## Conclusion

Reversa's architecture follows well-established API gateway patterns with a deliberate separation between the high-performance Rust proxy and the compute-intensive Python RAG pipeline. The component boundaries are clear: Gateway handles routing/limiting/logging, RAG handles embedding/retrieval/generation, Dashboard handles visualization. The build order prioritizes the proxy core first, then adds resilience features, logging, metrics, RAG capabilities, and finally the user interface.

Key architectural decisions:
- **Async log channel** prevents blocking request path
- **TOML configuration** enables declarative routing without code changes  
- **Trait-abstracted storage** (SQLite → Postgres, Milvus standalone) prepares for scale
- **Separate RAG service** keeps ML concerns out of the hot path

The architecture is production-ready for the current scope while maintaining clear evolution paths for higher scale.