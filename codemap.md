# Codemap — Showreel

> Navigate the codebase. Module hierarchy, key types, entry points, and file-level responsibilities.

---

## Module Hierarchy

```
showreel (lib)
├── cli
├── config
├── capture
│   ├── browser
│   └── terminal
├── render
│   └── terminal
├── process
│   ├── timeline
│   ├── ai
│   └── effects
├── export
│   ├── ffmpeg
│   ├── formats
│   └── parallel
├── server
│   ├── routes
│   ├── assets
│   ├── auth
│   ├── captions
│   ├── frames
│   ├── audio_api
│   └── workspaces
├── audio
├── ci_capture
├── db
├── storage
├── gpu
├── metrics
├── ratelimit
├── error
└── utils
```

---

## Entry Points

| File | Role |
|------|------|
| `src/main.rs` | Binary entry. Parses CLI, dispatches to command handlers, initializes tracing & metrics. |
| `src/lib.rs` | Library root. Declares all public modules. |
| `src/server/mod.rs` | HTTP server entry. Builds Axum router, binds to `127.0.0.1:{port}`. |
| `dashboard/src/main.tsx` | Dashboard entry. Mounts React app. |

---

## Core Types

### `Config` (`src/config.rs`)
Top-level application configuration, loaded from `~/.config/showreel/config.toml`.

```rust
pub struct Config {
    pub capture: CaptureConfig,
    pub export: ExportConfig,
    pub ai: AiConfig,
    pub server: ServerConfig,
    pub auth: AuthConfig,
}
```

Key nested types:
- `BrowserCaptureConfig` — viewport, fps, chrome path
- `TerminalCaptureConfig` — shell, rows/cols, scrollback
- `ExportProfile` — name, width, height, fps, codec args
- `AiConfig` — provider, api_key, model, endpoint

### `Timeline` (`src/process/timeline.rs`)
Central data model for all captures. Must be `Clone` (used across async boundaries).

```rust
pub struct Timeline {
    pub version: String,
    pub source_type: String,          // "browser" | "terminal"
    pub created_at: u64,
    pub metadata: HashMap<String, Value>,
    pub tracks: Vec<Track>,           // Video, Audio, Caption, Effect
    pub events: Vec<TimelineEvent>,
    pub captions: Vec<Caption>,
    pub effects: Vec<Effect>,
}
```

Key operations:
- `Timeline::load(path)` — reads `.sr` + manifest
- `Timeline::save(path)` — writes JSON
- `add_caption(start, end, text)` — append caption with default style
- `add_effect(type, start, end, params)` — append effect
- `duration_ms()` — max timestamp across tracks/events

### `Track`, `Clip`, `Effect` (`src/process/timeline.rs`)

```rust
pub enum TrackType { Video, Audio, Caption, Effect }

pub struct Clip {
    pub id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub source_ref: String,   // frame filename or media path
    pub transform: Option<Transform>,
}

pub struct Effect {
    pub id: String,
    pub effect_type: String,  // "zoom_pulse", "highlight", "cursor_smooth"
    pub start_ms: u64,
    pub end_ms: u64,
    pub params: HashMap<String, Value>,
}
```

### `AppState` (`src/server/routes.rs`)
Shared server state passed to all Axum handlers.

```rust
pub struct AppState {
    pub config: Config,
    pub progress_tx: broadcast::Sender<String>,  // SSE export progress
    pub db: Option<Database>,                     // PostgreSQL workspace DB
}
```

---

## File-by-File Breakdown

### CLI & Config

| File | Responsibility |
|------|----------------|
| `src/cli.rs` | clap parser. `Cli`, `Commands`, `CaptureMode`, `ExportFormat`, `ConfigAction` enums. Add new commands here. |
| `src/config.rs` | TOML serde for `Config`. Default profiles (twitter, github, producthunt, fullhd). `load_or_default()`, `init_default()`. |
| `src/main.rs` | Command dispatch match block. Wires CLI → library modules. Initializes tracing_subscriber + metrics. |

