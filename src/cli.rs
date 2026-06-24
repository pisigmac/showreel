use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "showreel")]
#[command(about = "Terminal-to-cinema. Capture, edit, and export viral-ready demos.")]
#[command(version = "0.1.0")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true, help = "Path to config file")]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Capture a browser or terminal session")]
    Capture {
        #[arg(help = "Target URL (browser) or command (terminal)")]
        target: String,

        #[arg(short, long, help = "Output file path")]
        output: Option<PathBuf>,

        #[arg(short, long, value_enum, default_value = "browser", help = "Capture mode")]
        mode: CaptureMode,

        #[arg(long, help = "Record audio narration (microphone)")]
        audio: bool,

        #[arg(long, help = "Capture duration in seconds (default: 30)")]
        duration: Option<u64>,
    },

    #[command(about = "Process a recording with AI effects")]
    Process {
        #[arg(help = "Input .sr file")]
        file: PathBuf,

        #[arg(long, help = "Generate AI captions")]
        captions: bool,

        #[arg(long, help = "Detect key scenes automatically")]
        detect_scenes: bool,
    },

    #[command(about = "Export to MP4, GIF, or WebM")]
    Export {
        #[arg(help = "Input .sr file")]
        file: PathBuf,

        #[arg(short, long, value_enum, default_value = "mp4", help = "Output format")]
        format: ExportFormat,

        #[arg(short, long, help = "Export profile (twitter, github, producthunt, fullhd)")]
        profile: Option<String>,

        #[arg(long, help = "Add watermark text overlay")]
        watermark: Option<String>,

        #[arg(long, help = "Use GPU acceleration if available")]
        gpu: bool,

        #[arg(long, help = "Include audio track in export")]
        with_audio: bool,
    },

    #[command(about = "Launch the web dashboard")]
    Dashboard {
        #[arg(short, long, default_value = "8080", help = "Port to bind")]
        port: u16,
    },

    #[command(about = "Manage configuration")]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    #[command(about = "Run CI capture for automated demos")]
    CiCapture {
        #[arg(help = "URL to capture")]
        url: String,

        #[arg(short, long, value_enum, default_value = "browser", help = "Capture mode")]
        mode: CaptureMode,

        #[arg(short, long, default_value = "producthunt", help = "Export profile")]
        profile: String,

        #[arg(short, long, help = "Output directory")]
        output: Option<PathBuf>,
    },

    #[command(about = "Benchmark GPU encoders")]
    GpuBenchmark {
        #[arg(short, long, default_value = "5", help = "Benchmark duration in seconds")]
        duration: u64,
    },

    #[command(about = "List audio input devices")]
    AudioDevices,
}

#[derive(ValueEnum, Clone, Debug)]
pub enum CaptureMode {
    Browser,
    Terminal,
}

#[derive(ValueEnum, Clone, Debug)]
pub enum ExportFormat {
    Mp4,
    Gif,
    Webm,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    Show,
    Init,
}
