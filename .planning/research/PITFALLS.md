# Domain Pitfalls

**Domain:** Rust API Gateway with RAG Log Analysis  
**Researched:** 2026-04-28  
**Overall Confidence:** HIGH (multiple industry sources verified)

---

## Critical Pitfalls

Mistakes that cause rewrites, production outages, or security breaches.

### Pitfall 1: Gateway as "God Object"

**What goes wrong:** The gateway accumulates business logic beyond its scope—authentication, authorization, data transformation, complex routing rules. The gateway becomes a monolith that blocks traffic when business logic has bugs, creates vendor lock-in, and tanks performance.

**Why it happens:** Teams treat the gateway as a catch-all solution. They add "just one more feature" because it's the entry point. In Rust/Axum, the appeal of having control at the edge leads to over-engineering.

**Consequences:** Latency spikes from blocking operations in the async runtime. Debugging becomes impossible when network errors, infrastructure errors, and business logic errors are indistinguishable. Hard to migrate or upgrade without breaking changes.

**Prevention:** Keep the gateway dumb. Restrict to routing, forwarding, rate limiting (infrastructure tier), and observability. Push auth, complex transforms, and business logic to backend services or BFFs.

**Warning signs:**
- More than 5 middleware layers in the request pipeline
- Business logic appearing in proxy handlers (not just routing)
- Gateway config that requires database queries at request time

**Phase to address:** Phase 1 (Core Proxy) — establish clear boundaries early

---

### Pitfall 2: Single Point of Failure Without HA Planning

**What goes wrong:** A single gateway instance means when it goes down, every backend service is unreachable. No failover, no redundancy, no recovery path.

**Why it happens:** Projects start with "simple deployment" and defer HA until "later." Teams assume they can scale vertically or that failures won't happen to them.

**Consequences:** Complete service outage when the single instance crashes. No way to deploy updates without downtime. Cascading failures when upstream health checks are missing.

**Prevention:** Plan for at least two instances from day one, even if running sequentially in development. Implement health checks that remove unhealthy upstreams. Configure graceful shutdown that drains existing connections before exit.

**Warning signs:**
- No health check endpoint `/health` returning upstream status
- No upstream health detection (removing dead backends from rotation)
- SIGTERM handling that abruptly terminates connections
- No plan for connection draining on shutdown

**Phase to address:** Phase 1 (Core Proxy) — must implement graceful shutdown and health checks before production

---

### Pitfall 3: Rate Limiting After Authentication

**What goes wrong:** Rate limiting checks happen after authentication validates JWTs, queries databases, or verifies API keys. Attackers consume resources authenticating before being rejected.

**Why it happens:** Teams think "authenticated requests need rate limiting" without considering the attack surface. They place auth middleware before rate limiting in the stack.

**Consequences:** Authentication layer becomes a DDoS target. Wasted CPU on invalid authentication attempts. Database/resource exhaustion before rate limiting can help.

**Prevention:** Check rate limit first using network-level identifiers (IP address), then authenticate, then apply per-client limits. The order: (1) IP-based throttle, (2) authenticate, (3) authenticated rate limit.

**Warning signs:**
- Rate limiting middleware placed after authentication middleware
- No unauthenticated rate limiting tier
- High authentication-layer resource consumption

**Phase to address:** Phase 2 (Rate Limiting) — verify middleware ordering

---

### Pitfall 4: Fail-Closed Without Fallback

**What goes wrong:** Rate limiting uses Redis for distributed counters. When Redis is unreachable, the gateway rejects ALL requests (fail-closed). A Redis outage becomes a complete API outage.

**Why it happens:** Teams implement the "correct" distributed rate limiting but forget failure modes. They assume Redis is always available.

**Consequences:** Redis cluster failure causes full service outage. Cache failure becomes an availability failure. Clients can't distinguish rate limiting from infrastructure failure.

**Prevention:** Use fail-open with local in-memory fallback. When Redis is unreachable, switch to per-instance counters with conservative limits (global limit / instance count). Log the fallback event and alert on-call. Resume distributed limiting on recovery.

**Warning signs:**
- No fallback mechanism when rate limit store is unavailable
- Generic 500 errors on Redis connection failure
- No monitoring of rate limiter health/fallback state

**Phase to address:** Phase 2 (Rate Limiting) — implement fallback mechanism

---

### Pitfall 5: Connection Pooling Not Configured

**What goes wrong:** Every proxied request creates a new TCP connection to backends. TLS handshake cost for every request. Rapid connection exhaustion.

**Why it happens:** Default hyper client behavior without connection pooling. Teams focus on "does it work" not "does it scale."

**Consequences:** 10x-100x latency increase from connection overhead. Backend connection exhaustion under load. Poor throughput despite async I/O.

**Prevention:** Configure connection pooling with `pool_max_idle_per_host`. Start with number of worker threads your backends use. Tune based on connection state metrics.

**Warning signs:**
- No connection reuse metrics (connections per upstream)
- High backend connection establishment rate
- Increasing latency correlated with request volume

