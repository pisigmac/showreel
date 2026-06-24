use crate::config::Config;
use crate::error::{Result, ShowreelError};
use crate::process::timeline::Timeline;
use crate::cli::ExportFormat;
use crate::gpu::GpuEncoder;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;
use tracing::{info, debug, warn};

#[derive(Clone)]
pub struct Exporter {
    ffmpeg_path: PathBuf,
    pub temp_dir: PathBuf,
    config: Config,
    gpu_encoder: GpuEncoder,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WatermarkConfig {
    pub text: String,
    pub font_size: u32,
    pub color: String,
    pub position: String,
    pub opacity: f64,
    pub background: Option<String>,
}

impl Default for WatermarkConfig {
    fn default() -> Self {
        WatermarkConfig {
            text: "Showreel".to_string(),
            font_size: 24,
            color: "white".to_string(),
            position: "bottom-right".to_string(),
            opacity: 0.7,
            background: Some("rgba(0,0,0,0.5)".to_string()),
        }
    }
}

impl Exporter {
    pub fn new(config: &Config) -> Result<Self> {
        let ffmpeg_path = config.export.ffmpeg_path.clone()
            .or_else(|| find_ffmpeg())
            .ok_or_else(|| ShowreelError::FFmpeg(
                "FFmpeg not found. Install FFmpeg or set ffmpeg_path in config.".to_string()
            ))?;

        let temp_dir = config.export.temp_dir.clone()
            .unwrap_or_else(|| std::env::temp_dir().join("showreel"));

        std::fs::create_dir_all(&temp_dir).ok();

        let gpu_encoder = GpuEncoder::detect();
        info!("GPU encoder detected: {}", gpu_encoder.name());

        Ok(Exporter { ffmpeg_path, temp_dir, config: config.clone(), gpu_encoder })
    }

    pub async fn run(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
    ) -> Result<PathBuf> {
        self.run_with_options(timeline, format, profile_name, None, false, None).await
    }

    pub async fn run_with_audio(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
        audio_path: Option<&PathBuf>,
    ) -> Result<PathBuf> {
        self.run_with_options(timeline, format, profile_name, audio_path, false, None).await
    }

    pub async fn run_with_watermark(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
        watermark: Option<WatermarkConfig>,
    ) -> Result<PathBuf> {
        self.run_with_options(timeline, format, profile_name, None, false, watermark).await
    }

    pub async fn run_gpu(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
    ) -> Result<PathBuf> {
        self.run_with_options(timeline, format, profile_name, None, true, None).await
    }

    pub async fn run_full(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
        audio_path: Option<&PathBuf>,
        use_gpu: bool,
        watermark: Option<WatermarkConfig>,
    ) -> Result<PathBuf> {
        self.run_with_options(timeline, format, profile_name, audio_path, use_gpu, watermark).await
    }

    async fn run_with_options(
        &self,
        timeline: &Timeline,
        format: ExportFormat,
        profile_name: Option<&str>,
        audio_path: Option<&PathBuf>,
        use_gpu: bool,
        watermark: Option<WatermarkConfig>,
    ) -> Result<PathBuf> {
        let profile_name = profile_name.unwrap_or("fullhd");
        let profile = self.config.get_profile(profile_name)
            .ok_or_else(|| ShowreelError::Export(format!("Unknown profile: {}", profile_name)))?;

        let encoder = if use_gpu && self.gpu_encoder.is_available() {
            info!("Using GPU acceleration: {}", self.gpu_encoder.name());
            &self.gpu_encoder
        } else {
            if use_gpu && !self.gpu_encoder.is_available() {
                warn!("GPU requested but no encoder available. Falling back to CPU.");
            }
            &GpuEncoder::None
        };

        info!("Exporting with profile: {} ({}x{} @ {}fps) using {}", 
            profile_name, profile.width, profile.height, profile.fps, encoder.name());

        let out_path = self.temp_dir.join(format!(
            "showreel_export_{}.{}",
            crate::utils::timestamp_ms(),
            profile.format
        ));

        match timeline.source_type.as_str() {
            "browser" => self.export_browser(timeline, &out_path, format, profile, audio_path, encoder, watermark.as_ref()).await?,
            "terminal" => self.export_terminal(timeline, &out_path, format, profile, audio_path, encoder, watermark.as_ref()).await?,
            _ => return Err(ShowreelError::Export("Unknown source type".to_string())),
        }

        Ok(out_path)
    }

