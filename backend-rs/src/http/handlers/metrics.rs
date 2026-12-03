//! Văn bản Prometheus. Không kéo crate exporter.

use laravel::axum::http::header;
use laravel::prelude::*;

pub async fn show() -> Response {
    let otel = if std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok().is_some_and(|value| !value.is_empty()) {
        1
    } else {
        0
    };
    let body = format!(
        "# HELP worldos_up Orchestrator process is serving.\n\
         # TYPE worldos_up gauge\n\
         worldos_up 1\n\
         # HELP worldos_otel_configured 1 when OTEL_EXPORTER_OTLP_ENDPOINT is set.\n\
         # TYPE worldos_otel_configured gauge\n\
         worldos_otel_configured {otel}\n"
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        body,
    )
        .into_response()
}
