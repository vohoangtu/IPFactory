"""Bộ nhớ tình tiết trên pgvector.

ChromaDB không còn được cài. Embedding 32 chiều ở đây là hàm băm ổn định để
lưu và truy hồi không cần tải model. RAG chronicle/wiki dùng cùng bảng.
"""

import hashlib
import math
import os
from typing import Any, Dict, List, Optional

def _log(event: str, **fields) -> None:
    try:
        from core.logging import get_logger
        get_logger(__name__).warning(event, **fields)
    except Exception:
        return

DIMS = 32


def embed_text(text: str, dims: int = DIMS) -> List[float]:
    vector = [0.0] * dims
    for token in text.lower().split():
        digest = hashlib.sha256(token.encode()).digest()
        slot = digest[0] % dims
        sign = 1.0 if digest[1] % 2 == 0 else -1.0
        vector[slot] += sign
    norm = math.sqrt(sum(item * item for item in vector)) or 1.0
    return [item / norm for item in vector]


def vector_literal(values: List[float]) -> str:
    return "[" + ",".join(f"{item:.8f}" for item in values) + "]"


class EpisodicMemoryManager:
    def __init__(self, db_dir: str = "", collection_name: str = "worldos_chronicles", api_key: str = None):
        del db_dir, api_key
        self.collection = collection_name
        self.database_url = os.getenv("LOOM_DATABASE_URL") or os.getenv("DATABASE_URL") or ""
        self.enabled = bool(self.database_url)
        if not self.enabled:
            _log("memory_manager.disabled", reason="vector memory needs LOOM_DATABASE_URL")

    def store_memory(self, prose: str, metadata: Dict[str, Any]) -> Optional[int]:
        if not self.enabled:
            return None
        import json

        import psycopg

        embedding = vector_literal(embed_text(prose))
        with psycopg.connect(self.database_url) as conn:
            with conn.cursor() as cur:
                cur.execute(
                    """
                    INSERT INTO loom_memories (collection, content, metadata, embedding)
                    VALUES (%s, %s, %s::jsonb, %s::vector)
                    RETURNING id
                    """,
                    (self.collection, prose, json.dumps(metadata), embedding),
                )
                row = cur.fetchone()
            conn.commit()
        return int(row[0]) if row else None

    def retrieve_memories(self, query: str, k: int = 3, filter_metadata: Dict[str, Any] = None) -> List[str]:
        if not self.enabled:
            return []
        import psycopg

        embedding = vector_literal(embed_text(query))
        sql = """
            SELECT content
            FROM loom_memories
            WHERE collection = %s
            ORDER BY embedding <=> %s::vector
            LIMIT %s
        """
        params: list[Any] = [self.collection, embedding, k]
        if filter_metadata:
            import json

            sql = """
                SELECT content
                FROM loom_memories
                WHERE collection = %s AND metadata @> %s::jsonb
                ORDER BY embedding <=> %s::vector
                LIMIT %s
            """
            params = [self.collection, json.dumps(filter_metadata), embedding, k]
        with psycopg.connect(self.database_url) as conn:
            with conn.cursor() as cur:
                cur.execute(sql, params)
                return [row[0] for row in cur.fetchall()]