    async fn export_browser(
        &self,
        timeline: &Timeline,
        out_path: &PathBuf,
        format: ExportFormat,
        profile: &crate::config::ExportProfile,
        audio_path: Option<&PathBuf>,
        encoder: &GpuEncoder,
        watermark: Option<&WatermarkConfig>,
    ) -> Result<()> {
        let mut inputs = vec![];
        for track in &timeline.tracks {
            if matches!(track.track_type, crate::process::timeline::TrackType::Video) {
                for clip in &track.clips {
                    inputs.push((clip.start_ms, clip.end_ms, clip.source_ref.clone()));
                }
            }
        }

        if inputs.is_empty() {
            return Err(ShowreelError::Export("No video clips found".to_string()));
        }

        let concat_path = self.temp_dir.join(format!("concat_{}.txt", crate::utils::timestamp_ms()));
        let mut concat_content = String::new();

        for (start, end, ref_path) in &inputs {
            let duration_ms = end - start;
            let duration_sec = duration_ms as f64 / 1000.0;
            concat_content.push_str(&format!("file '{}'
duration {}
", ref_path, duration_sec));
        }

        tokio::fs::write(&concat_path, concat_content)
            .await
            .map_err(ShowreelError::Io)?;

        let mut cmd = Command::new(&self.ffmpeg_path);
        cmd.arg("-y")
            .arg("-f").arg("concat")
            .arg("-safe").arg("0")
            .arg("-i").arg(&concat_path);

        if let Some(audio) = audio_path {
            cmd.arg("-i").arg(audio);
        }

        let mut filter_parts = vec![];

        for effect in &timeline.effects {
            if effect.effect_type == "zoom_pulse" || effect.effect_type == "highlight" {
                let scale = effect.params.get("scale")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.5);
                let start_sec = effect.start_ms as f64 / 1000.0;
                let end_sec = effect.end_ms as f64 / 1000.0;

                filter_parts.push(format!(
                    "zoompan=z='if(between(t,{},{}),{},1)':d=1:s={}x{}",
                    start_sec, end_sec, scale, profile.width, profile.height
                ));
            }

            if effect.effect_type == "mouse_click" || effect.effect_type == "mouse_click_inferred" {
                if let (Some(x), Some(y)) = (effect.params.get("x").and_then(|v| v.as_f64()),
                                               effect.params.get("y").and_then(|v| v.as_f64())) {
                    let radius = effect.params.get("radius").and_then(|v| v.as_u64()).unwrap_or(20);
                    let color = effect.params.get("color").and_then(|v| v.as_str()).unwrap_or("#00d4aa");
                    let start_sec = effect.start_ms as f64 / 1000.0;
                    let end_sec = effect.end_ms as f64 / 1000.0;

                    let rgb = hex_to_rgb(color).unwrap_or((0, 212, 170));

                    filter_parts.push(format!(
                        "drawbox=x={}:y={}:w={}:h={}:color={}@{:.2}:t=fill:enable='between(t,{},{})'",
                        (x * profile.width as f64) as u32 - radius as u32 / 2,
                        (y * profile.height as f64) as u32 - radius as u32 / 2,
                        radius,
                        radius,
                        format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2),
                        effect.params.get("opacity").and_then(|v| v.as_f64()).unwrap_or(0.8),
                        start_sec, end_sec
                    ));
                }
            }
        }

        filter_parts.push(format!("scale={}:{}", profile.width, profile.height));

        if let Some(wm) = watermark {
            let pos = match wm.position.as_str() {
                "top-left" => "x=10:y=10".to_string(),
                "top-right" => format!("x=w-text_w-10:y=10"),
                "bottom-left" => format!("x=10:y=h-text_h-10"),
                "bottom-right" => format!("x=w-text_w-10:y=h-text_h-10"),
                "center" => format!("x=(w-text_w)/2:y=(h-text_h)/2"),
                _ => format!("x=w-text_w-10:y=h-text_h-10"),
            };

            let bg_expr = if let Some(ref bg) = wm.background {
                format!(":box=1:boxcolor={}", bg)
            } else {
                "".to_string()
            };

            filter_parts.push(format!(
                "drawtext=text='{}':fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf:{}:fontsize={}:fontcolor={}@{:.2}{}",
                wm.text.replace("'", "\'"),
                pos,
                wm.font_size,
                wm.color,
                wm.opacity,
                bg_expr
            ));
        }

        if !filter_parts.is_empty() {
            cmd.arg("-vf").arg(filter_parts.join(","));
        }

        cmd.arg("-r").arg(profile.fps.to_string());

        if audio_path.is_some() {
            cmd.arg("-c:a").arg("aac")
                .arg("-b:a").arg("192k")
                .arg("-shortest");
        }

        match format {
            ExportFormat::Mp4 => {
                if encoder.is_available() {
                    crate::gpu::apply_gpu_encoder(&mut cmd, encoder, "slow");
                } else {
                    cmd.arg("-c:v").arg("libx264")
                        .arg("-preset").arg("slow")
                        .arg("-crf").arg(profile.crf.map(|c| c.to_string()).unwrap_or_else(|| "23".to_string()));
                }
                cmd.arg("-pix_fmt").arg(profile.pixel_format.as_deref().unwrap_or("yuv420p"));
            }
            ExportFormat::Gif => {
                cmd.arg("-vf").arg(format!(
                    "fps={},scale={}:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse",
                    profile.fps, profile.width
                ));
            }
            ExportFormat::Webm => {
                if encoder.is_available() {
                    // VP9 doesn't have GPU encoder equivalents in most cases, use CPU
                    cmd.arg("-c:v").arg("libvpx-vp9")
                        .arg("-crf").arg("30")
                        .arg("-b:v").arg("0");
                } else {
                    cmd.arg("-c:v").arg("libvpx-vp9")
                        .arg("-crf").arg("30")
                        .arg("-b:v").arg("0");
                }
                if audio_path.is_some() {
                    cmd.arg("-c:a").arg("libopus").arg("-b:a").arg("128k");
                }
            }
        }

        for arg in &profile.extra_args {
            cmd.arg(arg);
        }

        cmd.arg(out_path);

        debug!("FFmpeg command: {:?}", cmd);

        let output = cmd.output()
            .await
            .map_err(|e| ShowreelError::FFmpeg(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ShowreelError::FFmpeg(format!("FFmpeg failed: {}", stderr)));
        }

        info!("Browser export complete: {}", out_path.display());
        Ok(())
    }

