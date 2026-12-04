use laravel::foundation::ApplicationBuilder;
use laravel::Application;

use crate::routes;

/// Ứng dụng API. Không gọi `laravel::db::migrations!` (0.2 khai báo ở mức module)
/// và không đụng bảng `migrations`. Xem `SCHEMA.md`.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Nginx là proxy duy nhất. Mặc định tin các mạng Docker/private.
            let raw = std::env::var("TRUSTED_PROXIES")
                .unwrap_or_else(|_| "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16".into());
            let proxies: Vec<String> = raw
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect();
            if let Err(error) = middleware.try_trust_proxies(proxies) {
                tracing::warn!("trusted proxies ignored: {error}");
            }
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
