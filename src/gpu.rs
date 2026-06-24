use crate::error::{Result, ShowreelError};
use tokio::process::Command;
use tracing::{info, warn, debug};

#[derive(Debug, Clone, PartialEq)]
pub enum GpuEncoder {
    None,
    Nvenc,        // NVIDIA
    VideoToolbox, // macOS
    Vaapi,        // Linux Intel/AMD
    Amf,          // AMD Windows/Linux
}

impl GpuEncoder {
    pub fn detect() -> Self {
        // Check NVIDIA
        if Self::check_ffmpeg_encoder("h264_nvenc") {
            info!("GPU encoder detected: NVIDIA NVENC");
            return GpuEncoder::Nvenc;
        }

        // Check macOS VideoToolbox
        if Self::check_ffmpeg_encoder("h264_videotoolbox") {
            info!("GPU encoder detected: Apple VideoToolbox");
            return GpuEncoder::VideoToolbox;
        }

        // Check VAAPI (Linux)
        if Self::check_ffmpeg_encoder("h264_vaapi") {
            info!("GPU encoder detected: VAAPI");
            return GpuEncoder::Vaapi;
        }

        // Check AMD AMF
        if Self::check_ffmpeg_encoder("h264_amf") {
            info!("GPU encoder detected: AMD AMF");
            return GpuEncoder::Amf;
        }

        warn!("No GPU encoder detected, falling back to CPU (libx264)");
        GpuEncoder::None
    }

    fn check_ffmpeg_encoder(encoder: &str) -> bool {
        let output = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-encoders"])
            .output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                stdout.contains(encoder) || stderr.contains(encoder)
            }
            Err(_) => false,
        }
    }

    pub fn video_codec(&self) -> &'static str {
        match self {
            GpuEncoder::Nvenc => "h264_nvenc",
            GpuEncoder::VideoToolbox => "h264_videotoolbox",
            GpuEncoder::Vaapi => "h264_vaapi",
            GpuEncoder::Amf => "h264_amf",
            GpuEncoder::None => "libx264",
        }
    }

    pub fn preset_flag(&self) -> &'static str {
        match self {
            GpuEncoder::Nvenc => "-preset",
            GpuEncoder::VideoToolbox => "-realtime", // VideoToolbox uses -realtime flag
            GpuEncoder::Vaapi => "-compression_level",
            GpuEncoder::Amf => "-usage",
            GpuEncoder::None => "-preset",
        }
    }

    pub fn preset_value(&self, quality: &str) -> &'static str {
        match self {
            GpuEncoder::Nvenc => match quality {
                "fast" => "fast",
                "slow" => "slow",
                _ => "medium",
            },
            GpuEncoder::VideoToolbox => match quality {
                "fast" => "1",
                "slow" => "0",
                _ => "1",
            },
            GpuEncoder::Vaapi => match quality {
                "fast" => "2",
                "slow" => "7",
                _ => "4",
            },
            GpuEncoder::Amf => match quality {
                "fast" => "transcoding",
                "slow" => "webcam",
                _ => "transcoding",
            },
            GpuEncoder::None => match quality {
                "fast" => "fast",
                "slow" => "slow",
                _ => "medium",
            },
        }
    }

    pub fn extra_args(&self) -> Vec<&'static str> {
        match self {
            GpuEncoder::Nvenc => vec!["-rc", "vbr_hq", "-cq", "23"],
            GpuEncoder::VideoToolbox => vec!["-allow_sw", "1"],
            GpuEncoder::Vaapi => vec!["-vaapi_device", "/dev/dri/renderD128"],
            GpuEncoder::Amf => vec!["-rc", "cqp", "-qp_p", "23", "-qp_i", "23"],
            GpuEncoder::None => vec![],
        }
    }

    pub fn is_available(&self) -> bool {
        !matches!(self, GpuEncoder::None)
    }

    pub fn name(&self) -> &'static str {
        match self {
            GpuEncoder::Nvenc => "NVIDIA NVENC",
            GpuEncoder::VideoToolbox => "Apple VideoToolbox",
            GpuEncoder::Vaapi => "VAAPI",
            GpuEncoder::Amf => "AMD AMF",
            GpuEncoder::None => "CPU (libx264)",
        }
    }
}

