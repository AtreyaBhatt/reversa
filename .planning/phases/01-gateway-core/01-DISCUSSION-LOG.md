# Phase 1: Gateway Core - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-04-28
**Phase:** 1-gateway-core
**Areas discussed:** Routing & Path Handling

---

## Routing & Path Handling

| Option | Description | Selected |
|--------|-------------|----------|
| Strip Prefix | Strip matched prefix before forwarding (e.g., /api/v1/users → /users) | ✓ |
| Pass-through | Forward the original path unchanged (e.g., /api/v1/users → /api/v1/users) | |
| Host-based Only | Prefix is service identifier, upstream handles routing | |

**User's choice:** Strip Prefix (Recommended)
**Notes:** Upstreams typically serve their own API root, not the gateway's prefixed paths

---

## Agent's Discretion

- Connection pooling: Use reqwest defaults with tuning if needed
- Request timeouts: 30s connect, 60s read
- Error responses: JSON with error message and request_id
- Health check: Simple /health returning service status

## Deferred Ideas

None — discussion stayed within phase scope.