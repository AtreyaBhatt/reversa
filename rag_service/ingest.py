import sqlite3
from datetime import datetime
from pymilvus import (
    connections,
    Collection,
    FieldSchema,
    CollectionSchema,
    DataType,
    utility,
)

from .config import (
    MILVUS_HOST,
    MILVUS_PORT,
    COLLECTION_NAME,
    SQLITE_DB_PATH,
    EMBEDDING_DIMENSION,
)


def get_logs_from_sqlite(limit: int = 100):
    conn = sqlite3.connect(SQLITE_DB_PATH)
    conn.row_factory = sqlite3.Row
    cursor = conn.cursor()

    cursor.execute(
        """
        SELECT id, timestamp, service, method, path, status, 
               latency_ms, upstream, client_ip, request_id
        FROM logs ORDER BY timestamp DESC LIMIT ?
    """,
        (limit,),
    )

    rows = cursor.fetchall()
    conn.close()

    return [dict(row) for row in rows]


def create_collection():
    connections.connect(host=MILVUS_HOST, port=MILVUS_PORT)

    if utility.has_collection(COLLECTION_NAME):
        utility.drop_collection(COLLECTION_NAME)

    fields = [
        FieldSchema(name="id", dtype=DataType.INT64, is_primary=True, auto_id=True),
        FieldSchema(name="log_id", dtype=DataType.INT64),
        FieldSchema(name="timestamp", dtype=DataType.VARCHAR, max_length=256),
        FieldSchema(name="service", dtype=DataType.VARCHAR, max_length=128),
        FieldSchema(name="method", dtype=DataType.VARCHAR, max_length=16),
        FieldSchema(name="path", dtype=DataType.VARCHAR, max_length=512),
        FieldSchema(name="status", dtype=DataType.INT64),
        FieldSchema(name="latency_ms", dtype=DataType.INT64),
        FieldSchema(name="client_ip", dtype=DataType.VARCHAR, max_length=64),
        FieldSchema(name="request_id", dtype=DataType.VARCHAR, max_length=64),
        FieldSchema(
            name="vector", dtype=DataType.FLOAT_VECTOR, dim=EMBEDDING_DIMENSION
        ),
    ]

    schema = CollectionSchema(fields=fields, description="Reversa log entries")
    collection = Collection(name=COLLECTION_NAME, schema=schema)

    index_params = {
        "index_type": "IVF_FLAT",
        "metric_type": "L2",
        "params": {"nlist": 128},
    }
    collection.create_index(field_name="vector", index_params=index_params)

    collection.load()

    return collection


def embed_text(text: str, client) -> list:
    response = client.embeddings.create(
        model="mistralai/mistral-7b-instruct", input=text
    )
    return response.data[0].embedding


def ingest_logs(limit: int = 100):
    from openai import OpenAI

    client = OpenAI(
        api_key=os.getenv("OPENROUTER_API_KEY"), base_url="https://openrouter.ai/api/v1"
    )

    logs = get_logs_from_sqlite(limit)

    if not logs:
        print("No logs to ingest")
        return

    create_collection()
    collection = Collection(COLLECTION_NAME)

    log_ids = []
    timestamps = []
    services = []
    methods = []
    paths = []
    statuses = []
    latency_ms_list = []
    client_ips = []
    request_ids = []
    vectors = []

    for log in logs:
        text = f"{log['method']} {log['path']} -> {log['status']} ({log['latency_ms']}ms) [{log['service']}]"

        try:
            vector = embed_text(text, client)
        except Exception as e:
            print(f"Error embedding: {e}")
            continue

        log_ids.append(log["id"])
        timestamps.append(str(log["timestamp"]))
        services.append(log["service"])
        methods.append(log["method"])
        paths.append(log["path"])
        statuses.append(log["status"])
        latency_ms_list.append(log["latency_ms"])
        client_ips.append(log["client_ip"])
        request_ids.append(log["request_id"])
        vectors.append(vector)

    entities = [
        log_ids,
        timestamps,
        services,
        methods,
        paths,
        statuses,
        latency_ms_list,
        client_ips,
        request_ids,
        vectors,
    ]

    collection.insert(entities)
    collection.flush()

    print(f"Ingested {len(log_ids)} log entries to Milvus")


if __name__ == "__main__":
    import os

    os.makedirs("/home/atreya/data", exist_ok=True)
    os.chdir("/home/atreya/data")
    ingest_logs(100)
