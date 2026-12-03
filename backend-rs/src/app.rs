use laravel::foundation::ApplicationBuilder;
use laravel::Application;

use crate::routes;

/// Ứng dụng API. Không đăng ký migration Laravel Rust và không đụng bảng
/// `migrations` của PHP. Xem `SCHEMA.md`.
pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.api(routes::api::routes).health("/up");
    })
}

pub fn create() -> Application {
    configure().create()
}
