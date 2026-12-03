#!/bin/sh
# Sao lưu Postgres (pg_dump) và, khi có Neo4j, một bản cypher của đồ thị.
# WAL: xem docs/OPERATIONS.md. Script này là bản logic, không thay archive_command.
set -eu
out="${1:?thư mục đích}"
compose="${COMPOSE_FILE:-deployment/docker-compose.prod.yml}"
mkdir -p "$out"
stamp=$(date -u +%Y%m%dT%H%M%SZ)

if [ -n "${DATABASE_URL:-}" ] && [ -z "${BACKUP_VIA_COMPOSE:-}" ]; then
  pg_dump --format=custom --file="$out/postgres-$stamp.dump" "$DATABASE_URL"
else
  docker compose -f "$compose" exec -T postgres \
    pg_dump -U "${DB_USERNAME:-worldos}" -d "${DB_DATABASE:-worldos}" --format=custom \
    > "$out/postgres-$stamp.dump"
fi

if [ -n "${NEO4J_PASSWORD:-}" ]; then
  if [ -n "${BACKUP_VIA_COMPOSE:-}" ] || [ -z "${DATABASE_URL:-}" ]; then
    docker compose -f "$compose" exec -T neo4j \
      cypher-shell -u neo4j -p "$NEO4J_PASSWORD" --format plain \
      "MATCH (a)-[r]->(b) RETURN id(a), labels(a), properties(a), type(r), properties(r), id(b), labels(b), properties(b);" \
      > "$out/neo4j-$stamp.cypher" || true
  fi
fi
echo "$out/postgres-$stamp.dump"
