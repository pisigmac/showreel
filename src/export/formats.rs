use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatSpec {
    pub extension: String,
    pub mime_type: String,
    pub video_codec: String,
    pub audio_codec: Option<String>,
    pub max_resolution: (u32, u32),
    pub max_fps: u32,
}

pub fn mp4_spec() -> FormatSpec {
    FormatSpec {
        extension: "mp4".to_string(),
        mime_type: "video/mp4".to_string(),
        video_codec: "h264".to_string(),
        audio_codec: Some("aac".to_string()),
        max_resolution: (3840, 2160),
        max_fps: 60,
    }
}

pub fn gif_spec() -> FormatSpec {
    FormatSpec {
        extension: "gif".to_string(),
        mime_type: "image/gif".to_string(),
        video_codec: "gif".to_string(),
        audio_codec: None,
        max_resolution: (1920, 1080),
        max_fps: 30,
    }
}

pub fn webm_spec() -> FormatSpec {
    FormatSpec {
        extension: "webm".to_string(),
        mime_type: "video/webm".to_string(),
        video_codec: "vp9".to_string(),
        audio_codec: Some("opus".to_string()),
        max_resolution: (3840, 2160),
        max_fps: 60,
    }
}
