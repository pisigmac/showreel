use crate::config::Config;
use crate::error::{Result, ShowreelError};
use crate::utils::{generate_id, default_data_dir, ensure_dir};
use std::path::PathBuf;
use chromiumoxide::{Browser, BrowserConfig, page::ScreenshotParams, handler::viewport::Viewport};
use futures::StreamExt;
use tokio::time::{interval, Duration};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use serde_json::json;
use tracing::{info, debug, error};

pub async fn capture(target: &str, output: Option<&PathBuf>, config: &Config) -> Result<()> {
    let out_path = output.cloned().unwrap_or_else(|| {
        let mut p = default_data_dir().join("captures");
        let _ = ensure_dir(&p);
        p.push(format!("browser_{}.sr", generate_id()));
        p
    });

    info!("Starting browser capture: target={}, output={}", target, out_path.display());

    let browser_config = BrowserConfig::builder()
        .viewport(
            Viewport {
                width: config.capture.browser.viewport_width,
                height: config.capture.browser.viewport_height,
                device_scale_factor: Some(2.0),
                emulating_mobile: false,
                is_landscape: true,
                has_touch: false,
            }
        )
        .request_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| ShowreelError::Browser(e.to_string()))?;

    let (mut browser, mut handler) = Browser::launch(browser_config)
        .await
        .map_err(|e| ShowreelError::Browser(e.to_string()))?;

    let handle = tokio::task::spawn(async move {
        while let Some(h) = handler.next().await {
            if h.is_err() {
                break;
            }
        }
    });

    let page = browser.new_page(target)
        .await
        .map_err(|e| ShowreelError::Browser(e.to_string()))?;

    // Wait for page to settle
    tokio::time::sleep(Duration::from_secs(3)).await;

    let mut frames = vec![];
    let mut tick = interval(Duration::from_millis(1000 / config.capture.browser.fps as u64));
    let duration = Duration::from_secs(30); // Default 30s capture, configurable later
    let start = tokio::time::Instant::now();

    while start.elapsed() < duration {
        tick.tick().await;

        let screenshot = page.screenshot(ScreenshotParams::default())
            .await
            .map_err(|e| ShowreelError::Browser(e.to_string()))?;

        let timestamp = crate::utils::timestamp_ms();
        let frame_filename = format!("frame_{:012}.png", timestamp);
        let frame_path = out_path.parent().unwrap().join(&frame_filename);

        let mut file = File::create(&frame_path)
            .await
            .map_err(ShowreelError::Io)?;
        file.write_all(&screenshot)
            .await
            .map_err(ShowreelError::Io)?;

        frames.push(json!({
            "timestamp": timestamp,
            "file": frame_filename,
            "width": config.capture.browser.viewport_width,
            "height": config.capture.browser.viewport_height,
        }));

        debug!("Captured frame at {}ms", timestamp);
    }

    let manifest = json!({
        "version": "1.0",
        "type": "browser",
        "target": target,
        "created_at": crate::utils::timestamp_ms(),
        "config": {
            "viewport_width": config.capture.browser.viewport_width,
            "viewport_height": config.capture.browser.viewport_height,
            "fps": config.capture.browser.fps,
        },
        "frames": frames,
    });

    let manifest_path = out_path.with_extension("manifest.json");
    let mut manifest_file = File::create(&manifest_path)
        .await
        .map_err(ShowreelError::Io)?;
    manifest_file.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())
        .await
        .map_err(ShowreelError::Io)?;

    // Write the .sr file (simple metadata pointing to manifest)
    let sr_meta = json!({
        "manifest": manifest_path.file_name().unwrap().to_str().unwrap(),
        "type": "browser",
    });
    let mut sr_file = File::create(&out_path)
        .await
        .map_err(ShowreelError::Io)?;
    sr_file.write_all(serde_json::to_string(&sr_meta)?.as_bytes())
        .await
        .map_err(ShowreelError::Io)?;

    browser.close().await.ok();
    handle.abort();

    info!("Browser capture complete: {} frames saved to {}", frames.len(), out_path.display());
    println!("Capture saved: {}", out_path.display());
    println!("Manifest: {}", manifest_path.display());

    Ok(())
}
