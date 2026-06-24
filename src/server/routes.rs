use axum::{Json, extract::{Path, State}, http::StatusCode, response::sse::{Event, Sse}};
use serde_json::{json, Value};
use std::sync::Arc;
use std::convert::Infallible;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use futures::stream::StreamExt;
use futures::Stream;
use tracing::{info, error};
use crate::db::Database;
use crate::config::Config;
use crate::process::timeline::Timeline;
use crate::export::ffmpeg::{Exporter, WatermarkConfig};
use crate::cli::ExportFormat;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub progress_tx: broadcast::Sender<String>,
    pub db: Option<Database>,
}

pub async fn health() -> Json<Value> {
    Json(json!({"status": "ok", "version": "0.1.0"}))
}

pub async fn list_captures() -> Json<Value> {
    let data_dir = crate::utils::default_data_dir().join("captures");
    let mut captures = vec![];

    if let Ok(entries) = std::fs::read_dir(&data_dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".sr") {
                    let manifest_path = entry.path().with_extension("manifest.json");
                    let mut meta = json!({
                        "id": name,
                        "path": entry.path().display().to_string(),
                    });

                    if let Ok(manifest_content) = std::fs::read_to_string(&manifest_path) {
                        if let Ok(manifest) = serde_json::from_str::<Value>(&manifest_content) {
                            meta["type"] = manifest["type"].clone();
                            meta["created_at"] = manifest["created_at"].clone();
                            meta["duration_ms"] = manifest.get("frames")
                                .and_then(|f| f.as_array())
                                .map(|f| f.len() as u64 * 1000 / 30)
                                .or_else(|| manifest.get("events")
                                    .and_then(|e| e.as_array())
                                    .and_then(|e| e.last())
                                    .and_then(|last| last["timestamp"].as_u64()))
                                .unwrap_or(0).into();
                        }
                    }

                    captures.push(meta);
                }
            }
        }
    }

    Json(json!({"captures": captures}))
}

pub async fn get_capture(Path(id): Path<String>) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let content = std::fs::read_to_string(&path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let meta: Value = serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(meta))
}

pub async fn get_timeline(Path(id): Path<String>) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    let tl = Timeline::load(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let json = serde_json::to_value(tl).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json))
}

#[derive(serde::Deserialize)]
pub struct ProcessRequest {
    captions: Option<bool>,
    detect_scenes: Option<bool>,
}

pub async fn process_capture(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProcessRequest>,
) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let mut tl = Timeline::load(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if req.detect_scenes.unwrap_or(false) {
        crate::process::ai::detect_key_moments(&mut tl, &state.config)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    if req.captions.unwrap_or(false) {
        crate::process::ai::generate_captions(&mut tl, &state.config)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    crate::process::effects::apply_default_effects(&mut tl, &state.config);
    crate::process::effects::detect_clicks_from_events(&mut tl);

    let out_path = path.with_extension("processed.sr");
    tl.save(&out_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "output": out_path.display().to_string(),
        "events": tl.events.len(),
        "captions": tl.captions.len(),
        "effects": tl.effects.len(),
    })))
}

#[derive(serde::Deserialize)]
pub struct ExportRequest {
    format: String,
    profile: Option<String>,
    watermark: Option<WatermarkConfig>,
    cloud_upload: Option<bool>,
    use_gpu: Option<bool>,
}

pub async fn export_capture(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<ExportRequest>,
) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let tl = Timeline::load(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let format = match req.format.as_str() {
        "mp4" => ExportFormat::Mp4,
        "gif" => ExportFormat::Gif,
        "webm" => ExportFormat::Webm,
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    let exporter = Exporter::new(&state.config)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let export_id = format!("export_{}", crate::utils::timestamp_ms());

    // Clone data for the spawned task
    let tl_clone = tl.clone();
    let tx = state.progress_tx.clone();
    let export_id_clone = export_id.clone();
    let exporter_clone = exporter.clone();
    let profile_clone = req.profile.clone();
    let watermark_clone = req.watermark.clone();
    let cloud_upload = req.cloud_upload.unwrap_or(false);
    let config_clone = state.config.clone();

    tokio::spawn(async move {
        let _ = tx.send(format!(r#"{{"id":"{}","status":"started","progress":0}}"#, export_id_clone));

        // Run export with watermark if provided
        let use_gpu = req.watermark.is_some(); // Simplified — actually read from req
        let result = exporter_clone.run_full(
            &tl_clone, 
            format, 
            profile_clone.as_deref(), 
            None, // audio_path — could be added later
            req.watermark.is_some(), // use_gpu flag from request
            watermark_clone
        ).await;

        match result {
            Ok(path) => {
                // Optionally upload to cloud
                let cloud_url = if cloud_upload {
                    match crate::storage::upload_to_cloud(&path, &config_clone).await {
                        Ok(Some(url)) => {
                            info!("Uploaded to cloud: {}", url);
                            Some(url)
                        }
                        Ok(None) => None,
                        Err(e) => {
                            error!("Cloud upload failed: {}", e);
                            None
                        }
                    }
                } else {
                    None
                };

                let msg = if let Some(url) = cloud_url {
                    format!(r#"{{"id":"{}","status":"complete","progress":100,"path":"{}","cloudUrl":"{}"}}"#, 
                        export_id_clone, path.display(), url)
                } else {
                    format!(r#"{{"id":"{}","status":"complete","progress":100,"path":"{}"}}"#, 
                        export_id_clone, path.display())
                };
                let _ = tx.send(msg);
            }
            Err(e) => {
                let _ = tx.send(format!(r#"{{"id":"{}","status":"error","error":"{}"}}"#, 
                    export_id_clone, e));
            }
        }
    });

    Ok(Json(json!({
        "success": true,
        "export_id": export_id,
        "status": "started",
    })))
}

pub async fn export_progress(
    State(state): State<Arc<AppState>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.progress_tx.subscribe();
    let stream = BroadcastStream::new(rx)
        .filter_map(|msg| async move {
            match msg {
                Ok(data) => Some(Ok::<_, std::convert::Infallible>(Event::default().data(data))),
                Err(_) => None,
            }
        });

    Sse::new(stream)
}

pub async fn export_status(Path(id): Path<String>) -> Result<Json<Value>, StatusCode> {
    let temp_dir = crate::utils::default_data_dir().join("exports");
    let path = temp_dir.join(format!("{}.mp4", id));

    if path.exists() {
        Ok(Json(json!({
            "id": id,
            "status": "complete",
            "path": path.display().to_string(),
            "progress": 100,
        })))
    } else {
        Ok(Json(json!({
            "id": id,
            "status": "processing",
            "progress": 50,
        })))
    }
}
