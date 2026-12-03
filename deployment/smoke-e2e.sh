#!/bin/sh
# Login, list universes, advance one tick through the engine, then read Centrifugo history.
set -eu
base="${SMOKE_URL:-http://127.0.0.1}"
compose="${SMOKE_COMPOSE:-deployment/docker-compose.e2e.yml}"
api_key="${CENTRIFUGO_API_KEY:-changeme_centrifugo_api}"

i=0
while [ "$i" -lt 40 ]; do
  if curl -fsS "$base/health" >/dev/null; then
    break
  fi
  i=$((i + 1))
  sleep 3
done
curl -fsS "$base/health" >/dev/null

docker compose -f "$compose" exec -T postgres \
  psql -U worldos -d worldos -v ON_ERROR_STOP=1 < deployment/smoke-e2e.sql

email="e2e-$(date +%s)@example.com"
code=$(curl -sS -o /tmp/worldos-e2e-reg.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -d "{\"name\":\"E2E\",\"email\":\"$email\",\"password\":\"correct-horse\",\"password_confirmation\":\"correct-horse\"}" \
  "$base/api/auth/register")
test "$code" = "201"
token=$(python3 -c 'import json; print(json.load(open("/tmp/worldos-e2e-reg.json"))["access_token"])')

code=$(curl -sS -o /tmp/worldos-e2e-create.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -H "authorization: Bearer $token" \
  -d '{"name":"Harbor","base_genre":"maritime"}' \
  "$base/api/worldos/universes")
test "$code" = "201"
uid=$(python3 -c 'import json; print(json.load(open("/tmp/worldos-e2e-create.json"))["data"]["id"])')

code=$(curl -sS -o /tmp/worldos-e2e-hook.json -w '%{http_code}' -X POST \
  -H 'content-type: application/json' -d '{"type":"other"}' \
  "$base/api/narrative-loom/webhook")
test "$code" = "401"

code=$(curl -sS -o /tmp/worldos-e2e-ws.json -w '%{http_code}' -X POST "$base/api/worldos/centrifugo/token")
test "$code" = "200"
python3 -c 'import json; token=json.load(open("/tmp/worldos-e2e-ws.json"))["token"]; assert token.count(".")==2, token'

curl -fsS "$base/api/apex/settings" -o /tmp/worldos-e2e-apex.json
python3 -c 'import json; body=json.load(open("/tmp/worldos-e2e-apex.json")); assert isinstance(body["general"], list) and isinstance(body["physics"], list)'

curl -fsS "$base/api/worldos/service-status" -o /tmp/worldos-e2e-status.json
python3 -c 'import json; body=json.load(open("/tmp/worldos-e2e-status.json")); assert body["services"]["database"]["status"]=="ok", body'

code=$(curl -sS -o /tmp/worldos-e2e-fork.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -H "authorization: Bearer $token" \
  -d '{"tick":1,"name":"Harbor branch"}' \
  "$base/api/worldos/universes/$uid/fork")
test "$code" = "201"
curl -fsS -H "authorization: Bearer $token" "$base/api/worldos/universes/$uid/forks" -o /tmp/worldos-e2e-forks.json
UID_="$uid" python3 -c 'import json,os; uid=int(os.environ["UID_"]); rows=json.load(open("/tmp/worldos-e2e-forks.json"))["data"]; assert any(row["name"]=="Harbor branch" for row in rows), rows'
curl -fsS "$base/api/worldos/observatory/universes/$uid/feed" -o /tmp/worldos-e2e-feed.json
python3 -c 'import json; body=json.load(open("/tmp/worldos-e2e-feed.json")); assert "data" in body and "meta" in body and body["meta"]["count"]==len(body["data"])'
curl -fsS "$base/api/apex/wavefunction/$uid" -o /tmp/worldos-e2e-wave.json
UID_="$uid" python3 -c 'import json,os; body=json.load(open("/tmp/worldos-e2e-wave.json"))["data"]; assert body["universe_id"]==int(os.environ["UID_"])'

curl -fsS "$base/api/worldos/universes" -o /tmp/worldos-e2e-list.json
UID_="$uid" python3 -c 'import json,os; uid=int(os.environ["UID_"]); rows=json.load(open("/tmp/worldos-e2e-list.json"))["data"]; assert any(row["id"]==uid and row["name"]=="Genesis of Harbor" for row in rows), rows'

docker compose -f "$compose" exec -T postgres psql -U worldos -d worldos -v ON_ERROR_STOP=1 <<SQL
INSERT INTO actors (universe_id, name, archetype, traits, metrics, is_alive)
VALUES
  (${uid}, 'Ada', 'sage', '{"Dominance":0.2,"Curiosity":0.4}', '{"influence":0.5}', true),
  (${uid}, 'Bea', 'guard', '{"Dominance":0.8,"Curiosity":0.1}', '{"influence":0.5}', true);
INSERT INTO institutional_entities
  (universe_id, name, entity_type, ideology_vector, org_capacity, institutional_memory, influence_map, spawned_at_tick)
