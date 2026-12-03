#!/bin/sh
# Áp 156 migration PHP lên Postgres Timescale rồi ghi pg_dump --schema-only.
# Chạy trên runner CI: service postgres ở 127.0.0.1:5432, docker --network host.
set -eu
url="${DATABASE_URL:?}"
admin=$(printf '%s' "$url" | sed 's|/[^/]*$|/postgres|')
psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS worldos_php_schema;"
psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE worldos_php_schema;"
out="${1:-deployment/schema/php-schema.sql}"
docker run --network host --rm -v "$PWD":/work -w /work php:8.3-cli bash -lc '
  set -eu
  apt-get update
  apt-get install -y libpq-dev unzip git curl
  docker-php-ext-install pdo_pgsql
  curl -sS https://getcomposer.org/installer | php -- --install-dir=/usr/local/bin --filename=composer
  cd /work/backend
  cat > .env << EOF
APP_NAME=WorldOS
APP_ENV=local
APP_KEY=base64:dGhpcy1pcy1hLXRlc3Qta2V5LWZvci1zY2hlbWEtZXhwb3J0ISE=
APP_DEBUG=true
DB_CONNECTION=pgsql
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=worldos_php_schema
DB_USERNAME=worldos
DB_PASSWORD=secret
EOF
  composer install --no-dev --no-interaction --prefer-dist --ignore-platform-reqs
  php artisan migrate --force
  rm -f .env
'
phpurl=$(printf '%s' "$url" | sed 's|/[^/]*$|/worldos_php_schema|')
pg_dump --schema-only --no-owner --no-privileges "$phpurl" \
  | sed -e '/^\\restrict /d' -e '/^\\unrestrict /d' > "$out"
normalize() {
  sed -e '/^\\restrict /d' -e '/^\\unrestrict /d' -e '/^--/d' -e '/^$/d' "$1"
}
normalize "$out" > /tmp/worldos-php.schema
normalize deployment/schema/baseline.sql > /tmp/worldos-baseline.schema
diff -u /tmp/worldos-baseline.schema /tmp/worldos-php.schema
psql "$admin" -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS worldos_schema_baseline;"
psql "$admin" -v ON_ERROR_STOP=1 -c "CREATE DATABASE worldos_schema_baseline;"
baseurl=$(printf '%s' "$url" | sed 's|/[^/]*$|/worldos_schema_baseline|')
psql "$baseurl" -v ON_ERROR_STOP=1 -f deployment/schema/baseline.sql >/dev/null
echo "schema compare ok: $out"
