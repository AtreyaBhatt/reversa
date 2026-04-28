from fastapi import FastAPI, Query
from sse_starlette.sse import EventSourceResponse
import json

from .config import (
    OPENROUTER_API_KEY,
    OPENROUTER_BASE_URL,
    TOP_K,
    MILVUS_HOST,
    MILVUS_PORT,
    COLLECTION_NAME,
)
from .ingest import embed_text, get_logs_from_sqlite
from openai import OpenAI

app = FastAPI(title="Reversa RAG Service")

OPENAI_CLIENT = None


def get_client():
    global OPENAI_CLIENT
    if OPENAI_CLIENT is None:
        OPENAI_CLIENT = OpenAI(api_key=OPENROUTER_API_KEY, base_url=OPENROUTER_BASE_URL)
    return OPENAI_CLIENT


@app.get("/health")
def health():
    return {"status": "healthy"}


@app.post("/ingest")
def ingest():
    from .ingest import ingest_logs

    ingest_logs(100)
    return {"status": "ingested"}


@app.get("/logs")
def logs(limit: int = Query(50), offset: int = Query(0)):
    return get_logs_from_sqlite(limit)


@app.post("/embed")
def embed(text: str):
    client = get_client()
    vector = embed_text(text, client)
    return {"embedding": vector}


async def generate_stream(question: str, client):
    from pymilvus import connections, Collection

    connections.connect(host=MILVUS_HOST, port=MILVUS_PORT)
    collection = Collection(COLLECTION_NAME)
    collection.load()

    question_vector = embed_text(question, client)

    search_params = {"metric_type": "L2", "params": {"nlist": TOP_K}}
    results = collection.search(
        data=[question_vector],
        anns_field="vector",
        param=search_params,
        limit=TOP_K,
        expr=None,
        output_fields=[
            "service",
            "method",
            "path",
            "status",
            "latency_ms",
            "client_ip",
        ],
    )

    context = "\n\n".join(
        [
            f"- {r.entity.get('method')} {r.entity.get('path')} -> {r.entity.get('status')} "
            f"({r.entity.get('latency_ms')}ms) [{r.entity.get('service')}]"
            for r in results[0]
        ]
    )

    prompt = f"""Based on the following log entries, answer the question.

Log entries:
{context}

Question: {question}

Answer:"""

    stream = client.chat.completions.create(
        model="meta-llama/llama-3-8b-instruct",
        messages=[{"role": "user", "content": prompt}],
        stream=True,
    )

    for chunk in stream:
        if chunk.choices[0].delta.content:
            yield chunk.choices[0].delta.content


@app.get("/query")
async def query_stream(question: str = Query(...)):
    client = get_client()

    async def event_generator():
        async for chunk in generate_stream(question, client):
            yield {"data": json.dumps({"chunk": chunk})}

    return EventSourceResponse(event_generator())


@app.post("/query")
async def query(question: str):
    from pymilvus import connections, Collection

    client = get_client()

    connections.connect(host=MILVUS_HOST, port=MILVUS_PORT)
    collection = Collection(COLLECTION_NAME)
    collection.load()

    question_vector = embed_text(question, client)

    search_params = {"metric_type": "L2", "params": {"nlist": TOP_K}}
    results = collection.search(
        data=[question_vector],
        anns_field="vector",
        param=search_params,
        limit=TOP_K,
        expr=None,
        output_fields=[
            "service",
            "method",
            "path",
            "status",
            "latency_ms",
            "client_ip",
        ],
    )

    context = "\n\n".join(
        [
            f"- {r.entity.get('method')} {r.entity.get('path')} -> {r.entity.get('status')} "
            f"({r.entity.get('latency_ms')}ms) [{r.entity.get('service')}]"
            for r in results[0]
        ]
    )

    prompt = f"""Based on the following log entries, answer the question.

Log entries:
{context}

Question: {question}

Answer:"""

    response = client.chat.completions.create(
        model="meta-llama/llama-3-8b-instruct",
        messages=[{"role": "user", "content": prompt}],
        stream=False,
    )

    return {
        "answer": response.choices[0].message.content,
        "sources": [
            {
                "method": r.entity.get("method"),
                "path": r.entity.get("path"),
                "status": r.entity.get("status"),
                "latency_ms": r.entity.get("latency_ms"),
                "service": r.entity.get("service"),
            }
            for r in results[0]
        ],
    }


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(app, host="0.0.0.0", port=8001)