### Capture

| File | Responsibility |
|------|----------------|
| `src/capture/mod.rs` | Module declarations. |
| `src/capture/browser.rs` | CDP headless Chrome automation via `chromiumoxide`. Uses `chromiumoxide::handler::viewport::Viewport` for viewport config. Screenshots at configured FPS → PNG sequence + manifest. |
| `src/capture/terminal.rs` | PTY allocation via `portable-pty`. Spawns shell, records stdout with timestamps → asciinema `.cast` + manifest. |

### Render

| File | Responsibility |
|------|----------------|
| `src/render/mod.rs` | Module declarations. |
| `src/render/terminal.rs` | Rasterizes terminal text + ANSI colors to PNG frames using `ab_glyph` + `image` crate. Consumes `.cast` files for FFmpeg input. |

### Processing

| File | Responsibility |
|------|----------------|
| `src/process/mod.rs` | Module declarations. |
| `src/process/timeline.rs` | Core `Timeline` data model. Load/save, event conversion, track building from manifests. |
| `src/process/ai.rs` | OpenAI-compatible HTTP client. `detect_key_moments()` and `generate_captions()` mutate timeline in-place. |
| `src/process/effects.rs` | Effect application engine. `apply_default_effects()`, `detect_clicks_from_events()`. Zoom, highlight, cursor smooth, auto-trim. |

### Export

| File | Responsibility |
|------|----------------|
| `src/export/mod.rs` | Module declarations. |
| `src/export/ffmpeg.rs` | FFmpeg command builder & executor. `Exporter::run()`, `run_full()`, `run_with_audio()`. Handles filter complexes, concat demuxer, watermark drawtext. |
| `src/export/formats.rs` | Profile constraints and format-specific arg generation. |
| `src/export/parallel.rs` | Chunk-based parallel encoding with worker pool. Final concat in copy mode. |

### Server

| File | Responsibility |
|------|----------------|
| `src/server/mod.rs` | Axum router assembly. CORS, tracing, rate-limit layers. Mounts all routes + static fallback. |
| `src/server/routes.rs` | Core REST handlers: health, captures CRUD, timeline, process, export, progress SSE. Contains `AppState` with `db: Option<Database>`. `export_progress` returns `Sse<impl Stream<Item = Result<Event, Infallible>>>`. |
| `src/server/assets.rs` | Static file serving for built dashboard assets (`dashboard/dist`). |
| `src/server/auth.rs` | Google OAuth 2.0 flow: login redirect, token exchange, userinfo, JWT generation. |
| `src/server/captions.rs` | Caption style presets API + individual caption editing. |
| `src/server/frames.rs` | Browser frame listing and PNG serving from capture directories. |
| `src/server/audio_api.rs` | Audio capture control endpoints: start, stop, status, device list. |
| `src/server/workspaces.rs` | Workspace CRUD, member listing, capture sharing, shared libraries. Requires `db` in AppState. |

### Infrastructure

| File | Responsibility |
|------|----------------|
| `src/audio.rs` | Microphone capture via `cpal`. `AudioCapture` struct with `start()`, `save_wav()`. `list_audio_devices()`. |
| `src/ci_capture.rs` | Automated CI pipeline capture: headless browser → process → export in one shot. |
| `src/db.rs` | PostgreSQL/sqlx workspace schema. `Workspace`, `WorkspaceMember`, `SharedCapture`, `SharedLibrary` CRUD. |
| `src/storage.rs` | S3-compatible upload (`upload_to_cloud()`). Supports AWS, MinIO, Wasabi via endpoint override. |
| `src/gpu.rs` | GPU encoder detection (NVENC, VideoToolbox, VAAPI, AMF) + benchmark harness. Operates on `tokio::process::Command`. |
| `src/metrics.rs` | Prometheus metrics server on port 9090. |
| `src/ratelimit.rs` | `tower_governor`-based rate limiting. Uses `GovernorConfigBuilder` + `NoOpMiddleware`. Tiers: generous (100/200), standard (30/60), strict (5/10) per second/minute. |
| `src/error.rs` | `ShowreelError` enum + `Result<T>` alias. Structured errors for IO, serialization, processing, export, AI. |
| `src/utils.rs` | Shared helpers: `default_data_dir()`, `timestamp_ms()`, etc. |