VALUES
  (${uid}, 'Harbor Guild', 'CIVILIZATION', '{"myth":0.8}', 15, 0.5, '{"1":0.2}', 0);
SQL

ok=0
n=0
while [ "$n" -lt 20 ]; do
  code=$(curl -sS -o /tmp/worldos-e2e-advance.json -w '%{http_code}' \
    -H 'content-type: application/json' \
    -H "authorization: Bearer $token" \
    -d "{\"universe_id\":$uid,\"ticks\":1}" \
    "$base/api/worldos/simulation/advance")
  if [ "$code" = "200" ] && python3 -c 'import json; assert json.load(open("/tmp/worldos-e2e-advance.json"))["data"]["ok"] is True'; then
    ok=1
    break
  fi
  n=$((n + 1))
  sleep 2
done
if [ "$ok" != "1" ]; then
  cat /tmp/worldos-e2e-advance.json
  exit 1
fi

docker compose -f "$compose" exec -T postgres psql -U worldos -d worldos -tA -c \
  "SELECT traits::text || '|' || institutional_memory::text FROM actors a JOIN institutional_entities i ON i.universe_id = a.universe_id WHERE a.name = 'Ada' AND i.name = 'Harbor Guild' AND a.universe_id = ${uid}" \
  > /tmp/worldos-e2e-evolved.txt
python3 -c 'import json, pathlib; text=pathlib.Path("/tmp/worldos-e2e-evolved.txt").read_text().strip(); traits, memory = text.split("|", 1); body=json.loads(traits); assert abs(body["Dominance"]-0.2)>1e-6, body; assert abs(float(memory)-0.5)>1e-6, memory'
edges=$(docker compose -f "$compose" exec -T postgres psql -U worldos -d worldos -tA -c \
  "SELECT COUNT(*) FROM actor_relationships WHERE universe_id = ${uid}")
test "$(echo "$edges" | tr -d '[:space:]')" -ge 1
graph=$(docker compose -f "$compose" exec -T neo4j cypher-shell -u neo4j -p worldos_secret --format plain \
  "MATCH ()-[r:RELATES_TO]->() RETURN count(r) AS n;")
test "$(printf '%s\n' "$graph" | awk 'NF && $1 != "n" {print $1; exit}')" -ge 1

code=$(curl -sS -o /tmp/worldos-e2e-cascade.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -H "authorization: Bearer $token" \
  -d "{\"universe_id\":$uid,\"model\":\"degroot\",\"topic\":\"stance\"}" \
  "$base/api/v1/social/cascade")
test "$code" = "200"
curl -fsS "$base/api/v1/social/universes/$uid/opinions" -o /tmp/worldos-e2e-opinions.json
python3 -c 'import json; body=json.load(open("/tmp/worldos-e2e-opinions.json")); assert len(body["data"])>=2, body; assert "polarization" in body'
actor=$(docker compose -f "$compose" exec -T postgres psql -U worldos -d worldos -tA -c \
  "SELECT id FROM actors WHERE universe_id = ${uid} AND name = 'Ada' LIMIT 1" | tr -d '[:space:]')
code=$(curl -sS -o /tmp/worldos-e2e-post.json -w '%{http_code}' \
  -H 'content-type: application/json' \
  -H "authorization: Bearer $token" \
  -d "{\"universe_id\":$uid,\"actor_id\":${actor},\"topic\":\"stance\",\"brief\":\"harbor\"}" \
  "$base/api/v1/social/posts")
test "$code" = "202"
python3 -c 'import json; body=json.load(open("/tmp/worldos-e2e-post.json")); assert body["data"]["status"]=="queued"'
curl -fsS "$base/api/v1/social/universes/$uid/posts" -o /tmp/worldos-e2e-posts.json
python3 -c 'import json; rows=json.load(open("/tmp/worldos-e2e-posts.json"))["data"]; assert any(row.get("content")=="Harbor remembers." and row.get("status")=="written" for row in rows), rows'
if docker compose -f "$compose" config --services | grep -qx frontend; then
  curl -fsS "$base/ops/social" | grep -q 'Xã hội'
fi

export UID_="$uid"
python3 - <<'PY'
import json, os, urllib.request
uid = os.environ["UID_"]
body = json.dumps({"method": "history", "params": {"channel": f"universes:{uid}", "limit": 20}}).encode()
req = urllib.request.Request(
    "http://127.0.0.1:8000/api",
    data=body,
    headers={"Content-Type": "application/json", "X-API-Key": os.environ.get("CENTRIFUGO_API_KEY", "changeme_centrifugo_api")},
)
payload = json.load(urllib.request.urlopen(req, timeout=10))
pubs = payload.get("result", {}).get("publications", [])
assert any(item.get("data", {}).get("type") == "universe.pulsed" and item["data"].get("universe_id") == int(uid) for item in pubs), payload
assert any(item.get("data", {}).get("type") == "social.post_written" for item in pubs), payload
print("e2e smoke ok", uid)
PY
