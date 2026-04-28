# Reversa Roadmap

## Phases

- [ ] **Phase 1: Gateway Core** - HTTP request forwarding with TOML config
- [ ] **Phase 2: Rate Limiting & Load Balancing** - Token bucket rate limiting and round-robin balancing
- [ ] **Phase 3: Structured Logging & Storage** - Async log sink with SQLite persistence
- [ ] **Phase 4: Metrics Endpoint** - REST endpoints for metrics and logs
- [ ] **Phase 5: RAG Log Analysis** - Embedding pipeline and query interface

---

## Phase Details

### Phase 1: Gateway Core

**Goal:** Users can forward HTTP requests to registered upstream services via reverse proxy

**Depends on:** Nothing (first phase)

**Requirements:** PROXY-01, PROXY-02, PROXY-03, PROXY-04

**Success Criteria** (what must be TRUE):
  1. User can define upstream services in config.toml and have them loaded
  2. User can make HTTP requests to the gateway and see them forwarded to correct upstream
  3. User can observe X-Request-ID header in both request and response
  4. User experiences low-latency proxying via connection pooling

**Plans:** 4 plans
- [ ] 01-PLAN-01.md — Config and HTTP client
- [ ] 01-PLAN-02.md — Proxy handler and request ID
- [ ] 01-PLAN-03.md — Integration tests
- [ ] 01-PLAN-04.md — Verification

---

### Phase 2: Rate Limiting & Load Balancing

**Goal:** Users can prevent abuse through rate limiting and distribute load across upstreams

**Depends on:** Phase 1

**Requirements:** RATE-01, RATE-02, RATE-03, PROXY-05, LB-01, LB-02, LB-03

**Success Criteria** (what must be TRUE):
  1. User making excessive requests receives 429 responses after rate limit exceeded
  2. User can see X-RateLimit-Limit and X-RateLimit-Remaining headers in responses
  3. User can define per-service rate limits in config and have them enforced
  4. User requests are distributed across multiple registered upstreams in rotation
  5. User requests fail gracefully when all upstreams are unhealthy

**Plans:** 3 plans
- [ ] 02-PLAN-01.md — Rate limiting config and implementation
- [ ] 02-PLAN-02.md — Load balancer and proxy integration
- [ ] 02-PLAN-03.md — Verification tests

---

### Phase 3: Structured Logging & Storage

**Goal:** Users can capture, store, and query structured request logs

**Depends on:** Phase 1

**Requirements:** LOG-01, LOG-02, LOG-03, STORE-01, STORE-02

**Success Criteria** (what must be TRUE):
  1. User can see structured log entries with timestamp, service, method, path, status, latency, upstream, client IP
  2. User can query recent logs via /api/logs endpoint with pagination
  3. User logs survive gateway restart (SQLite persistence)
  4. User can swap SQLite for Postgres later without code changes (storage trait)

**Plans:** 4 plans
- [ ] 03-PLAN-01.md — Log types and storage trait
- [ ] 03-PLAN-02.md — Async log sink integration
- [ ] 03-PLAN-03.md — JSON tracing
- [ ] 03-PLAN-04.md — Verification tests

---

### Phase 4: Metrics Endpoint

**Goal:** Users can access aggregated system metrics via REST API

**Depends on:** Phase 3

**Requirements:** API-01, API-02, API-03

**Success Criteria** (what must be TRUE):
  1. User can GET /api/metrics and receive aggregated statistics (request count, latency, error rate)
  2. User can GET /api/logs and receive paginated log entries with filters
  3. User can GET /api/health and receive health status

**Plans:** 3 plans
- [ ] 04-PLAN-01.md — Metrics aggregator and storage queries
- [ ] 04-PLAN-02.md — REST API endpoints
- [ ] 04-PLAN-03.md — Verification tests

---

### Phase 5: RAG Log Analysis

**Goal:** Users can analyze logs using natural language through RAG

**Depends on:** Phase 4

**Requirements:** RAG-01, RAG-02, RAG-03, RAG-04, RAG-05, RAG-06, RAG-07

**Success Criteria** (what must be TRUE):
  1. User logs are automatically embedded and stored in Milvus vector database
  2. User can POST natural language questions to /api/ask and receive answers
  3. User can see relevant log excerpts included with LLM answers
  4. User experiences streaming responses from the LLM

**Plans:** 3 plans
- [ ] 05-PLAN-01.md — RAG service infrastructure
- [ ] 05-PLAN-02.md — RAG ingest pipeline
- [ ] 05-PLAN-03.md — RAG query endpoint

---

### Phase 6: Dashboard

**Goal:** Users can visualize metrics, browse logs, and query via chat interface

**Depends on:** Phase 5

**Requirements:** UI-01, UI-02, UI-03, UI-04, UI-05, UI-06

**Success Criteria** (what must be TRUE):
  1. User can view a dashboard with request volume, latency p50/p95, error rate charts
  2. User can browse and filter log entries in a table with pagination
  3. User can type natural language questions and receive AI-powered answers
  4. User interface is responsive and built with React + Vite + TypeScript + Tailwind

**Plans:** 4 plans
- [ ] 06-01-PLAN.md — Vue.js scaffold with Vite, TypeScript, Tailwind
- [ ] 06-02-PLAN.md — MetricsPanel with Chart.js visualization
- [ ] 06-03-PLAN.md — LogTable with pagination and filters
- [ ] 06-04-PLAN.md — RagChat with streaming responses

**UI hint:** yes

---

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|---------------|--------|-----------|
| 1. Gateway Core | 0/4 | Planned | - |
| 2. Rate Limiting & Load Balancing | 0/3 | Planned | - |
| 3. Structured Logging & Storage | 0/4 | Planned | - |
| 4. Metrics Endpoint | 3/3 | Planned | - |
| 5. RAG Log Analysis | 3/3 | Planned | - |
| 6. Dashboard | 0/4 | Planned | - |

---

*Roadmap created: 2026-04-28*