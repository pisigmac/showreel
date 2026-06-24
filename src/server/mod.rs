pub mod routes;
pub mod assets;
pub mod auth;
pub mod captions;
pub mod frames;
pub mod audio_api;
pub mod workspaces;

use crate::config::Config;
use crate::error::Result;
use crate::db;
use axum::{Router, routing::{get, post}};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use crate::ratelimit::{create_strict_rate_limit, create_generous_rate_limit};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::info;

pub async fn start(port: u16, config: &Config) -> Result<()> {
    let (progress_tx, _) = broadcast::channel::<String>(100);

    // Initialize database if configured
    let db = db::init_db(config).await.ok().flatten();

    let state = Arc::new(routes::AppState {
        config: config.clone(),
        progress_tx,
        db,
    });

    let app = Router::new()
        // Health
        .route("/api/v1/health", get(routes::health))

        // Captures
        .route("/api/v1/captures", get(routes::list_captures))
        .route("/api/v1/captures/:id", get(routes::get_capture))
        .route("/api/v1/captures/:id/timeline", get(routes::get_timeline))
        .route("/api/v1/captures/:id/process", post(routes::process_capture))
            .layer(create_strict_rate_limit())
        .route("/api/v1/captures/:id/export", post(routes::export_capture))
            .layer(create_strict_rate_limit())

        // Frames (browser preview)
        .route("/api/v1/captures/:id/frames", get(frames::list_frames))
        .route("/api/v1/captures/:id/frames/:frame_name", get(frames::serve_frame))

        // Captions
        .route("/api/v1/captures/:id/captions/style", post(captions::update_caption_style))
        .route("/api/v1/captures/:id/captions/:caption_id", post(captions::edit_caption))
        .route("/api/v1/caption-styles", get(captions::get_caption_styles))

        // Export progress
        .route("/api/v1/export/progress", get(routes::export_progress))
        .route("/api/v1/export/:id/status", get(routes::export_status))

        // Auth
        .route("/api/v1/auth/google", get(auth::google_login))
        .route("/api/v1/auth/callback", get(auth::google_callback))
        .route("/api/v1/auth/me", get(auth::auth_me))

        // Audio Capture
        .route("/api/v1/audio/devices", get(audio_api::list_audio_devices_api))
        .route("/api/v1/audio/capture", post(audio_api::start_audio_capture))
        .route("/api/v1/audio/capture/:id/stop", post(audio_api::stop_audio_capture))
        .route("/api/v1/audio/capture/:id/status", get(audio_api::get_audio_status))

        // Workspaces
        .route("/api/v1/workspaces", get(workspaces::list_workspaces).post(workspaces::create_workspace))
        .route("/api/v1/workspaces/:id", get(workspaces::get_workspace))
        .route("/api/v1/workspaces/:id/members", get(workspaces::list_workspace_members))
        .route("/api/v1/workspaces/:id/captures", get(workspaces::list_workspace_captures).post(workspaces::share_capture))
        .route("/api/v1/workspaces/:id/libraries", get(workspaces::list_workspace_libraries).post(workspaces::create_library))

        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .layer(create_generous_rate_limit())
        .with_state(state.clone())
        .fallback(assets::static_handler);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!("Dashboard server listening on http://{}", addr);
    println!("Open http://{} in your browser", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| crate::error::ShowreelError::Unknown(e.to_string()))?;

    axum::serve(listener, app)
        .await
        .map_err(|e| crate::error::ShowreelError::Unknown(e.to_string()))?;

    Ok(())
}
