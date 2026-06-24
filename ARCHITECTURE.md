# Showreel Architecture

## System Overview

Showreel is a Rust-native CLI tool with an embedded web dashboard. It captures browser and terminal sessions, processes them with AI-assisted editing, and exports to multiple video formats via FFmpeg.

## Core Components

### 1. Capture Layer

**Browser Capture (`src/capture/browser.rs`)**
- Uses `chromiumoxide` (Chrome DevTools Protocol) for headless browser automation
- Captures screenshot sequences at configurable FPS
- Stores frames as PNGs with a JSON manifest
- Supports custom viewport, device scale factor, and user data directories

**Terminal Capture (`src/capture/terminal.rs`)**
- Uses `portable-pty` for cross-platform pseudo-terminal allocation
- Spawns configurable shell (bash, zsh, fish)
- Records output events with millisecond timestamps
- Generates asciinema-compatible cast files for terminal exports

### 2. Processing Layer

**Timeline (`src/process/timeline.rs`)**
- Unified timeline abstraction for all capture types
- Tracks: Video, Audio, Caption, Effect
- Events: timestamped occurrences with metadata
- Clips: time-range references to source media
- Effects: zoom, highlight, cursor smoothing

**AI Services (`src/process/ai.rs`)**
- OpenAI-compatible API client (configurable endpoint)
- Scene detection: analyzes event context to identify key moments
- Caption generation: summarizes activity into concise overlay text
- Extensible for local LLM support (Ollama, etc.)

**Effects Engine (`src/process/effects.rs`)**
- Zoom pulse on command execution
- Highlight boxes for key moments (AI-detected)
- Cursor path smoothing with cubic interpolation
- Auto-trim leading silence

### 3. Export Layer

**FFmpeg Orchestrator (`src/export/ffmpeg.rs`)**
- Dynamic command construction based on timeline + profile
- Concat demuxer for browser frame sequences
- Filter complex for zoom and scale effects
- Format-specific encoding: H.264 (MP4), palette-optimized GIF, VP9 (WebM)

**Format Specifications (`src/export/formats.rs`)**
- Platform constraints: resolution, FPS, codec, duration limits
- Extensible profile system via TOML config

### 4. Server Layer

**Dashboard API (`src/server/`)**
- Axum-based HTTP server
- REST endpoints: captures list, timeline fetch, health check
- CORS enabled for local development
- Static file serving for built dashboard assets

### 5. Configuration

**Config System (`src/config.rs`)**
- TOML-based with layered defaults
- Profiles: Twitter, GitHub, Product Hunt, Full HD
- AI provider credentials (optional)
- FFmpeg path auto-detection

## Data Flow

```
Capture (Browser/Terminal)
    ↓
.sr file + manifest.json
    ↓
Process (AI captions, effects, timeline)
    ↓
.processed.sr (enhanced timeline)
    ↓
Export (FFmpeg pipeline)
    ↓
MP4/GIF/WebM
```

## Security Considerations

- API keys stored in user config directory (`~/.config/showreel/`)
- Browser capture runs in isolated Chrome profile
- Terminal capture inherits user shell environment (documented risk)
- Dashboard binds to localhost only (127.0.0.1)

## Future Extensions

- Cloud sync with Google OAuth
- Team workspace with shared capture libraries
- Real-time browser streaming (WebRTC)
- Custom effect plugins (WASM runtime)
- CI/CD integration for automated release demos
