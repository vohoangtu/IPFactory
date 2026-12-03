## Why

3 critical integration gaps: removed-sidecar task executor is completely stubbed (returns 200 but does nothing), Centrifugo channel authorization is bypassed (any user subscribes to any channel), and Kafka event streaming is disabled by default despite infrastructure being ready. These need fixing before any production validation.

## What Changes

- **removed-sidecar**: Implement `run_swarm_simulation_task()` with actual swarm logic — agent generation, trait assignment, interaction loop, result persistence
- **Centrifugo**: Implement channel-level authorization checking universe ownership/access before allowing subscription
- **Kafka**: Enable event streaming by default in Docker, ensure producer publishes after each tick, verify consumer CLI commands work

## Capabilities

### New Capabilities
- `channel-authorization`: Centrifugo channel authorization verifying user access to universe-specific channels
- `removed-sidecar-executor`: removed-sidecar swarm task executor with agent generation and interaction loop

### Modified Capabilities
- `realtime-broadcast`: Adding channel authorization to existing Centrifugo broadcasting

## Impact

- `sim/removed-sidecar/app/api/swarm_routes.py` — implement task executor
- `sim/removed-sidecar/app/services/` — new swarm simulation service
- `backend/app/Broadcasting/CentrifugoBroadcaster.php` — channel auth logic
- `backend/config/worldos_simulation.php` — Kafka enabled by default
- `deployment/docker-compose.prod.yml` — Kafka env vars
