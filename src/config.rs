use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::Result;
use dirs::home_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub capture: CaptureConfig,
    pub export: ExportConfig,
    pub ai: AiConfig,
    pub server: ServerConfig,
    pub auth: AuthConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureConfig {
    pub browser: BrowserCaptureConfig,
    pub terminal: TerminalCaptureConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserCaptureConfig {
    pub headless: bool,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub fps: u32,
    pub chrome_path: Option<PathBuf>,
    pub user_data_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalCaptureConfig {
    pub shell: String,
    pub rows: u16,
    pub cols: u16,
    pub scrollback: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportConfig {
    pub ffmpeg_path: Option<PathBuf>,
    pub temp_dir: Option<PathBuf>,
    pub default_profile: String,
    pub profiles: Vec<ExportProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProfile {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub max_duration_secs: Option<u32>,
    pub format: String,
    pub crf: Option<u32>,
    pub pixel_format: Option<String>,
    pub extra_args: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub enabled: bool,
    pub provider: String,
    pub api_key: Option<String>,
    pub api_endpoint: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub bind_host: String,
    pub static_dir: Option<PathBuf>,
    pub api_prefix: String,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub enabled: bool,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub jwt_secret: Option<String>,
    pub redirect_url: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            capture: CaptureConfig {
                browser: BrowserCaptureConfig {
                    headless: true,
                    viewport_width: 1920,
                    viewport_height: 1080,
                    fps: 30,
                    chrome_path: None,
                    user_data_dir: None,
                },
                terminal: TerminalCaptureConfig {
                    shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string()),
                    rows: 24,
                    cols: 80,
                    scrollback: 10000,
                },
            },
            export: ExportConfig {
                ffmpeg_path: None,
                temp_dir: None,
                default_profile: "fullhd".to_string(),
                profiles: vec![
                    ExportProfile {
                        name: "twitter".to_string(),
                        width: 1200,
                        height: 675,
                        fps: 30,
                        max_duration_secs: Some(140),
                        format: "mp4".to_string(),
                        crf: Some(23),
                        pixel_format: Some("yuv420p".to_string()),
                        extra_args: vec!["-movflags".to_string(), "+faststart".to_string()],
                    },
                    ExportProfile {
                        name: "github".to_string(),
                        width: 800,
                        height: 400,
                        fps: 10,
                        max_duration_secs: Some(30),
                        format: "gif".to_string(),
                        crf: None,
                        pixel_format: Some("rgb8".to_string()),
                        extra_args: vec![
                            "-vf".to_string(),
                            "split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse".to_string(),
                        ],
                    },
                    ExportProfile {
                        name: "producthunt".to_string(),
                        width: 1920,
                        height: 1080,
                        fps: 30,
                        max_duration_secs: Some(60),
                        format: "mp4".to_string(),
                        crf: Some(20),
                        pixel_format: Some("yuv420p".to_string()),
                        extra_args: vec![],
                    },
                    ExportProfile {
                        name: "fullhd".to_string(),
                        width: 1920,
                        height: 1080,
                        fps: 60,
                        max_duration_secs: None,
                        format: "mp4".to_string(),
                        crf: Some(18),
                        pixel_format: Some("yuv420p".to_string()),
                        extra_args: vec![],
                    },
                ],
            },
            ai: AiConfig {
                enabled: true,
                provider: "openai".to_string(),
                api_key: None,
                api_endpoint: Some("https://api.openai.com/v1/chat/completions".to_string()),
                model: "gpt-4o-mini".to_string(),
                max_tokens: 500,
                temperature: 0.3,
            },
            server: ServerConfig {
                bind_host: "127.0.0.1".to_string(),
                static_dir: None,
                api_prefix: "/api/v1".to_string(),
                cors_origins: vec!["http://localhost:5173".to_string(), "http://localhost:8080".to_string()],
            },
            auth: AuthConfig {
                enabled: false,
                google_client_id: None,
                google_client_secret: None,
                jwt_secret: None,
                redirect_url: Some("http://localhost:8080/auth/callback".to_string()),
            },
        }
    }
}

impl Config {
    pub fn load_or_default(path: Option<&PathBuf>) -> Result<Self> {
        let config_path = path.cloned().unwrap_or_else(|| Self::default_path());
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }

    pub fn init_default() -> Result<()> {
        let path = Self::default_path();
        std::fs::create_dir_all(path.parent().unwrap())?;
        let config = Config::default();
        std::fs::write(&path, toml::to_string_pretty(&config)?)?;
        Ok(())
    }

    pub fn default_path() -> PathBuf {
        home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".config")
            .join("showreel")
            .join("config.toml")
    }

    pub fn get_profile(&self, name: &str) -> Option<&ExportProfile> {
        self.export.profiles.iter().find(|p| p.name == name)
    }
}
