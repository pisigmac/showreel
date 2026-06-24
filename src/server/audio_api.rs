use axum::{Json, extract::{Path, State}, http::StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::{info, error};
use crate::server::routes::AppState;
use crate::audio::{AudioCapture, AudioConfig};
use std::path::PathBuf;

#[derive(serde::Deserialize)]
pub struct StartAudioCaptureRequest {
    pub duration_secs: Option<u64>,
    pub sample_rate: Option<u32>,
}

#[derive(serde::Serialize)]
pub struct AudioCaptureResponse {
    pub capture_id: String,
    pub status: String,
    pub duration_secs: u64,
    pub sample_rate: u32,
}

pub async fn start_audio_capture(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StartAudioCaptureRequest>,
) -> Result<Json<AudioCaptureResponse>, StatusCode> {
    let duration = req.duration_secs.unwrap_or(60);
    let sample_rate = req.sample_rate.unwrap_or(44100);

    let capture_id = format!("audio_{}", crate::utils::timestamp_ms());
    let audio_path = crate::utils::default_data_dir()
        .join("captures")
        .join(format!("{}.wav", capture_id));

    let config = AudioConfig {
        sample_rate,
        channels: 2,
        duration_secs: duration,
    };

    let capture = AudioCapture::new(config);

    match capture.start() {
        Ok(_stream) => {
            info!("Audio capture started: {} ({}s @ {}Hz)", capture_id, duration, sample_rate);

            // Store capture info in a temporary file for status tracking
            let status = json!({
                "capture_id": capture_id,
                "status": "recording",
                "duration_secs": duration,
                "sample_rate": sample_rate,
                "started_at": crate::utils::timestamp_ms(),
                "path": audio_path.display().to_string(),
            });

            let status_path = audio_path.with_extension("json");
            let _ = std::fs::write(&status_path, serde_json::to_string(&status).unwrap_or_default());

            Ok(Json(AudioCaptureResponse {
                capture_id: capture_id.clone(),
                status: "recording".to_string(),
                duration_secs: duration,
                sample_rate,
            }))
        }
        Err(e) => {
            error!("Failed to start audio capture: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn stop_audio_capture(
    Path(capture_id): Path<String>,
    State(_state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let audio_path = crate::utils::default_data_dir()
        .join("captures")
        .join(format!("{}.wav", capture_id));

    let status_path = audio_path.with_extension("json");

    if !status_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // In a real implementation, we'd need to store the AudioCapture instance somewhere
    // For now, we mark it as stopped and the client polls for the file
    let status = json!({
        "capture_id": capture_id,
        "status": "stopped",
        "path": audio_path.display().to_string(),
        "stopped_at": crate::utils::timestamp_ms(),
    });

    let _ = std::fs::write(&status_path, serde_json::to_string(&status).unwrap_or_default());

    Ok(Json(json!({
        "success": true,
        "capture_id": capture_id,
        "status": "stopped",
        "path": audio_path.display().to_string(),
    })))
}

pub async fn get_audio_status(
    Path(capture_id): Path<String>,
    State(_state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let status_path = crate::utils::default_data_dir()
        .join("captures")
        .join(format!("{}.json", capture_id));

    if !status_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let content = std::fs::read_to_string(&status_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let status: Value = serde_json::from_str(&content)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(status))
}

pub async fn list_audio_devices_api() -> Result<Json<Value>, StatusCode> {
    match crate::audio::list_audio_devices() {
        Ok(devices) => Ok(Json(json!({ "devices": devices }))),
        Err(e) => {
            error!("Failed to list audio devices: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
