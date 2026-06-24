# Showreel

> Terminal-to-cinema. Capture, edit, and export viral-ready demos.

Showreel records browser sessions and terminal workflows, then uses AI to auto-edit them into polished product demos. Export to MP4, GIF, or WebM with platform-optimized profiles for Twitter, GitHub, and Product Hunt.

## Quick Start

```bash
# Install dependencies: Rust, FFmpeg, Chrome
# Clone and build
cargo build --release

# 1. Capture a browser session
./target/release/showreel capture https://your-product.com --mode browser

# 2. Capture a terminal workflow
./target/release/showreel capture --mode terminal
# ... do your demo ... type 'exit' to stop

# 3. AI-process the recording
./target/release/showreel process captures/browser_xxx.sr --captions --detect-scenes

# 4. Export for Twitter
./target/release/showreel export captures/browser_xxx.processed.sr --format mp4 --profile twitter

# Or launch the web dashboard
./target/release/showreel dashboard --port 8080
```

## Features

### Capture
- **Browser Capture**: Headless Chrome recording with configurable viewport, FPS, and duration
- **Terminal Capture**: PTY-based shell recording with full TUI support and ANSI color rendering
- **Frame Serving**: Individual frame access via `/api/v1/captures/:id/frames/:frame_name`

### AI Editing
- **Scene Detection**: AI identifies 3-5 key moments for highlight zooms
- **Caption Generation**: Auto-summarizes activity into concise 8-word overlays
- **Caption Styles**: 5 presets (Default, YouTube, TikTok, Minimal, High Contrast) with custom positioning

### Effects
- **Zoom Pulse**: 1.02x scale on command execution
- **Highlight Zoom**: 1.5x scale on AI-detected key moments
- **Cursor Smoothing**: Cubic interpolation for mouse paths
- **Mouse Click Visualization**: Animated drawbox overlays on clicks (inferred from cursor patterns)
- **Auto-trim**: Removes leading silence

### Export
- **Profiles**: Twitter (1200×675), GitHub (800×400 GIF), Product Hunt (1920×1080), Full HD (60fps)
- **Formats**: MP4 (H.264), GIF (palette-optimized), WebM (VP9)
- **Watermark**: Configurable text overlay with position, opacity, color, and background
- **Parallel Encoding**: Chunk-based multi-worker encoding for large captures
- **Cloud Upload**: S3-compatible storage sync (AWS, MinIO, Wasabi)

### Dashboard
- **Timeline Editor**: Drag-seek scrubber with effect markers and caption tracks
- **Keyboard Shortcuts**: Space (play/pause), J/K/L (rewind/pause/forward), Arrows (±1s), Home/End
- **Live Preview**: Terminal text rendering, browser frame placeholder
- **Export Panel**: Format toggle, profile cards, effect checkboxes, watermark config, batch export, SSE progress
- **Auto-Process**: One-click AI caption and scene detection from the editor

### Auth & Cloud
- **Google OAuth 2.0**: Full login flow with JWT token generation
- **S3 Sync**: Upload exports to any S3-compatible storage via environment variables

## Architecture

```
showreel/
├── src/
│   ├── capture/          # Browser (CDP) & Terminal (PTY) engines
│   ├── render/           # Terminal text → PNG frame renderer
│   ├── process/          # Timeline, AI services, effects, click detection
│   ├── export/           # FFmpeg orchestration, parallel encoding, formats
│   ├── server/           # Axum API + auth + captions + frames + dashboard
│   ├── storage.rs        # S3-compatible cloud upload
│   ├── cli.rs            # Command definitions
│   ├── config.rs         # TOML configuration with profiles
│   └── error.rs          # Structured error types
├── dashboard/            # Vite + React + TypeScript editor
├── tests/               # 25+ integration tests
└── config/
    └── default.toml      # Default profiles and settings
```

## Configuration

Edit `~/.config/showreel/config.toml`:

```toml
[ai]
enabled = true
provider = "openai"
api_key = "sk-..."
model = "gpt-4o-mini"

[capture.browser]
viewport_width = 1920
viewport_height = 1080
fps = 30

[auth]
enabled = true
google_client_id = "your-client-id"
google_client_secret = "your-client-secret"
```

### Cloud Storage (S3-Compatible)

Set environment variables:

```bash
export SHOWREEL_S3_BUCKET="my-bucket"
export SHOWREEL_S3_REGION="us-east-1"
export SHOWREEL_S3_ACCESS_KEY="AKIA..."
export SHOWREEL_S3_SECRET_KEY="..."
export SHOWREEL_S3_ENDPOINT="https://s3.amazonaws.com"  # Optional (for MinIO, etc.)
```

## Requirements

- Rust 1.78+
- FFmpeg 5.0+ (for video export)
- Google Chrome / Chromium (for browser capture)
- OpenAI API key (optional, for AI features)
- System monospace font (DejaVu Sans Mono, Liberation Mono, or JetBrains Mono)

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/health` | Health check |
| GET | `/api/v1/captures` | List all captures |
| GET | `/api/v1/captures/:id` | Get capture metadata |
| GET | `/api/v1/captures/:id/timeline` | Get full timeline |
| POST | `/api/v1/captures/:id/process` | AI process (captions/scenes) |
| POST | `/api/v1/captures/:id/export` | Start export |
| GET | `/api/v1/captures/:id/frames` | List frames |
| GET | `/api/v1/captures/:id/frames/:name` | Serve frame image |
| POST | `/api/v1/captures/:id/captions/style` | Update caption styles |
| GET | `/api/v1/caption-styles` | Get style presets |
| GET | `/api/v1/export/progress` | SSE export progress |
| GET | `/api/v1/export/:id/status` | Export status |
| GET | `/api/v1/auth/google` | OAuth login |
| GET | `/api/v1/auth/callback` | OAuth callback |
| GET | `/api/v1/auth/me` | Current user |

## Keyboard Shortcuts (Dashboard Editor)

| Key | Action |
|-----|--------|
| Space | Play / Pause |
| J | Rewind 5s |
| K | Pause |
| L | Forward 5s |
| ← | Back 1s |
| → | Forward 1s |
| Home | Go to start |
| End | Go to end |

## License

MIT
