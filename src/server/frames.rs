use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse};
use std::sync::Arc;
use std::path::PathBuf;
use crate::server::routes::AppState;
use tokio::fs;

pub async fn serve_frame(
    Path((capture_id, frame_name)): Path<(String, String)>,
    State(_state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, StatusCode> {
    let capture_path = crate::utils::default_data_dir()
        .join("captures")
        .join(&capture_id)
        .with_extension("manifest.json");

    if !capture_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Read manifest to find frame directory
    let manifest_content = fs::read_to_string(&capture_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let manifest: serde_json::Value = serde_json::from_str(&manifest_content)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Frame is in same directory as manifest
    let frame_path = capture_path.parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join(&frame_name);

    if !frame_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let bytes = fs::read(&frame_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let content_type = if frame_name.ends_with(".png") {
        "image/png"
    } else if frame_name.ends_with(".jpg") || frame_name.ends_with(".jpeg") {
        "image/jpeg"
    } else {
        "application/octet-stream"
    };

    Ok((
        [(axum::http::header::CONTENT_TYPE, content_type)],
        bytes,
    ))
}

pub async fn list_frames(
    Path(capture_id): Path<String>,
    State(_state): State<Arc<AppState>>,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    let capture_path = crate::utils::default_data_dir()
        .join("captures")
        .join(&capture_id)
        .with_extension("manifest.json");

    if !capture_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let manifest_content = fs::read_to_string(&capture_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let manifest: serde_json::Value = serde_json::from_str(&manifest_content)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let frames = manifest.get("frames")
        .and_then(|f| f.as_array())
        .map(|arr| {
            arr.iter().map(|f| {
                serde_json::json!({
                    "timestamp": f.get("timestamp").cloned(),
                    "file": f.get("file").and_then(|v| v.as_str()),
                    "url": format!("/api/v1/captures/{}/frames/{}", 
                        capture_id, 
                        f.get("file").and_then(|v| v.as_str()).unwrap_or("")),
                    "width": f.get("width").and_then(|v| v.as_u64()),
                    "height": f.get("height").and_then(|v| v.as_u64()),
                })
            }).collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Ok(axum::Json(serde_json::json!({ "frames": frames })))
}