    async fn export_terminal(
        &self,
        timeline: &Timeline,
        out_path: &PathBuf,
        format: ExportFormat,
        profile: &crate::config::ExportProfile,
        audio_path: Option<&PathBuf>,
        encoder: &GpuEncoder,
        watermark: Option<&WatermarkConfig>,
    ) -> Result<()> {
        info!("Terminal export: rendering frames...");

        let frames_dir = self.temp_dir.join(format!("term_frames_{}", crate::utils::timestamp_ms()));
        tokio::fs::create_dir_all(&frames_dir)
            .await
            .map_err(ShowreelError::Io)?;

        let frames = crate::render::terminal::render_terminal_frames(
            &timeline.events,
            24, 80, profile.fps, &frames_dir,
        ).map_err(|e| ShowreelError::Export(format!("Frame render failed: {}", e)))?;

        if frames.is_empty() {
            return Err(ShowreelError::Export("No frames rendered".to_string()));
        }

        let concat_path = self.temp_dir.join(format!("term_concat_{}.txt", crate::utils::timestamp_ms()));
        let mut concat_content = String::new();
        let frame_duration = 1.0 / profile.fps as f64;

        for frame in &frames {
            concat_content.push_str(&format!("file '{}'
duration {}
", 
                frame.display(), frame_duration));
        }

        tokio::fs::write(&concat_path, concat_content)
            .await
            .map_err(ShowreelError::Io)?;

        let mut cmd = Command::new(&self.ffmpeg_path);
        cmd.arg("-y")
            .arg("-f").arg("concat")
            .arg("-safe").arg("0")
            .arg("-i").arg(&concat_path);

        if let Some(audio) = audio_path {
            cmd.arg("-i").arg(audio);
        }

        let mut filter_parts = vec![format!("scale={}:{}", profile.width, profile.height)];

        if let Some(wm) = watermark {
            let pos = match wm.position.as_str() {
                "top-left" => "x=10:y=10".to_string(),
                "top-right" => format!("x=w-text_w-10:y=10"),
                "bottom-left" => format!("x=10:y=h-text_h-10"),
                "bottom-right" => format!("x=w-text_w-10:y=h-text_h-10"),
                "center" => format!("x=(w-text_w)/2:y=(h-text_h)/2"),
                _ => format!("x=w-text_w-10:y=h-text_h-10"),
            };

            let bg_expr = if let Some(ref bg) = wm.background {
                format!(":box=1:boxcolor={}", bg)
            } else {
                "".to_string()
            };

            filter_parts.push(format!(
                "drawtext=text='{}':fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf:{}:fontsize={}:fontcolor={}@{:.2}{}",
                wm.text.replace("'", "\'"),
                pos,
                wm.font_size,
                wm.color,
                wm.opacity,
                bg_expr
            ));
        }

        cmd.arg("-vf").arg(filter_parts.join(","))
            .arg("-r").arg(profile.fps.to_string());

        if audio_path.is_some() {
            cmd.arg("-c:a").arg("aac")
                .arg("-b:a").arg("192k")
                .arg("-shortest");
        }

        match format {
            ExportFormat::Mp4 => {
                if encoder.is_available() {
                    crate::gpu::apply_gpu_encoder(&mut cmd, encoder, "slow");
                } else {
                    cmd.arg("-c:v").arg("libx264")
                        .arg("-preset").arg("slow")
                        .arg("-crf").arg("23");
                }
                cmd.arg("-pix_fmt").arg("yuv420p");
            }
            ExportFormat::Gif => {
                cmd.arg("-vf").arg(format!(
                    "fps={},scale={}:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse",
                    profile.fps, profile.width
                ));
            }
            ExportFormat::Webm => {
                cmd.arg("-c:v").arg("libvpx-vp9")
                    .arg("-crf").arg("30")
                    .arg("-b:v").arg("0");
                if audio_path.is_some() {
                    cmd.arg("-c:a").arg("libopus").arg("-b:a").arg("128k");
                }
            }
        }

        cmd.arg(out_path);

        let output = cmd.output()
            .await
            .map_err(|e| ShowreelError::FFmpeg(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ShowreelError::FFmpeg(format!("FFmpeg failed: {}", stderr)));
        }

        for frame in &frames {
            let _ = tokio::fs::remove_file(frame).await;
        }
        let _ = tokio::fs::remove_dir(&frames_dir).await;

        info!("Terminal export complete: {}", out_path.display());
        Ok(())
    }
}

fn find_ffmpeg() -> Option<PathBuf> {
    let candidates = ["ffmpeg", "/usr/bin/ffmpeg", "/usr/local/bin/ffmpeg"];
    for c in &candidates {
        if let Ok(path) = which::which(c) {
            return Some(path);
        }
    }
    None
}

fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some((r, g, b))
    } else {
        None
    }
}
