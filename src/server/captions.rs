use axum::{Json, extract::{Path, State}, http::StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;
use crate::server::routes::AppState;
use crate::process::timeline::{Timeline, CaptionStyle};

#[derive(serde::Deserialize, serde::Serialize)]
pub struct CaptionStyleUpdate {
    pub font_family: Option<String>,
    pub font_size: Option<u32>,
    pub color: Option<String>,
    pub background: Option<String>,
    pub position: Option<String>,
}

pub async fn update_caption_style(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(update): Json<CaptionStyleUpdate>,
) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let mut tl = Timeline::load(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Apply style updates to all captions
    for caption in &mut tl.captions {
        if let Some(ref font) = update.font_family {
            caption.style.font_family = font.clone();
        }
        if let Some(size) = update.font_size {
            caption.style.font_size = size;
        }
        if let Some(ref color) = update.color {
            caption.style.color = color.clone();
        }
        if let Some(ref bg) = update.background {
            caption.style.background = bg.clone();
        }
        if let Some(ref pos) = update.position {
            caption.style.position = pos.clone();
        }
    }

    // Save updated timeline
    let out_path = path.with_extension("styled.sr");
    tl.save(&out_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({
        "success": true,
        "captions_updated": tl.captions.len(),
        "output": out_path.display().to_string(),
        "style": {
            "font_family": update.font_family,
            "font_size": update.font_size,
            "color": update.color,
            "background": update.background,
            "position": update.position,
        }
    })))
}

#[derive(serde::Deserialize)]
pub struct CaptionEdit {
    pub id: String,
    pub text: Option<String>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
}

pub async fn edit_caption(
    Path(id): Path<String>,
    State(_state): State<Arc<AppState>>,
    Json(edit): Json<CaptionEdit>,
) -> Result<Json<Value>, StatusCode> {
    let path = crate::utils::default_data_dir().join("captures").join(&id);
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let mut tl = Timeline::load(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut found = false;
    for caption in &mut tl.captions {
        if caption.id == edit.id {
            if let Some(ref text) = edit.text {
                caption.text = text.clone();
            }
            if let Some(start) = edit.start_ms {
                caption.start_ms = start;
            }
            if let Some(end) = edit.end_ms {
                caption.end_ms = end;
            }
            found = true;
            break;
        }
    }

    if !found {
        return Err(StatusCode::NOT_FOUND);
    }

    tl.save(&path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({"success": true, "caption_id": edit.id})))
}

pub async fn get_caption_styles() -> Json<Value> {
    Json(json!({
        "presets": [
            {
                "name": "Default",
                "font_family": "Inter",
                "font_size": 24,
                "color": "#FFFFFF",
                "background": "rgba(0,0,0,0.7)",
                "position": "bottom_center"
            },
            {
                "name": "YouTube",
                "font_family": "Roboto",
                "font_size": 28,
                "color": "#FFFFFF",
                "background": "rgba(0,0,0,0.85)",
                "position": "bottom_center"
            },
            {
                "name": "TikTok",
                "font_family": "Inter",
                "font_size": 32,
                "color": "#FFFFFF",
                "background": "rgba(0,0,0,0.6)",
                "position": "bottom_center"
            },
            {
                "name": "Minimal",
                "font_family": "Inter",
                "font_size": 20,
                "color": "#F5F5F5",
                "background": "transparent",
                "position": "bottom_center"
            },
            {
                "name": "High Contrast",
                "font_family": "Inter",
                "font_size": 26,
                "color": "#FFFFFF",
                "background": "rgba(0,0,0,0.95)",
                "position": "bottom_center"
            }
        ],
        "positions": [
            "top_left", "top_center", "top_right",
            "bottom_left", "bottom_center", "bottom_right",
            "center"
        ]
    }))
}
