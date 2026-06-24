use metrics::{describe_counter, describe_gauge, describe_histogram};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use std::net::SocketAddr;
use tracing::info;
use crate::error::Result;

pub fn init_metrics(port: u16) -> Result<PrometheusHandle> {
    let builder = PrometheusBuilder::new();
    let recorder = builder.build_recorder();
    let handle = recorder.handle();

    metrics::set_global_recorder(recorder)
        .map_err(|e| crate::error::ShowreelError::Unknown(format!("Metrics init failed: {}", e)))?;

    // Describe metrics
    describe_counter!(
        "showreel_captures_total",
        "Total number of captures performed"
    );
    describe_counter!(
        "showreel_exports_total",
        "Total number of exports performed"
    );
    describe_counter!(
        "showreel_api_requests_total",
        "Total number of API requests"
    );
    describe_gauge!(
        "showreel_active_captures",
        "Number of currently active captures"
    );
    describe_gauge!(
        "showreel_dashboard_users",
        "Number of active dashboard users"
    );
    describe_histogram!(
        "showreel_export_duration_seconds",
        "Export operation duration in seconds"
    );
    describe_histogram!(
        "showreel_capture_duration_seconds",
        "Capture operation duration in seconds"
    );
    describe_histogram!(
        "showreel_api_request_duration_seconds",
        "API request duration in seconds"
    );
    describe_histogram!(
        "showreel_frame_render_duration_ms",
        "Frame rendering duration in milliseconds"
    );

    info!("Prometheus metrics initialized on port {}", port);

    // Start HTTP listener for metrics scraping
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let handle_clone = handle.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let app = axum::Router::new()
                .route("/metrics", axum::routing::get(move || async move {
                    let body = handle_clone.render();
                    axum::response::Response::builder()
                        .header("Content-Type", "text/plain; charset=utf-8")
                        .body(axum::body::Body::from(body))
                        .unwrap()
                }));

            let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
            info!("Metrics server listening on http://{}/metrics", addr);
            axum::serve(listener, app).await.unwrap();
        });
    });

    Ok(handle)
}

// Helper macros for recording metrics
#[macro_export]
macro_rules! record_capture {
    ($mode:expr) => {
        counter!("showreel_captures_total", "mode" => $mode).increment(1);
    };
}

#[macro_export]
macro_rules! record_export {
    ($format:expr, $profile:expr) => {
        counter!("showreel_exports_total", "format" => $format, "profile" => $profile).increment(1);
    };
}

#[macro_export]
macro_rules! record_api_request {
    ($method:expr, $path:expr, $status:expr) => {
        counter!("showreel_api_requests_total", "method" => $method, "path" => $path, "status" => $status).increment(1);
    };
}

#[macro_export]
macro_rules! time_export {
    ($block:expr) => {
        {
            let start = std::time::Instant::now();
            let result = $block;
            histogram!("showreel_export_duration_seconds").record(start.elapsed().as_secs_f64());
            result
        }
    };
}

#[macro_export]
macro_rules! time_capture {
    ($block:expr) => {
        {
            let start = std::time::Instant::now();
            let result = $block;
            histogram!("showreel_capture_duration_seconds").record(start.elapsed().as_secs_f64());
            result
        }
    };
}
