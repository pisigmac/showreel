use anyhow::Result;
use showreel::cli::{Cli, Commands};
use showreel::config::Config;
use showreel::capture::{browser, terminal};
use showreel::process::{timeline, ai, effects};
use showreel::export::ffmpeg;
use showreel::cli::ExportFormat;
use showreel::server;
use clap::Parser;
use tracing::{info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize Prometheus metrics (optional, on port 9090)
    let _ = showreel::metrics::init_metrics(9090);

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let config = Config::load_or_default(cli.config.as_ref())?;

    match cli.command {
        Commands::Capture { target, output, mode, audio, duration } => {
            info!("Starting capture: target={}, mode={:?}, audio={}", target, mode, audio);

            let audio_capture = if audio {
                let ac = showreel::audio::AudioCapture::new(showreel::audio::AudioConfig::default());
                let stream = ac.start()?;
                Some((ac, stream))
            } else {
                None
            };

            match mode {
                showreel::cli::CaptureMode::Browser => {
                    browser::capture(&target, output.as_ref(), &config).await?;
                }
                showreel::cli::CaptureMode::Terminal => {
                    terminal::capture(output.as_ref(), &config).await?;
                }
            }

            // Save audio if captured
            if let Some((ac, _stream)) = audio_capture {
                let audio_path = output.as_ref().map(|p| p.with_extension("wav"))
                    .unwrap_or_else(|| std::env::temp_dir().join(format!("showreel_audio_{}.wav", showreel::utils::timestamp_ms())));
                ac.save_wav(&audio_path)?;
                println!("Audio saved to: {}", audio_path.display());
            }
        }
        Commands::Process { file, captions, detect_scenes } => {
            info!("Processing recording: {}", file.display());
            let mut tl = timeline::Timeline::load(&file)?;
            if detect_scenes {
                ai::detect_key_moments(&mut tl, &config).await?;
            }
            if captions {
                ai::generate_captions(&mut tl, &config).await?;
            }
            effects::apply_default_effects(&mut tl, &config);
            effects::detect_clicks_from_events(&mut tl);
            let out = file.with_extension("processed.sr");
            tl.save(&out)?;
            println!("Processed timeline saved to: {}", out.display());
        }
        Commands::Export { file, format, profile, watermark, gpu, with_audio } => {
            info!("Exporting: format={:?}, profile={:?}, gpu={}", format, profile, gpu);
            let tl = timeline::Timeline::load(&file)?;
            let exporter = ffmpeg::Exporter::new(&config)?;

            let audio_path = if with_audio {
                let wav_path = file.with_extension("wav");
                if wav_path.exists() { Some(wav_path) } else { None }
            } else { None };

            let wm_config = watermark.as_ref().map(|text| showreel::export::ffmpeg::WatermarkConfig {
                text: text.clone(),
                ..Default::default()
            });

            let path = exporter.run_full(&tl, format, profile.as_deref(), audio_path.as_ref(), gpu, wm_config).await?;

            println!("Exported to: {}", path.display());
        }
        Commands::Dashboard { port } => {
            info!("Starting dashboard on port {}", port);
            server::start(port, &config).await?;
        }
        Commands::Config { action } => {
            match action {
                showreel::cli::ConfigAction::Show => {
                    println!("{}", toml::to_string_pretty(&config)?);
                }
                showreel::cli::ConfigAction::Init => {
                    Config::init_default()?;
                    println!("Default config written to ~/.config/showreel/config.toml");
                }
            }
        }
        Commands::CiCapture { url, mode, profile, output } => {
            info!("CI capture: url={}, mode={:?}, profile={}", url, mode, profile);
            let out_dir = output.unwrap_or_else(|| std::env::temp_dir());
            let mode_str = match mode {
                showreel::cli::CaptureMode::Browser => "browser",
                showreel::cli::CaptureMode::Terminal => "terminal",
            };
            let path = showreel::ci_capture::run_ci_capture(&url, mode_str, &out_dir, &profile, &config).await?;
            println!("CI export complete: {}", path.display());
        }
        Commands::GpuBenchmark { duration } => {
            println!("Benchmarking GPU encoders ({}s test)...", duration);
            let results = showreel::gpu::benchmark_encoders(duration).await?;
            println!("\nEncoder Benchmark Results:");
            println!("{:<25} {:>10}", "Encoder", "Time (s)");
            println!("{}", "-".repeat(40));
            for (encoder, time) in results {
                println!("{:<25} {:>10.2}", encoder.name(), time);
            }
        }
        Commands::AudioDevices => {
            let devices = showreel::audio::list_audio_devices()?;
            println!("Audio Input Devices:");
            for (i, device) in devices.iter().enumerate() {
                println!("  {}. {}", i + 1, device);
            }
        }
    }

    Ok(())
}
