#!/bin/sh
# Khôi phục một file pg_dump custom vào DATABASE_URL hoặc Postgres của compose.
set -eu
dump="${1:?file pg_dump}"
compose="${COMPOSE_FILE:-deployment/docker-compose.prod.yml}"
db="${DB_DATABASE:-worldos}"

if [ -n "${DATABASE_URL:-}" ] && [ -z "${BACKUP_VIA_COMPOSE:-}" ]; then
  pg_restore --clean --if-exists --no-owner --dbname="$DATABASE_URL" "$dump"
else
  docker compose -f "$compose" exec -T postgres \
    pg_restore -U "${DB_USERNAME:-worldos}" -d "$db" --clean --if-exists --no-owner \
    < "$dump"
fi
echo "restored $dump"
