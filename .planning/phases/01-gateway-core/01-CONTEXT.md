# Phase 1: Gateway Core - Context

**Gathered:** 2026-04-28
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase delivers a working reverse proxy that forwards HTTP requests to registered upstream services. Users define services in config.toml, requests are routed based on path prefix, and responses return with request IDs for tracing.

</domain>

<decisions>
## Implementation Decisions

### Routing & Path Handling
- **D-01:** Path prefix is stripped before forwarding to upstream services
  - Example: `/api/v1/users` → upstream receives `/users`
  - Rationale: Upstreams typically serve their own API root, not the gateway's prefixed paths

### Agent's Discretion
- Connection pooling configuration: Use reqwest defaults with tuning if needed
- Request timeout values: Use sensible defaults (30s connect, 60s read)
- Error response format: JSON with error message and request_id
- Health check implementation: Simple /health returning service status

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

- `.planning/PROJECT.md` — Core value, constraints (stable Rust, .env for API keys)
- `.planning/REQUIREMENTS.md` — PROXY-01 through PROXY-04 requirements
- `.planning/ROADMAP.md` — Phase 1 success criteria
- No external specs — requirements fully captured in decisions above

</canonical_refs>

<code_context>
## Existing Code Insights

### Project State
- Greenfield project — no existing code
- CLAUDE.md exists with project metadata and GSD workflow guidance

### Architecture Notes
- Proxy to be implemented in Rust with Axum
- Config via TOML file (config.toml)
- Middleware pattern for request ID injection

</code_context>

<specifics>
## Specific Ideas

No specific implementation references — open to standard Axum patterns for reverse proxy.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 01-gateway-core*
*Context gathered: 2026-04-28*