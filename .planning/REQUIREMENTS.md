# Requirements: Reversa

**Defined:** 2026-04-28
**Core Value:** A self-hosted API gateway that forwards requests, prevents abuse via rate limiting, distributes load across upstreams, stores structured logs, and provides intelligent log analysis through RAG.

## v1 Requirements

### Proxy Core

- [ ] **PROXY-01**: User can forward HTTP requests to registered upstream services via reverse proxy
- [ ] **PROXY-02**: Service configuration loaded from TOML config file (config.toml)
- [ ] **PROXY-03**: Request ID injection via middleware (X-Request-ID header)
- [ ] **PROXY-04**: Connection pooling configured for upstream HTTP client

### Rate Limiting

- [ ] **RATE-01**: Token bucket rate limiting applied per client IP address
- [ ] **PROXY-05**: Token bucket rate limiting applied per service key
- [ ] **RATE-02**: Rate limit headers included in responses (X-RateLimit-Limit, X-RateLimit-Remaining)
- [ ] **RATE-03**: Fail-open with in-memory fallback when rate limiter unavailable

### Load Balancing

- [ ] **LB-01**: Round-robin load distribution across registered upstream services
- [ ] **LB-02**: Service health awareness (skip unhealthy upstreams)
- [ ] **LB-03**: Graceful handling when all upstreams are unhealthy

### Structured Logging

- [ ] **LOG-01**: Structured log entry captured per request (timestamp, service, method, path, status, latency, upstream, client IP)
- [ ] **LOG-02**: Async log sink via tokio::mpsc channel
- [ ] **LOG-03**: JSON formatted logs via tracing

### Storage

- [ ] **STORE-01**: Logs stored in SQLite for local development
- [ ] **STORE-02**: Storage trait abstracted for future Postgres support

### REST Endpoints

- [ ] **API-01**: GET /api/metrics endpoint returns aggregated statistics
- [ ] **API-02**: GET /api/logs endpoint returns paginated log entries
- [ ] **API-03**: GET /api/health endpoint for health checks

### RAG Pipeline

- [ ] **RAG-01**: RAG ingest pipeline reads logs from SQLite
- [ ] **RAG-02**: OpenRouter API integration for embeddings
- [ ] **RAG-03**: Log entries chunked and embedded (one log = one chunk)
- [ ] **RAG-04**: Embeddings upserted to Milvus vector DB
- [ ] **RAG-05**: POST /api/ask endpoint for natural language log queries
- [ ] **RAG-06**: Query pipeline: embed question → ANN search → top-k logs → LLM → answer
- [ ] **RAG-07**: Streaming LLM response support

### Dashboard

- [ ] **UI-01**: React + Vite + TypeScript scaffolded
- [ ] **UI-02**: Tailwind CSS integrated
- [ ] **UI-03**: Recharts integration for metrics visualization
- [ ] **UI-04**: MetricsPanel component showing request volume, latency p50/p95, error rate
- [ ] **UI-05**: LogTable component with pagination and filters (service, status, time range)
- [ ] **UI-06**: RagChat component for natural language log queries

## v2 Requirements

### Advanced Load Balancing

- **LB-04**: Weighted round-robin
- **LB-05**: Least connections
- **LB-06**: Circuit breaker pattern

### Enhanced Logging

- **LOG-04**: Structured log rotation
- **LOG-05**: Log retention policies

### Advanced RAG

- **RAG-08**: Multi-modal log analysis
- **RAG-09**: Alerting based on log patterns

### Advanced Dashboard

- **UI-07**: Custom time range selection
- **UI-08**: Export logs to CSV

## Out of Scope

| Feature | Reason |
|---------|--------|
| GraphQL support | REST only for v1 |
| OAuth/integrated auth | Upstream services handle auth |
| Multi-region deployment | Single instance for v1 |
| WebSocket proxying | HTTP/1.1 only for v1 |
| Plugin extensibility | Keep gateway dumb |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| PROXY-01 | Phase 1 | Pending |
| PROXY-02 | Phase 1 | Pending |
| PROXY-03 | Phase 1 | Pending |
| PROXY-04 | Phase 1 | Pending |
| RATE-01 | Phase 2 | Pending |
| PROXY-05 | Phase 2 | Pending |
| RATE-02 | Phase 2 | Pending |
| RATE-03 | Phase 2 | Pending |
| LB-01 | Phase 2 | Pending |
| LB-02 | Phase 2 | Pending |
| LB-03 | Phase 2 | Pending |
| LOG-01 | Phase 3 | Pending |
| LOG-02 | Phase 3 | Pending |
| LOG-03 | Phase 3 | Pending |
| STORE-01 | Phase 3 | Pending |
| STORE-02 | Phase 3 | Pending |
| API-01 | Phase 4 | Pending |
| API-02 | Phase 4 | Pending |
| API-03 | Phase 4 | Pending |
| RAG-01 | Phase 5 | Pending |
| RAG-02 | Phase 5 | Pending |
| RAG-03 | Phase 5 | Pending |
| RAG-04 | Phase 5 | Pending |
| RAG-05 | Phase 5 | Pending |
| RAG-06 | Phase 5 | Pending |
| RAG-07 | Phase 5 | Pending |
| UI-01 | Phase 6 | Pending |
| UI-02 | Phase 6 | Pending |
| UI-03 | Phase 6 | Pending |
| UI-04 | Phase 6 | Pending |
| UI-05 | Phase 6 | Pending |
| UI-06 | Phase 6 | Pending |

**Coverage:**
- v1 requirements: 32 total
- Mapped to phases: 32
- Unmapped: 0 ✓

---
*Requirements defined: 2026-04-28*
*Last updated: 2026-04-28 after initial definition*