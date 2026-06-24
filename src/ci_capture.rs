use crate::config::Config;
use crate::error::Result;
use crate::capture::{browser, terminal};
use crate::process::{timeline, ai, effects};
use crate::export::ffmpeg::Exporter;
use crate::cli::ExportFormat;
use std::path::PathBuf;
use tracing::info;

pub async fn run_ci_capture(
    url: &str,
    mode: &str,
    output_dir: &PathBuf,
    profile: &str,
    config: &Config,
) -> Result<PathBuf> {
    info!("CI capture started: url={}, mode={}, profile={}", url, mode, profile);

    let capture_path = output_dir.join(format!("ci_capture_{}.sr", crate::utils::timestamp_ms()));

    // Capture
    match mode {
        "browser" => {
            browser::capture(url, Some(&capture_path), config).await?;
        }
        "terminal" => {
            terminal::capture(Some(&capture_path), config).await?;
        }
        _ => return Err(crate::error::ShowreelError::Capture(format!("Unknown mode: {}", mode))),
    }

    // Process
    let mut tl = timeline::Timeline::load(&capture_path)?;
    ai::detect_key_moments(&mut tl, config).await?;
    ai::generate_captions(&mut tl, config).await?;
    effects::apply_default_effects(&mut tl, config);
    effects::detect_clicks_from_events(&mut tl);

    let processed_path = capture_path.with_extension("processed.sr");
    tl.save(&processed_path)?;

    // Export
    let exporter = Exporter::new(config)?;
    let out_path = exporter.run(&tl, ExportFormat::Mp4, Some(profile)).await?;

    info!("CI capture complete: {}", out_path.display());
    Ok(out_path)
}
