use laravel::prelude::*;

use crate::http::handlers;

/// Laravel gắn prefix `/api` cho file này.
/// Nginx chỉ đưa đúng các path này sang process Rust; phần còn lại ở PHP.
pub fn routes(route: &mut Router) {
    route.get("/worldos/universes", handlers::universes::index);
    route.get("/worldos/universes/{id}", handlers::universes::show);
    route.get("/worldos/worlds", handlers::worlds::index);
    route.post("/worldos/simulation/advance", handlers::advance::advance);
}
