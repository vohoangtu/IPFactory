#!/bin/sh
# In các biến bắt buộc cho compose. Không ghi secret vào repo.
set -eu
rand() { openssl rand -hex 24; }
db=$(rand)
neo=$(openssl rand -hex 16)
app=$(openssl rand -base64 32 | tr -d '\n')
centrifugo=$(rand)
cat <<EOF
DB_PASSWORD=$db
POSTGRES_PASSWORD=$db
REDIS_PASSWORD=$(rand)
NEO4J_PASSWORD=$neo
NEO4J_AUTH=neo4j/$neo
CENTRIFUGO_API_KEY=$centrifugo
CENTRIFUGO_KEY=$centrifugo
CENTRIFUGO_SECRET=$(openssl rand -hex 32)
ORCHESTRATOR_APP_KEY=base64:$app
LOOM_SHARED_SECRET=$(rand)
WORLDOS_GRAPH_PASSWORD=$neo
REGISTRATION_ENABLED=true
EOF
