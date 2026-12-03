use laravel::prelude::*;

use crate::http::handlers;

/// Laravel gắn prefix `/api` cho file này.
/// Nginx chỉ đưa đúng các path này sang process Rust; phần còn lại ở PHP.
pub fn routes(route: &mut Router) {
    route.post("/auth/login", handlers::auth::login);
    route.post("/auth/register", handlers::auth::register);
    route.post("/auth/logout", handlers::auth::logout);
    route.get("/auth/me", handlers::auth::me);
    route.get("/worldos/universes", handlers::universes::index);
    route.post("/worldos/universes", handlers::universes::store);
    route.get("/worldos/universes/{id}", handlers::universes::show);
    route.delete("/worldos/universes/{id}", handlers::universes::destroy);
    route.post("/worldos/universes/{id}/toggle-status", handlers::universes::toggle);
    route.get("/worldos/universes/{id}/snapshots", handlers::universes::snapshots);
    route.get("/worldos/universes/{id}/metrics", handlers::universes::metrics);
    route.get("/worldos/universes/{id}/actors", handlers::universes::actors);
    route.get("/worldos/universes/{id}/chronicles", handlers::universes::chronicles);
    route.get("/worldos/chronicles/{id}", handlers::chronicles::show);
    route.get("/worldos/worlds", handlers::worlds::index);
    route.post("/worldos/simulation/advance", handlers::advance::advance);
    route.post("/worldos/centrifugo/subscribe", handlers::centrifugo::subscribe);
    route.get("/ai-settings", handlers::intelligence::settings);
    route.get("/ai-settings/drivers", handlers::intelligence::drivers);
    route.get("/ai-settings/loom-agents", handlers::intelligence::loom_agents);
    route.post("/ai-settings/update", handlers::intelligence::update_setting);
    route.get("/ai-key-pool", handlers::intelligence::keys);
    route.post("/ai-key-pool", handlers::intelligence::store_key);
    route.get("/ai-key-pool/{id}", handlers::intelligence::show_key);
    route.put("/ai-key-pool/{id}", handlers::intelligence::update_key);
    route.patch("/ai-key-pool/{id}", handlers::intelligence::update_key);
    route.delete("/ai-key-pool/{id}", handlers::intelligence::destroy_key);
    route.get("/ai-provider-models", handlers::intelligence::models);
    route.post("/ai-provider-models", handlers::intelligence::store_model);
    route.get("/ai-provider-models/export", handlers::intelligence::export_models);
    route.post("/ai-provider-models/import", handlers::intelligence::import_models);
    route.get("/ai-provider-models/{id}", handlers::intelligence::show_model);
    route.put("/ai-provider-models/{id}", handlers::intelligence::update_model);
    route.delete("/ai-provider-models/{id}", handlers::intelligence::destroy_model);
    route.get("/ai-logs", handlers::intelligence::logs);
    route.get("/ai-logs/stats", handlers::intelligence::stats);
    route.delete("/ai-logs/clear", handlers::intelligence::clear_logs);
    route.get("/ai-logs/{id}", handlers::intelligence::show_log);
}
