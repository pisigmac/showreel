use crate::config::Config;
use crate::error::{Result, ShowreelError};
use crate::process::timeline::Timeline;
use std::path::PathBuf;
use tokio::process::Command;
use tracing::{info, debug, error};

/// Encode frames in parallel chunks and merge with FFmpeg concat demuxer
pub async fn parallel_encode(
    frames: &[PathBuf],
    output: &PathBuf,
    profile: &crate::config::ExportProfile,
    ffmpeg_path: &PathBuf,
    workers: usize,
) -> Result<()> {
    if frames.len() < workers * 2 {
        // Not enough frames for parallelization, fall back to single-pass
        info!("Frame count too low for parallel encoding, using single-pass");
        return single_pass_encode(frames, output, profile, ffmpeg_path).await;
    }

    let chunk_size = frames.len() / workers;
    let mut handles = vec![];
    let temp_dir = output.parent().unwrap_or_else(|| std::path::Path::new("."));

    for (i, chunk) in frames.chunks(chunk_size).enumerate() {
        let chunk_output = temp_dir.join(format!("chunk_{}.mp4", i));
        let ffmpeg = ffmpeg_path.clone();
        let chunk_frames: Vec<PathBuf> = chunk.to_vec();
        let prof = profile.clone();

        let chunk_output_clone = chunk_output.clone();
        let handle = tokio::spawn(async move {
            encode_chunk(&chunk_frames, &chunk_output_clone, &prof, &ffmpeg).await
        });
        handles.push((i, handle, chunk_output));
    }

    // Wait for all chunks
    let mut chunk_files = vec![];
    for (i, handle, path) in handles {
        match handle.await {
            Ok(Ok(())) => {
                chunk_files.push(path);
            }
            Ok(Err(e)) => {
                error!("Chunk {} failed: {}", i, e);
                return Err(e);
            }
            Err(e) => {
                error!("Chunk {} task panicked: {}", i, e);
                return Err(ShowreelError::Export(format!("Chunk panic: {}", e)));
            }
        }
    }

    // Concatenate chunks
    concat_chunks(&chunk_files, output, ffmpeg_path).await?;

    // Cleanup chunk files
    for chunk in &chunk_files {
        let _ = tokio::fs::remove_file(chunk).await;
    }

    info!("Parallel encode complete: {} chunks -> {}", chunk_files.len(), output.display());
    Ok(())
}

async fn encode_chunk(
    frames: &[PathBuf],
    output: &PathBuf,
    profile: &crate::config::ExportProfile,
    ffmpeg_path: &PathBuf,
) -> Result<()> {
    if frames.is_empty() {
        return Ok(());
    }

    let concat_path = output.with_extension("concat.txt");
    let mut concat = String::new();
    let frame_duration = 1.0 / profile.fps as f64;

    for frame in frames {
        concat.push_str(&format!("file '{}'
duration {}
", frame.display(), frame_duration));
    }

    tokio::fs::write(&concat_path, concat)
        .await
        .map_err(ShowreelError::Io)?;

    let mut cmd = Command::new(ffmpeg_path);
    cmd.arg("-y")
        .arg("-f").arg("concat")
        .arg("-safe").arg("0")
        .arg("-i").arg(&concat_path)
        .arg("-c:v").arg("libx264")
        .arg("-preset").arg("ultrafast") // Fast for chunks, final will re-encode
        .arg("-crf").arg("23")
        .arg("-pix_fmt").arg("yuv420p")
        .arg("-r").arg(profile.fps.to_string())
        .arg(output);

    let output_data = cmd.output()
        .await
        .map_err(|e| ShowreelError::FFmpeg(e.to_string()))?;

    let _ = tokio::fs::remove_file(&concat_path).await;

    if !output_data.status.success() {
        let stderr = String::from_utf8_lossy(&output_data.stderr);
        return Err(ShowreelError::FFmpeg(format!("Chunk encode failed: {}", stderr)));
    }

    Ok(())
}

async fn concat_chunks(
    chunks: &[PathBuf],
    output: &PathBuf,
    ffmpeg_path: &PathBuf,
) -> Result<()> {
    let concat_path = output.with_extension("final_concat.txt");
    let mut concat = String::new();

    for chunk in chunks {
        concat.push_str(&format!("file '{}'
", chunk.display()));
    }

    tokio::fs::write(&concat_path, concat)
        .await
        .map_err(ShowreelError::Io)?;

    let mut cmd = Command::new(ffmpeg_path);
    cmd.arg("-y")
        .arg("-f").arg("concat")
        .arg("-safe").arg("0")
        .arg("-i").arg(&concat_path)
        .arg("-c").arg("copy") // Stream copy, no re-encode
        .arg(output);

    let output_data = cmd.output()
        .await
        .map_err(|e| ShowreelError::FFmpeg(e.to_string()))?;

    let _ = tokio::fs::remove_file(&concat_path).await;

    if !output_data.status.success() {
        let stderr = String::from_utf8_lossy(&output_data.stderr);
        return Err(ShowreelError::FFmpeg(format!("Concat failed: {}", stderr)));
    }

    Ok(())
}

async fn single_pass_encode(
    frames: &[PathBuf],
    output: &PathBuf,
    profile: &crate::config::ExportProfile,
    ffmpeg_path: &PathBuf,
) -> Result<()> {
    let concat_path = output.with_extension("concat.txt");
    let mut concat = String::new();
    let frame_duration = 1.0 / profile.fps as f64;

    for frame in frames {
        concat.push_str(&format!("file '{}'
duration {}
", frame.display(), frame_duration));
    }

    tokio::fs::write(&concat_path, concat)
        .await
        .map_err(ShowreelError::Io)?;

    let mut cmd = Command::new(ffmpeg_path);
    cmd.arg("-y")
        .arg("-f").arg("concat")
        .arg("-safe").arg("0")
        .arg("-i").arg(&concat_path)
        .arg("-c:v").arg("libx264")
        .arg("-preset").arg("slow")
        .arg("-crf").arg("23")
        .arg("-pix_fmt").arg("yuv420p")
        .arg("-r").arg(profile.fps.to_string())
        .arg(output);

    let output_data = cmd.output()
        .await
        .map_err(|e| ShowreelError::FFmpeg(e.to_string()))?;

    let _ = tokio::fs::remove_file(&concat_path).await;

    if !output_data.status.success() {
        let stderr = String::from_utf8_lossy(&output_data.stderr);
        return Err(ShowreelError::FFmpeg(format!("Encode failed: {}", stderr)));
    }

    Ok(())
}

/// Determine optimal worker count based on CPU cores
pub fn optimal_workers() -> usize {
    std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(4)
        .min(8) // Cap at 8 to avoid overwhelming the system
}
