-- Schema cài mới không cần PHP cho bộ nhớ vector của Loom.
-- So hai lần áp file này: deployment/schema/compare-schema.sh
-- Dump 156 migration PHP đưa vào PHP_SCHEMA_SQL khi có artisan migrate.
CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE IF NOT EXISTS loom_memories (
    id bigserial PRIMARY KEY,
    collection text NOT NULL,
    content text NOT NULL,
    metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
    embedding vector(32) NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS loom_memories_collection_idx ON loom_memories (collection);

CREATE INDEX IF NOT EXISTS loom_memories_embedding_idx
    ON loom_memories USING hnsw (embedding vector_cosine_ops);