**Phase to address:** Phase 1 (Core Proxy) — must configure pooling from the start

---

## Moderate Pitfalls

Mistakes that cause degraded performance, debugging difficulty, or operational issues.

### Pitfall 6: Timeout Mismatch

**What goes wrong:** Gateway timeout is shorter than backend response time. Healthy backends return responses that gateways reject as timeouts.

**Why it happens:** Default timeouts are too short for real workloads. Teams test with fast mock backends, deploy with slow production backends.

**Consequences:** Intermittent 504 Gateway Timeout errors despite healthy backends. Request failures during longer operations (file uploads, complex queries).

**Prevention:** Measure realistic backend response times. Set gateway read timeout > 95th percentile backend response time. Configure per-upstream timeouts for heterogeneous backends.

**Warning signs:**
- 504 errors correlated with specific endpoints
- Timeout values at defaults (30s, 60s)
- No per-route or per-upstream timeout configuration

**Phase to address:** Phase 1 (Core Proxy) — configure timeouts in initial implementation

---

### Pitfall 7: Missing Quota Headers

**What goes wrong:** Gateways enforce rate limits but don't tell clients their limits or remaining quota. Clients can't self-regulate.

**Why it happens:** Teams focus on blocking traffic, not client developer experience. Returning 429 without context is "simplest."

**Consequences:** Clients retry immediately without backoff, causing more 429s. Poor developer experience. Support tickets asking "what are my limits?"

**Prevention:** Return standard headers on ALL responses (not just 429): `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`. Include `Retry-After` on 429 responses.

**Warning signs:**
- No rate limit headers in successful responses
- 429 responses without `Retry-After`
- No client-side visibility into rate limit state

**Phase to address:** Phase 2 (Rate Limiting) — include headers in implementation spec

---

### Pitfall 8: Configuration Drift

**What goes wrong:** Gateway config lives in production dashboards or ad-hoc files. Staging and production configs diverge. Nobody knows what's running.

**Why it happens:** "Quick fix" changes in production. No version control for config. No CI/CD pipeline for gateway changes.

**Consequences:** Works in staging, fails in production. Impossible to reproduce issues. Dangerous rollback procedures. Unknown security exposure.

**Prevention:** Store all gateway config in version control (TOML files in this project). Treat config as code. Changes require PRs. Use environment-specific config files, not runtime overrides.

**Warning signs:**
- Config changes made outside version control
- Ad-hoc production overrides without documentation
- No way to reproduce production config in staging

**Phase to address:** Phase 1 (Core Proxy) — establish config management from start

---

### Pitfall 9: Rust Async State Machine Bugs

**What goes wrong:** Polling a `Future` that isn't `Ready` creates busy loops. `AsyncRead` that returns `Ready` without progressing its state machine creates infinite loops. Connection hangs under specific payload patterns.

**Why it happens:** Rust async/await requires understanding wakers, state machines, and poll semantics. Common mistakes include not calling `poll_read` until it stops being `Ready`, or not properly waking on I/O completion.

**Consequences:** 100% CPU on seemingly idle connections. Connection hangs. Hard-to-reproduce hangs under specific request patterns.

**Prevention:** Use battle-tested crates (hyper, reqwest) rather than custom async I/O. Test with realistic payload patterns, not just "does it work." Monitor CPU on idle connections as an early warning.

**Warning signs:**
- CPU spikes without corresponding traffic spikes
- Connections that hang during specific body sizes
- Custom `AsyncRead`/`AsyncWrite` implementations

**Phase to address:** Phase 1 (Core Proxy) — leverage established crates, avoid custom async I/O

---

### Pitfall 10: Poor Observability at Startup

**What goes wrong:** Deploying without metrics, logging structured data, and tracing. First production outage happens blind.

**Why it happens:** "We'll add monitoring later" — a common deferral. Teams focus on feature delivery, not operational readiness.

**Consequences:** No insight into what's failing. Long MTTR. Can't distinguish gateway failures from upstream failures. No baseline for anomalies.

**Prevention:** Implement structured logging, Prometheus metrics, and health checks BEFORE first production deployment. At minimum: request count, latency histogram, error rates by type, upstream health status.

**Warning signs:**
- No metrics endpoint exposed
- Logging lacks request IDs for correlation
- No way to determine if failures are gateway or upstream

**Phase to address:** Phase 1 (Core Proxy) — implement observability from initial implementation

---

## Minor Pitfalls

Developer experience and operational efficiency issues.

### Pitfall 11: WebSocket Upgrade Headers Missing

**What goes wrong:** Routing to WebSocket endpoints without forwarding `Upgrade` and `Connection` headers. WebSocket connections fail to establish.

**Why it happens:** Generic reverse proxy configs for HTTP don't include WebSocket-specific headers. Teams copy configurations from static file serving.

**Consequences:** WebSocket connections reset during handshake. No bidirectional communication. Dashboard real-time features fail.

