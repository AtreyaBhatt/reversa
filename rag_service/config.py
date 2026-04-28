import os
from dotenv import load_dotenv

load_dotenv()

OPENROUTER_API_KEY = os.getenv("OPENROUTER_API_KEY", "")
MILVUS_HOST = os.getenv("MILVUS_HOST", "localhost")
MILVUS_PORT = os.getenv("MILVUS_PORT", "19530")
COLLECTION_NAME = "reversa_logs"

OPENROUTER_BASE_URL = "https://openrouter.ai/api/v1"
OPENROUTER_MODEL = "mistralai/mistral-7b-instruct"
OPENROUTER_LLM_MODEL = "meta-llama/llama-3-8b-instruct"

SQLITE_DB_PATH = "reversa.db"

TOP_K = 5
EMBEDDING_DIMENSION = 768