pub fn apply_gpu_encoder(
    cmd: &mut Command,
    encoder: &GpuEncoder,
    quality: &str,
) {
    cmd.arg("-c:v").arg(encoder.video_codec());

    if encoder.is_available() {
        cmd.arg(encoder.preset_flag())
            .arg(encoder.preset_value(quality));

        for arg in encoder.extra_args() {
            cmd.arg(arg);
        }
    } else {
        cmd.arg("-preset").arg(quality)
            .arg("-crf").arg("23");
    }

    debug!("Applied GPU encoder: {} with quality: {}", encoder.name(), quality);
}

pub async fn benchmark_encoders(duration_secs: u64) -> Result<Vec<(GpuEncoder, f64)>> {
    let mut results = vec![];
    let test_file = std::env::temp_dir().join("showreel_gpu_benchmark.mp4");

    // Generate test video
    let generate = std::process::Command::new("ffmpeg")
        .args([
            "-y", "-f", "lavfi", "-i", "testsrc=duration=5:size=1920x1080:rate=30",
            "-pix_fmt", "yuv420p", test_file.to_str().unwrap(),
        ])
        .output()
        .map_err(|e| ShowreelError::FFmpeg(format!("Benchmark generation failed: {}", e)))?;

    if !generate.status.success() {
        return Err(ShowreelError::FFmpeg("Benchmark video generation failed".to_string()));
    }

    let encoders = vec![
        GpuEncoder::detect(),
        GpuEncoder::None, // Always test CPU fallback
    ];

    for encoder in encoders {
        let output = std::env::temp_dir().join(format!("showreel_benchmark_{}.mp4", 
            encoder.video_codec().replace("h264_", "")));

        let start = std::time::Instant::now();

        let mut cmd = std::process::Command::new("ffmpeg");
        cmd.arg("-y")
            .arg("-i").arg(test_file.to_str().unwrap())
            .arg("-t").arg(duration_secs.to_string());

        // Apply encoder args manually since apply_gpu_encoder takes tokio::process::Command
        cmd.arg("-c:v").arg(encoder.video_codec());
        if encoder.is_available() {
            cmd.arg(encoder.preset_flag())
                .arg(encoder.preset_value("fast"));
            for arg in encoder.extra_args() {
                cmd.arg(arg);
            }
        } else {
            cmd.arg("-preset").arg("fast")
                .arg("-crf").arg("23");
        }

        cmd.arg("-pix_fmt").arg("yuv420p")
            .arg(output.to_str().unwrap());

        let result = cmd.output()
            .map_err(|e| ShowreelError::FFmpeg(format!("Benchmark encode failed: {}", e)))?;

        if result.status.success() {
            let elapsed = start.elapsed().as_secs_f64();
            let file_size = std::fs::metadata(&output)
                .map(|m| m.len() as f64 / 1024.0 / 1024.0)
                .unwrap_or(0.0);

            results.push((encoder.clone(), elapsed));
            info!("Benchmark {}: {:.2}s, {:.1}MB", encoder.name(), elapsed, file_size);

            let _ = std::fs::remove_file(&output);
        } else {
            warn!("Benchmark failed for {}", encoder.name());
        }
    }

    let _ = std::fs::remove_file(&test_file);
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_encoder_name() {
        assert_eq!(GpuEncoder::Nvenc.name(), "NVIDIA NVENC");
        assert_eq!(GpuEncoder::VideoToolbox.name(), "Apple VideoToolbox");
        assert_eq!(GpuEncoder::Vaapi.name(), "VAAPI");
        assert_eq!(GpuEncoder::Amf.name(), "AMD AMF");
        assert_eq!(GpuEncoder::None.name(), "CPU (libx264)");
    }

    #[test]
    fn test_gpu_encoder_codec() {
        assert_eq!(GpuEncoder::Nvenc.video_codec(), "h264_nvenc");
        assert_eq!(GpuEncoder::None.video_codec(), "libx264");
    }

    #[test]
    fn test_gpu_encoder_preset() {
        assert_eq!(GpuEncoder::Nvenc.preset_value("fast"), "fast");
        assert_eq!(GpuEncoder::VideoToolbox.preset_value("fast"), "1");
        assert_eq!(GpuEncoder::Vaapi.preset_value("slow"), "7");
    }
}
