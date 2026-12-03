//! Bảng phân loại route. Test quét `api.rs` và bắt route mới chưa được xếp loại.

pub enum Access {
    Public,
    Token,
    Admin,
}

pub fn classify(method: &str, path: &str) -> Option<Access> {
    let key = format!("{method} {path}");
    if PUBLIC.iter().any(|item| *item == key) {
        return Some(Access::Public);
    }
    if ADMIN.iter().any(|item| *item == key) {
        return Some(Access::Admin);
    }
    if TOKEN.iter().any(|item| *item == key) {
        return Some(Access::Token);
    }
    None
}

const PUBLIC: &[&str] = &[
    "POST /auth/login",
    "POST /auth/register",
    "POST /narrative-loom/webhook",
    "POST /worldos/narrative-loom/webhook",
    "POST /worldos/centrifugo/subscribe",
    "GET /ai-settings/drivers",
    "GET /worldos/service-status",
    "GET /loom-status",
    "GET /metrics",
];

const ADMIN: &[&str] = &[
    "GET /ai-settings",
    "POST /ai-settings/update",
    "GET /ai-settings/loom-agents",
    "POST /ai-settings/import",
    "POST /ai-settings/import-loom-agents",
    "POST /ai-settings/sync",
    "GET /ai-key-pool",
    "POST /ai-key-pool",
    "GET /ai-key-pool/{id}",
    "PUT /ai-key-pool/{id}",
    "PATCH /ai-key-pool/{id}",
    "DELETE /ai-key-pool/{id}",
    "POST /ai-provider-models",
    "POST /ai-provider-models/import",
    "GET /ai-provider-models/export",
    "PUT /ai-provider-models/{id}",
    "DELETE /ai-provider-models/{id}",
    "DELETE /ai-logs/clear",
    "GET /apex/settings",
    "POST /apex/settings/update",
    "POST /apex/settings/reset",
];

const TOKEN: &[&str] = &[
    "POST /auth/logout",
    "GET /auth/me",
    "GET /worldos/universes",
    "POST /worldos/universes",
    "GET /worldos/universes/{id}",
    "DELETE /worldos/universes/{id}",
    "POST /worldos/universes/{id}/toggle-status",
    "GET /worldos/universes/{id}/snapshots",
    "GET /worldos/universes/{id}/metrics",
    "GET /worldos/universes/{id}/actors",
    "GET /worldos/universes/{id}/chronicles",
    "GET /worldos/chronicles/{id}",
    "GET /worldos/worlds",
    "POST /worldos/simulation/advance",
    "POST /worldos/centrifugo/token",
    "POST /ai-settings/diagnostics",
    "POST /ai/chat",
    "POST /ai/archetype",
    "GET /ai-settings/loom-key",
    "POST /ai-settings/loom-key",
    "GET /loom-tasks/{task_id}/status",
    "GET /loom/v1/narrative/chronicles",
    "GET /loom/v1/narrative/characters/{id}",
    "GET /loom/v1/narrative/state-snapshot/{id}",
    "GET /universes/{id}/omen-context",
    "GET /loom/{*path}",
    "POST /loom/{*path}",
    "GET /worldos/universes/{id}/achievements",
    "POST /worldos/universes/{id}/achievements/{achievement}/claim",
    "POST /worldos/universes/{id}/achievements/evaluate",
    "GET /worldos/universes/{id}/progression",
    "GET /worldos/universes/{id}/forks",
    "POST /worldos/universes/{id}/fork",
    "GET /worldos/universes/{id}/forks/compare",
    "GET /worldos/observatory/universes/{id}/feed",
    "GET /worldos/observatory/universes/{id}/civilization",
    "GET /worldos/observatory/universes/{id}/world",
    "GET /worldos/observatory/actors/{id}/psyche",
    "GET /worldos/universes/{id}/reality-state",
    "GET /worldos/universes/{id}/causal-links",
    "GET /worldos/universes/{id}/supreme-entities",
    "POST /worldos/universes/{id}/generate-chronicle",
    "POST /worldos/actors/{id}/mind-meld",
    "GET /apex/wavefunction/{id}",
    "GET /apex/informational-mass/{id}",
    "GET /apex/v10/universes/{id}/topology",
    "GET /apex/v10/universes/{id}/consciousness",
    "GET /apex/v10/universes/{id}/ascension-filters",
    "GET /apex/v10/universes/{id}/delta",
    "GET /apex/multiverse/bloom",
    "GET /apex/multiverse/resonance",
    "GET /apex/universes/{id}/genome-comparison",
    "GET /worldos/actors/{id}",
    "GET /worldos/actors/{id}/events",
    "GET /worldos/actors/{id}/decisions",
    "GET /wiki/axioms",
    "GET /wiki/{universe_id}/search",
    "GET /wiki/{universe_id}/actor/{actor_id}",
    "GET /wiki/{universe_id}/axiom/{id}",
    "GET /wiki/resolve-identity/{actor_id}",
    "GET /ai-provider-models",
    "GET /ai-provider-models/{id}",
    "GET /ai-logs",
    "GET /ai-logs/stats",
    "GET /ai-logs/{id}",
    "POST /v1/social/cascade",
    "GET /v1/social/universes/{id}/opinions",
    "GET /v1/social/universes/{id}/samples",
    "GET /v1/social/universes/{id}/posts",
    "POST /v1/social/posts",
];

pub fn declared_routes() -> Vec<(String, String)> {
    let mut routes = Vec::new();
    for line in include_str!("api.rs").lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("route.") else { continue };
        let Some(method) = rest.split('(').next() else { continue };
        let Some(path) = rest.split('"').nth(1) else { continue };
        routes.push((method.to_ascii_uppercase(), path.to_string()));
    }
    routes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_non_public_route_requires_a_token_or_admin() {
        let routes = declared_routes();
        assert!(routes.len() > 40, "không đọc được bảng route");
        for (method, path) in routes {
            let access = classify(&method, &path);
            assert!(access.is_some(), "route chưa phân loại: {method} {path}");
            if PUBLIC.iter().any(|item| *item == format!("{method} {path}")) {
                continue;
            }
            assert!(matches!(access, Some(Access::Token | Access::Admin)));
        }
    }
}