**Prevention:** Explicitly forward WebSocket upgrade headers. Configure `proxy_set_header Upgrade $http_upgrade;` and `proxy_set_header Connection "upgrade";` for WebSocket routes.

**Warning signs:**
- WebSocket connections that open then immediately reset
- No WebSocket-specific routing configuration
- HTTP/1.1 upgrade not preserved

**Phase to address:** Phase 1 (Core Proxy) — ensure WebSocket support works (even if out of scope for v1, prepare for future)

---

### Pitfall 12: Fixed Window Algorithm Burst Problem

**What goes wrong:** Using fixed window rate limiting allows 2x the configured limit at window boundaries. Clients time requests to exploit this.

**Why it happens:** Fixed window is simplest to implement. Teams don't consider the burst behavior.

**Consequences:** Periods of 2x legitimate traffic. Exploitation at window boundaries. Inconsistent protection.

**Prevention:** Use sliding window or token bucket algorithm. If using fixed window, document the burst behavior and consider tighter limits.

**Warning signs:**
- Burst of traffic at hour/day boundaries
- Correlation of high traffic with time windows
- Fixed window implementation in code

**Phase to address:** Phase 2 (Rate Limiting) — choose algorithm with awareness of burst behavior

---

### Pitfall 13: Load Balancing Without Health Checks

**What goes wrong:** Traffic distributes across all registered upstreams, including dead or degraded ones. Clients receive 502s or slow responses from unhealthy backends.

**Why it happens:** Health checks add complexity. Teams add upstreams and assume they're all healthy.

**Consequences:** Request failures to dead backends. Latency increase from retrying failed requests. No automatic recovery detection.

**Prevention:** Implement active health checks that periodically probe each upstream. Remove unhealthy upstreams from rotation. Return to rotation when health checks pass.

**Warning signs:**
- 502 errors without upstream failure logs
- No health check configuration
- Manual removal of dead upstreams required

**Phase to address:** Phase 1 (Core Proxy) — implement basic health checks alongside load balancing

---

## Phase-Specific Warnings

| Phase Topic | Likely Pitfall | Mitigation |
|-------------|---------------|-------------|
| Phase 1: Core Proxy | Load testing skipped | Test with realistic traffic before declaring "done" |
| Phase 1: Core Proxy | Timeout mismatch | Measure backend response times, set timeouts accordingly |
| Phase 1: Core Proxy | Single point of failure | Design for at least 2 instances from start |
| Phase 2: Rate Limiting | Fail-closed without fallback | Implement in-memory fallback before Redis dependency |
| Phase 2: Rate Limiting | Rate limiting after auth | Verify middleware ordering: limit first, then auth |
| Phase 3: Logging | Silent logging failures | Async log sink must handle backpressure |
| Phase 4: RAG | Embedding pipeline latency | Batch embeddings, don't embed per-request |
| Dashboard | Dashboard coupled to proxy origin | Single origin CORS configuration |

---

## Sources

| Source | Confidence | Key Insight |
|--------|------------|-------------|
| [Rolling Out an API Gateway: Pitfalls, Solutions, and Practical Tips](https://medium.com/@virtualik/rolling-out-an-api-gateway-pitfalls-solutions-and-practical-tips-2fcf2366c30f) | HIGH | Gateway as "God Object", keep it dumb |
| [API Gateway Common Mistakes](https://syncloop.com/blogs/13-04-2025/common-mistakes-in-api-gateway-and-how-to-avoid-them.html) | HIGH | Versioning, observability, security afterthought |
| [API Management Pitfalls](https://api7.ai/blog/5-common-api-management-pitfalls) | HIGH | Zombie APIs, poor observability, gateway bloat |
| [Reverse Proxy Implementation Common Pitfalls](https://berubeconsulting.com/technical/common-pitfalls-implementing-reverse-proxy-architecture/) | HIGH | No monitoring, no HA, config drift |
| [Rate Limiting Anti-Patterns](https://www.whiteboardscale.com/topics/rate-limiter/anti-patterns) | HIGH | Fail-open vs fail-closed, distributed counters |
| [API Throttling Mistakes](https://redis.io/blog/api-throttling-algorithms-patterns/) | HIGH | Identifier strategy, headers, algorithms |
| [Rust Proxy Async Bugs](https://fly.io/blog/taming-rust-proxy/) | MEDIUM | Async state machine bugs in Rust |
| [High Throughput HTTP Proxy in Rust](https://oneuptime.com/blog/post/2026-01-25-high-throughput-http-proxy-rust/view) | MEDIUM | Connection pooling, buffering |

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Gateway architecture pitfalls | HIGH | Multiple sources agree on core patterns |
| Rate limiting pitfalls | HIGH | Well-documented anti-patterns |
| Rust-specific issues | MEDIUM | Fewer sources, Fly.io article most relevant |
| Configuration management | HIGH | Industry consensus on config-as-code |
| Observability | HIGH | Universal agreement on early implementation |