### Dashboard (Frontend)

| File | Responsibility |
|------|----------------|
| `dashboard/src/main.tsx` | React app mount point. |
| `dashboard/src/App.tsx` | Root router/layout. |
| `dashboard/src/pages/Dashboard.tsx` | Capture list view. |
| `dashboard/src/pages/Editor.tsx` | Timeline editor: scrubber, preview, effect markers, caption tracks. |
| `dashboard/src/pages/Settings.tsx` | AI provider, FFmpeg path, default profile config. |
| `dashboard/src/components/Timeline.tsx` | Drag-seek scrubber with clip/event overlays. |
| `dashboard/src/components/Preview.tsx` | Playback preview (terminal text render or browser frame). |
| `dashboard/src/components/ExportPanel.tsx` | Format toggle, profile cards, effect checkboxes, watermark config, batch export, SSE progress. |
| `dashboard/src/components/Layout.tsx` | Shell layout (sidebar + main area). |
| `dashboard/src/components/Navigation.tsx` | Top/nav bar. |

---

## Data Flow Diagram

```
[src/capture/browser.rs]  or  [src/capture/terminal.rs]
            │
            ▼
    .sr file + manifest.json
            │
            ▼
    [src/process/timeline.rs]  Timeline::load()
            │
            ▼
    ┌─────────────────────────────────────┐
    │  [src/process/ai.rs]                │
    │  - detect_key_moments()             │
    │  - generate_captions()              │
    │                                     │
    │  [src/process/effects.rs]           │
    │  - apply_default_effects()          │
    │  - detect_clicks_from_events()      │
    └─────────────────────────────────────┘
            │
            ▼
    .processed.sr  (enhanced timeline)
            │
            ▼
    [src/export/ffmpeg.rs]  +  [src/export/parallel.rs]
            │
            ▼
    MP4 / GIF / WebM
```

---

## Key Dependencies

| Crate / Package | Used For |
|-----------------|----------|
| `tokio` | Async runtime |
| `axum` | HTTP server |
| `clap` | CLI parsing |
| `serde` / `serde_json` / `toml` | Serialization |
| `chromiumoxide` | Chrome DevTools Protocol |
| `portable-pty` | Cross-platform PTY |
| `ab_glyph` + `image` | Terminal text → PNG rasterization |
| `reqwest` | HTTP client (AI API, OAuth) |
| `sqlx` | PostgreSQL async ORM |
| `cpal` | Microphone audio capture |
| `tower-http` | CORS, tracing middleware |
| `tower_governor` | Rate limiting (Axum middleware) |
| `governor` | Rate limiting core |
| `prometheus` | Metrics exposition |
| `tokio-stream` | Async streams (SSE progress, with `sync` feature) |
| React + Vite + TypeScript | Dashboard UI |

---

## Adding New Features — Where to Edit

| Task | Files |
|------|-------|
| New CLI subcommand | `src/cli.rs` → `src/main.rs` dispatch |
| New export profile | `config/default.toml` + `src/config.rs` defaults |
| New AI provider | `src/process/ai.rs` (follow OpenAI-compatible pattern) |
| New video effect | `src/process/effects.rs` + `src/process/timeline.rs` `Effect` |
| New REST endpoint | `src/server/routes.rs` or new file → `src/server/mod.rs` route mount |
| New dashboard page | `dashboard/src/pages/` → `dashboard/src/App.tsx` router |
| New dashboard component | `dashboard/src/components/` |
| DB schema change | `migrations/` + `src/db.rs` |
| New shell completion | `completions/showreel.bash`, `.fish`, `_showreel` |
