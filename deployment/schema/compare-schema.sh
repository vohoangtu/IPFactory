#!/bin/sh
# So pg_dump --schema-only của hai cách cài baseline.
# Cần psql/pg_dump và một role tạo được database (DATABASE_URL trỏ tới database postgres).
set -eu
url="${DATABASE_URL:?}"
admin="${ADMIN_DATABASE_URL:-$url}"
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
apply() {
  db="$1"
  psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS $db;"
  psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE $db;"
  target=$(printf '%s' "$admin" | sed "s|/[^/]*$|/$db|")
  psql "$target" -v ON_ERROR_STOP=1 -f "$root/deployment/schema/baseline.sql" >/dev/null
  pg_dump --schema-only --no-owner --no-privileges "$target" | sed '/^--/d;/^$/d' | sort > "/tmp/$db.schema"
}
apply worldos_schema_a
apply worldos_schema_b
diff -u /tmp/worldos_schema_a.schema /tmp/worldos_schema_b.schema
if [ -n "${PHP_SCHEMA_SQL:-}" ]; then
  psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS worldos_schema_php;"
  psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE worldos_schema_php;"
  phpurl=$(printf '%s' "$admin" | sed "s|/[^/]*$|/worldos_schema_php|")
  psql "$phpurl" -v ON_ERROR_STOP=1 -f "$PHP_SCHEMA_SQL" >/dev/null
  pg_dump --schema-only --no-owner --no-privileges "$phpurl" | sed '/^--/d;/^$/d' | sort > /tmp/worldos_schema_php.schema
  diff -u /tmp/worldos_schema_a.schema /tmp/worldos_schema_php.schema
fi
echo "schema compare ok"
