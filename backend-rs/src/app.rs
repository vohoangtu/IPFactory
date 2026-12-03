use laravel::foundation::ApplicationBuilder;
use laravel::Application;

use crate::routes;

/// Ứng dụng API. Không đăng ký migration Laravel Rust và không đụng bảng
/// `migrations` của PHP. Xem `SCHEMA.md`.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).health("/up");
        })
        .with_schedule(|schedule, _| {
            schedule
                .call(|| async { crate::sim::pulse::scheduled_pulse().await })
                .name("worldos:pulse")
                .every_minute();
            schedule
                .call(|| async { let _ = crate::sim::evolve::drain_graph_outbox().await; })
                .name("worldos:graph")
                .every_minute();
            schedule
                .call(|| async { let _ = crate::sim::social::dispatch_social_posts().await; })
                .name("worldos:social-posts")
                .every_minute();
            schedule
                .call(|| async { let _ = crate::sim::life::dispatch().await; })
                .name("worldos:life-events")
                .every_minute();
        })
}

pub fn create() -> Application {
    configure().create()
}
