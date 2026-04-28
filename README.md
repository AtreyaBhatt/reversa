# Reversa

Production-grade internal microservices gateway in Rust with reverse proxy, rate limiting, load balancing, structured logging, and RAG-powered log analysis with a Vue dashboard.

## Features

- **Reverse Proxy** — Forward HTTP requests to registered upstream services with path prefix stripping
- **Rate Limiting** — Token bucket rate limiting per IP address and per service
- **Load Balancing** — Round-robin distribution across upstream services with health awareness
- **Structured Logging** — Request logs stored in SQLite with async write support
- **REST API** — `/api/metrics`, `/api/logs`, `/api/health` endpoints
- **RAG Log Analysis** — Intelligent log queries via Milvus embeddings + LLM
- **Dashboard** — Vue.js dashboard with metrics charts, log explorer, and RAG chat

## Architecture

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Dashboard     │────▶│  Rust Gateway  │────▶│  Upstream API  │
│  (Vue.js :3000)  │     │  (Axum :8080)   │     │  (localhost)   │
└─────────────────┘     └────────┬────────┘     └─────────────────┘
                                │
                       ┌────────┴────────┐
                       │                 │
                       ▼                 ▼
                 ┌──────────┐      ┌──────────┐
                 │ SQLite   │      │ Python  │
                 │ (logs)   │      │ RAG Svc │
                 └──────────┘      │(:8001) │
                                   └──┬─────┘
                                      │
                                      ▼
                               ┌──────────┐
                               │ Milvus   │
                               │(Docker)  │
                               └──────────┘
```

## Quick Start

### Prerequisites

- Rust 1.56+
- Node.js 18+
- Python 3.10+
- Docker & Docker Compose

### 1. Start the Gateway

```bash
cargo run --package reversa
```

The gateway runs on `http://localhost:8080`

### 2. Start the Dashboard (Optional)

```bash
cd dashboard
npm install
npm run dev
```

Dashboard runs on `http://localhost:3000`

### 3. Start RAG Service (Optional)

```bash
cd rag_service
pip install -r requirements.txt
cp .env.example .env  # Add your OPENROUTER_API_KEY
python -m uvicorn api:app --reload
```

RAG service runs on `http://localhost:8001`

### 4. Start Milvus (Optional)

```bash
docker-compose up -d
```

Milvus runs on `http://localhost:19530`
Attu UI on `http://localhost:3000`

## Configuration

Edit `config.toml` to register upstream services:

```toml
[[services]]
name = "api"
base_url = "http://localhost:3001"
prefix = "/api"
[services.rate_limits]
requests_per_second = 100
burst = 200

[[services]]
name = "auth"
base_url = "http://localhost:3002"
prefix = "/auth"
[services.rate_limits]
requests_per_second = 50
burst = 100

[server]
host = "0.0.0.0"
port = 8080

[rate_limit.defaults]
requests_per_second = 100
burst = 200
```

## API Endpoints

| Endpoint | Description |
|---------|-------------|
| `GET /api/metrics` | Aggregated statistics (request count, latency, errors) |
| `GET /api/logs` | Paginated log entries |
| `GET /api/health` | Health check |
| `POST /rag/query` | RAG log analysis |

### Example Requests

```bash
# Health check
curl http://localhost:8080/api/health

# Metrics
curl http://localhost:8080/api/metrics

# Logs (paginated)
curl "http://localhost:8080/api/logs?limit=50&offset=0"

# Proxy to upstream
curl http://localhost:8080/api/users
```

## Project Structure

```
reversa/
├── src/                    # Rust gateway
│   ├── main.rs            # Entry point
│   ├── proxy.rs          # Reverse proxy handler
│   ├── rate_limiter.rs  # Token bucket rate limiter
│   ├── load_balancer.rs # Round-robin LB
│   ├── log.rs           # LogEntry type
│   ├── storage/mod.rs   # SQLite storage
│   ├── metrics.rs      # Metrics aggregator
│   └── api/mod.rs       # REST endpoints
├── config.toml           # Service configuration
├── rag_service/         # Python RAG service
│   ├── api.py          # Query endpoint
│   ├── ingest.py      # Embedding pipeline
│   ├── config.py       # Settings
│   └── requirements.txt
├── dashboard/           # Vue.js dashboard
│   ├── src/components/
│   │   ├── MetricsPanel.vue
│   │   ├── LogTable.vue
│   │   └── RagChat.vue
│   └── vite.config.ts
└── docker-compose.yml    # Milvus + Attu
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| Gateway | Rust, Axum, Tokio |
| HTTP Client | reqwest |
| Rate Limiting | DashMap (token bucket) |
| Database | SQLite (rusqlite) |
| Logging | tracing |
| RAG | Python, LangChain, Milvus |
| Embeddings | OpenRouter (mistral-7b-instruct) |
| LLM | OpenRouter (llama-3-8b-instruct) |
| Dashboard | Vue 3, Chart.js, Tailwind |

## Environment Variables

### RAG Service (.env)

```
OPENROUTER_API_KEY=your_api_key_here
MILVUS_HOST=localhost
MILVUS_PORT=19530
SQLITE_DB_PATH=reversa.db
```

## License

MIT