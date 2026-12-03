#!/bin/sh
# Kiểm tra pg_dump/pg_restore và một vòng lưu-truy hồi pgvector.
set -eu
url="${DATABASE_URL:?}"
export PGPASSWORD="${PGPASSWORD:-secret}"
# `-d postgres` cạnh một URI làm psql bỏ host và nối socket local.
admin=$(printf '%s' "$url" | sed 's|/[^/]*$|/postgres|')
psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS worldos_backup_roundtrip;"
psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE worldos_backup_roundtrip;"
roundtrip=$(printf '%s' "$url" | sed 's|/[^/]*$|/worldos_backup_roundtrip|')
psql "$roundtrip" -v ON_ERROR_STOP=1 -c "CREATE TABLE keep (id int); INSERT INTO keep VALUES (7);"
pg_dump --format=custom --file=/tmp/worldos-roundtrip.dump "$roundtrip"
psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE worldos_backup_roundtrip;"
psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE worldos_backup_roundtrip;"
pg_restore --no-owner --dbname="$roundtrip" /tmp/worldos-roundtrip.dump
test "$(psql "$roundtrip" -tAc 'SELECT id FROM keep')" = "7"
psql "$url" -v ON_ERROR_STOP=1 -c "CREATE EXTENSION IF NOT EXISTS vector;"
psql "$url" -v ON_ERROR_STOP=1 -f narrative-loom/sql/001_pgvector_memory.sql
vec="[1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]"
psql "$url" -v ON_ERROR_STOP=1 -c "INSERT INTO loom_memories (collection, content, embedding) VALUES ('ci', 'harbor', '$vec');"
found=$(psql "$url" -tAc "SELECT content FROM loom_memories ORDER BY embedding <=> '$vec' LIMIT 1")
test "$found" = "harbor"
PYTHONPATH=narrative-loom python3 -c 'from utils.memory_manager import embed_text; a=embed_text("harbor tide"); b=embed_text("desert salt"); assert a==embed_text("harbor tide") and sum(x*y for x,y in zip(a,a)) > sum(x*y for x,y in zip(a,b))'
echo "data check ok"
