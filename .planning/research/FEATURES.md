# Feature Landscape

**Domain:** API Gateway / Reverse Proxy with RAG Log Analysis
**Project:** Reversa
**Researched:** 2026-04-28
**Confidence:** HIGH

## Executive Summary

Reversa combines a high-performance Rust reverse proxy with intelligent log analysis via RAG. The feature landscape divides into three categories: **table stakes** (required for any gateway to be viable), **differentiators** (RAG-powered log analysis that sets Reversa apart), and **anti-features** (deliberately excluded to maintain focus).

The Rust + Axum proxy core covers all essential gateway capabilities. The Python RAG service adds the unique value prop: users can ask natural language questions about their traffic and receive intelligent answers from historical log data.

## Feature Categories

### Table Stakes

Features users expect from any API gateway. Missing these = product not viable.

| Feature | Complexity | Dependencies | Notes |
|--------|------------|--------------|-------|
| Reverse proxy (HTTP forwarding) | Low | None | Core function: route requests to upstreams by path |
| Load balancing (round-robin) | Low | Multiple upstreams configured | Distribute across N upstream instances |
| Rate limiting (token bucket) | Medium | Per-IP and per-service keys | Must be thread-safe, non-blocking |
| TOML-based configuration | Low | None | Services, routes, rate limits defined in config |
| Structured request logging | Low | None | Timestamp, service, method, path, status, latency, upstream, client IP |
| SQLite log storage | Low | None | Async log sink via tokio::mpsc |
| /api/metrics endpoint | Low | None | Returns aggregated request stats |
| /api/logs endpoint | Low | None | Queryable log entries |

**Complexity rationale:**
- Low = achievable in 1 sprint or less
- Medium = 1-2 sprints, requires careful async design
- High = significant R&D, risk of scope creep

### Differentiators

Features that set Reversa apart from commodity gateways. These deliver competitive advantage.

| Feature | Complexity | Dependencies | Notes |
|--------|------------|--------------|-------|
| RAG ingest pipeline (logs → embed → Milvus) | Medium | Structured logging, Milvus | Logs → embeddings → vector DB upsert |
| RAG query pipeline (question → embed → search → LLM) | High | Ingest pipeline, LLM API | Natural language log analysis |
| Vue dashboard with metrics charts | Medium | /api/metrics | Visual traffic analytics |
| Vue dashboard with log table | Low | /api/logs | Searchable, filterable log view |
| Vue dashboard with RAG chat panel | High | RAG query pipeline | Ask questions about traffic |
| Milvus vector DB integration | Medium | None | Log embeddings storage |
| Token bucket per-service key | Medium | Rate limiting core | Fine-grained control per API consumer |
| Multi-upstream health-aware routing | Medium | Load balancing | Detect failed upstreams, skip them |

**Value proposition:**
- Users don't just see logs—they can *ask questions* like "Why did service X fail at 2 AM?" or "What's my p95 latency for endpoint Y?"
- The combination of structured logging + vector search + LLM creates a new category: *intelligent observability*
- Traditional gateways (Kong, NGINX) log but don't analyze. Splunk/ELK analyze but require query language expertise. Reversa bridges both with natural language.

### Anti-Features

Features to deliberately NOT build. Explicit exclusion prevents scope creep.

| Anti-Feature | Why Avoid | What to Do Instead |
|--------------|----------|-------------------|
| GraphQL support | REST only for v1 (per PROJECT.md) | Upstream GraphQL APIs work fine behind reverse proxy |
| OAuth / integrated auth | Upstream services handle auth | Trust authentication to backend services |
| Multi-region deployment | Single instance for v1 | Add later if geographic distribution needed |
| WebSocket proxying | HTTP/1.1 only (per PROJECT.md) | Dedicated WebSocket gateway later if needed |
| Plugin extensibility (Lua, WASM) | Adds complexity without v1 benefit | Purpose-built, opinionated gateway |
| gRPC proxying | Not in initial scope | Add if upstream services need it |
| OAuth 2.0 token validation | Out of scope per PROJECT.md | Upstream handles |
| mTLS termination | Requires PKI infrastructure | Add if security requirements demand |
| Request/response transformation | Adds significant complexity | Keep simple routing for v1 |
| API monetization / billing | Enterprise feature, later phase | Add if product evolves to SaaS |

## Feature Dependencies

```
## Core Proxy Flow
Reverse Proxy → Load Balancer → Upstream Services
       ↓
  Rate Limiter (blocks before proxy if exceeded)
       ↓
  Structured Logger (always runs)
       ↓
  Async Log Sink (channel-based, non-blocking)
       ↓
  SQLite Storage

## RAG Pipeline Flow
Structured Logger → RAG Ingest Pipeline
       ↓
  Embedding Model (OpenRouter)
       ↓
  Milvus Vector DB

RAG Query → Embedding Model → Milvus Search → LLM Response
                                        ↓
                              Vue Dashboard (Chat Panel)
```

```
Feature A → Feature B means A is required for B to work
```

## MVP Recommendation

**Ship in first milestone:**

1. **Reverse proxy core** (table stakes) — The fundamental value: routing requests
2. **Load balancing** (table stakes) — Basic round-robin across upstreams
3. **Rate limiting** (table stakes) — Per-IP token bucket, prevents abuse
4. **TOML configuration** (table stakes) — Operational foundation
5. **Structured logging + SQLite** (table stakes) — Observability baseline
6. **/api/metrics endpoint** (table stakes) — Basic telemetry

**Ship in second milestone:**

7. **Vue dashboard metrics view** (differentiator) — Visual analytics
8. **Vue dashboard log table** (differentiator) — Log exploration

**Ship in third milestone:**

9. **RAG ingest pipeline** (differentiator) — Log → embeddings
10. **Milvus integration** (differentiator) — Vector storage
11. **RAG query pipeline** (differentiator) — Natural language analysis
12. **Vue dashboard chat panel** (differentiator) — Ask questions about logs

**Defer to later phases:**
- Multi-region deployment (anti-feature for v1)
- Plugin system (anti-feature for v1)
- gRPC/WebSocket support (anti-feature for v1)
- Request transformation (adds unwanted complexity)

## Sources

- Kong Gateway documentation — Rate limiting, plugins, observability patterns
- Zuplo API Management Buyer's Guide 2026 — Feature categorization, DX considerations
- APIScout Best API Gateway Solutions 2026 — Table stakes vs enterprise features
- Crate API Gateway Comparison 2026 — Performance, pricing model analysis
- Toolradar Best API Gateways 2026 — Developer honest guide to tradeoffs