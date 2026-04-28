# Reversa

## What This Is

Production-grade internal microservices gateway in Rust with reverse proxy, rate limiting, load balancing, structured logging, and RAG-powered log analysis with a Vue dashboard.

## Core Value

A self-hosted API gateway that forwards requests, prevents abuse via rate limiting, distributes load across upstreams, stores structured logs, and provides intelligent log analysis through RAG.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] Reverse proxy core forwarding HTTP requests to registered upstream services
- [ ] Token bucket rate limiting (per-IP and per-service key)
- [ ] Round-robin load balancing across multiple upstreams
- [ ] TOML-based configuration file for services, rate limits, routing
- [ ] Structured request logging (timestamp, service, method, path, status, latency, upstream, client IP)
- [ ] SQLite storage for logs (abstracted behind trait for future Postgres)
- [ ] Async log sink via tokio::mpsc channel
- [ ] /api/metrics and /api/logs REST endpoints
- [ ] Milvus vector DB integration for log embedding
- [ ] RAG ingest pipeline (logs → embed → upsert to Milvus)
- [ ] RAG query pipeline (question → embed → search → LLM → answer)
- [ ] React dashboard with metrics charts, log table, RAG chat panel

### Out of Scope

- GraphQL support — REST only for v1
- OAuth/integrated auth — upstream handles auth
- Multi-region deployment — single instance for v1
- Real-time WebSocket proxying — HTTP/1.1 only

## Context

Greenfield project. Tech stack: Rust/Axum for proxy, Python for RAG, React/Vite for dashboard, Milvus for vector storage.

## Constraints

- **Stable Rust**: No nightly features required
- **Thread-safe rate limiting**: Must not block async handlers
- **API keys**: Loaded from .env, never hardcoded
- **Dashboard origin**: Single origin via proxy

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Rust for proxy | High performance, async native | — Pending |
| SQLite for logs | Simple local dev, trait-abstracted | — Pending |
| Python RAG service | Faster iteration vs Rust ML libs | — Pending |
| OpenRouter API | Free tier for embeddings + LLM | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-04-28 after initialization*