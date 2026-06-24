use crate::error::{Result, ShowreelError};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    pub version: String,
    pub source_type: String,
    pub created_at: u64,
    pub metadata: HashMap<String, serde_json::Value>,
    pub tracks: Vec<Track>,
    pub events: Vec<TimelineEvent>,
    pub captions: Vec<Caption>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub track_type: TrackType,
    pub clips: Vec<Clip>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackType {
    Video,
    Audio,
    Caption,
    Effect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub source_ref: String,
    pub transform: Option<Transform>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub opacity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub id: String,
    pub timestamp_ms: u64,
    pub event_type: String,
    pub data: serde_json::Value,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Caption {
    pub id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub style: CaptionStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionStyle {
    pub font_family: String,
    pub font_size: u32,
    pub color: String,
    pub background: String,
    pub position: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: String,
    pub effect_type: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub params: HashMap<String, serde_json::Value>,
}

impl Default for Timeline {
    fn default() -> Self {
        Timeline {
            version: "1.0".to_string(),
            source_type: "unknown".to_string(),
            created_at: crate::utils::timestamp_ms(),
            metadata: HashMap::new(),
            tracks: vec![],
            events: vec![],
            captions: vec![],
            effects: vec![],
        }
    }
}

impl Timeline {
    pub fn load(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(ShowreelError::Io)?;
        let meta: serde_json::Value = serde_json::from_str(&content)
            .map_err(ShowreelError::Serialization)?;

        let manifest_name = meta["manifest"].as_str()
            .ok_or_else(|| ShowreelError::Processing("Invalid .sr file: missing manifest".to_string()))?;
        let manifest_path = path.parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join(manifest_name);

        let manifest_content = std::fs::read_to_string(&manifest_path)
            .map_err(ShowreelError::Io)?;
        let manifest: serde_json::Value = serde_json::from_str(&manifest_content)
            .map_err(ShowreelError::Serialization)?;

        let source_type = manifest["type"].as_str().unwrap_or("unknown").to_string();

        let mut timeline = Timeline {
            version: manifest["version"].as_str().unwrap_or("1.0").to_string(),
            source_type: source_type.clone(),
            created_at: manifest["created_at"].as_u64().unwrap_or(0),
            metadata: HashMap::new(),
            tracks: vec![],
            events: vec![],
            captions: vec![],
            effects: vec![],
        };

        // Convert manifest events to timeline events
        if let Some(events) = manifest["events"].as_array() {
            for (i, ev) in events.iter().enumerate() {
                timeline.events.push(TimelineEvent {
                    id: format!("ev_{}", i),
                    timestamp_ms: ev["timestamp"].as_u64().unwrap_or(0),
                    event_type: ev["type"].as_str().unwrap_or("unknown").to_string(),
                    data: ev.clone(),
                    tags: vec![],
                });
            }
        }

        // Convert frames to video track for browser captures
        if source_type == "browser" {
            if let Some(frames) = manifest["frames"].as_array() {
                let mut clips = vec![];
                for (i, frame) in frames.iter().enumerate() {
                    let ts = frame["timestamp"].as_u64().unwrap_or(0);
                    let next_ts = frames.get(i + 1)
                        .and_then(|f| f["timestamp"].as_u64())
                        .unwrap_or(ts + 1000);
                    clips.push(Clip {
                        id: format!("clip_{}", i),
                        start_ms: ts,
                        end_ms: next_ts,
                        source_ref: frame["file"].as_str().unwrap_or("").to_string(),
                        transform: None,
                    });
                }
                timeline.tracks.push(Track {
                    id: "video_1".to_string(),
                    name: "Screen Capture".to_string(),
                    track_type: TrackType::Video,
                    clips,
                });
            }
        }

        Ok(timeline)
    }

    pub fn save(&self, path: &PathBuf) -> Result<()> {
        let content = serde_json::to_string_pretty(self)
            .map_err(ShowreelError::Serialization)?;
        std::fs::write(path, content)
            .map_err(ShowreelError::Io)?;
        Ok(())
    }

    pub fn duration_ms(&self) -> u64 {
        let mut max = 0u64;
        for track in &self.tracks {
            for clip in &track.clips {
                if clip.end_ms > max {
                    max = clip.end_ms;
                }
            }
        }
        for ev in &self.events {
            if ev.timestamp_ms > max {
                max = ev.timestamp_ms;
            }
        }
        max
    }

    pub fn add_caption(&mut self, start_ms: u64, end_ms: u64, text: &str) {
        self.captions.push(Caption {
            id: format!("cap_{}", self.captions.len()),
            start_ms,
            end_ms,
            text: text.to_string(),
            style: CaptionStyle {
                font_family: "Inter".to_string(),
                font_size: 24,
                color: "#FFFFFF".to_string(),
                background: "rgba(0,0,0,0.7)".to_string(),
                position: "bottom_center".to_string(),
            },
        });
    }

    pub fn add_effect(&mut self, effect_type: &str, start_ms: u64, end_ms: u64, params: HashMap<String, serde_json::Value>) {
        self.effects.push(Effect {
            id: format!("fx_{}", self.effects.len()),
            effect_type: effect_type.to_string(),
            start_ms,
            end_ms,
            params,
        });
    }
}
