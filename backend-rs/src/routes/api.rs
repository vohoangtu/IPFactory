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
}
