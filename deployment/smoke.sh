#!/bin/sh
# Smoke cho deployment/docker-compose.smoke.yml. Cần curl và python3.
set -eu
base="${SMOKE_URL:-http://127.0.0.1:8088}"
compose="${SMOKE_COMPOSE:-deployment/docker-compose.smoke.yml}"

i=0
while [ "$i" -lt 30 ]; do
  if curl -fsS "$base/up" >/dev/null; then
    break
  fi
  i=$((i + 1))
  sleep 2
done
curl -fsS "$base/up" >/dev/null

docker compose -f "$compose" exec -T postgres \
  psql -U worldos -d worldos -v ON_ERROR_STOP=1 < deployment/smoke.sql

email="smoke-$(date +%s)@example.com"
code=$(curl -sS -o /tmp/worldos-smoke.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -d "{\"name\":\"Smoke\",\"email\":\"$email\",\"password\":\"correct-horse\",\"password_confirmation\":\"correct-horse\"}" \
  "$base/api/auth/register")
test "$code" = "201"
python3 -c 'import json; d=json.load(open("/tmp/worldos-smoke.json")); assert "|" in d["access_token"] and d["token_type"]=="Bearer"'
echo "smoke ok"
