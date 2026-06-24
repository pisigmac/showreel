use crate::config::Config;
use crate::error::{Result, ShowreelError};
use crate::utils::{generate_id, default_data_dir, ensure_dir};
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::path::PathBuf;
use std::io::{Read, Write};
use serde_json::json;
use tracing::{info, debug};

pub async fn capture(output: Option<&PathBuf>, config: &Config) -> Result<()> {
    let out_path = output.cloned().unwrap_or_else(|| {
        let mut p = default_data_dir().join("captures");
        let _ = ensure_dir(&p);
        p.push(format!("terminal_{}.sr", generate_id()));
        p
    });

    info!("Starting terminal capture, output: {}", out_path.display());

    let pty_system = NativePtySystem::default();
    let pair = pty_system
        .openpty(PtySize {
            rows: config.capture.terminal.rows,
            cols: config.capture.terminal.cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| ShowreelError::Terminal(e.to_string()))?;

    let mut cmd = CommandBuilder::new(&config.capture.terminal.shell);
    cmd.cwd(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let mut child = pair.slave.spawn_command(cmd)
        .map_err(|e| ShowreelError::Terminal(e.to_string()))?;

    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader()
        .map_err(|e| ShowreelError::Terminal(e.to_string()))?;
    let mut writer = pair.master.take_writer()
        .map_err(|e| ShowreelError::Terminal(e.to_string()))?;

    // Spawn input forwarding in background
    let input_handle = std::thread::spawn(move || {
        let stdin = std::io::stdin();
        let mut stdin_lock = stdin.lock();
        let mut buf = [0u8; 1024];
        loop {
            match stdin_lock.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if writer.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    if writer.flush().is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    // Record output with timestamps
    let mut events = vec![];
    let start_time = std::time::Instant::now();
    let mut buf = [0u8; 4096];

    println!("Recording terminal session. Type 'exit' or Ctrl+D to stop.");

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let elapsed = start_time.elapsed().as_millis() as u64;
                let data = String::from_utf8_lossy(&buf[..n]).to_string();
                events.push(json!({
                    "type": "output",
                    "timestamp": elapsed,
                    "data": data,
                }));
                debug!("Recorded {} bytes at {}ms", n, elapsed);

                // Echo to user so they can see what they're doing
                print!("{}", data);
                std::io::stdout().flush().ok();
            }
            Err(e) => {
                if e.kind() != std::io::ErrorKind::WouldBlock {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }

        // Check if child exited
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
    }

    input_handle.join().ok();
    drop(pair.master);

    let manifest = json!({
        "version": "1.0",
        "type": "terminal",
        "created_at": crate::utils::timestamp_ms(),
        "config": {
            "shell": config.capture.terminal.shell,
            "rows": config.capture.terminal.rows,
            "cols": config.capture.terminal.cols,
        },
        "events": events,
    });

    let manifest_path = out_path.with_extension("manifest.json");
    std::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?)
        .map_err(ShowreelError::Io)?;

    let sr_meta = json!({
        "manifest": manifest_path.file_name().unwrap().to_str().unwrap(),
        "type": "terminal",
    });
    std::fs::write(&out_path, serde_json::to_string(&sr_meta)?)
        .map_err(ShowreelError::Io)?;

    info!("Terminal capture complete: {} events saved", events.len());
    println!("Capture saved: {}", out_path.display());

    Ok(())
}
