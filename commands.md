# Commands Reference — Showreel

> CLI commands, API endpoints, and dashboard shortcuts.

---

## CLI Commands

### `capture`
Record a browser or terminal session.

```bash
showreel capture <TARGET> [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--mode` | `-m` | `browser` (default) or `terminal` |
| `--output` | `-o` | Output file path (default: auto-generated in `~/.local/share/showreel/captures/`) |
| `--audio` | | Record microphone narration |
| `--duration` | | Capture duration in seconds (default: 30) |

**Examples:**
```bash
# Browser capture
showreel capture https://example.com --mode browser --duration 60

# Terminal capture
showreel capture --mode terminal --output ./demo.sr --audio
```

---

### `process`
Apply AI effects to a recorded session.

```bash
showreel process <FILE> [OPTIONS]
```

| Flag | Description |
|------|-------------|
| `--captions` | Generate AI captions |
| `--detect-scenes` | Auto-detect key moments for zoom highlights |

**Output:** Writes `<file>.processed.sr`

**Example:**
```bash
showreel process capture.sr --captions --detect-scenes
```

---

### `export`
Render timeline to MP4, GIF, or WebM.

```bash
showreel export <FILE> [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--format` | `-f` | `mp4` (default), `gif`, or `webm` |
| `--profile` | `-p` | Export profile: `twitter`, `github`, `producthunt`, `fullhd` |
| `--watermark` | | Watermark text overlay |
| `--gpu` | | Use GPU acceleration if available |
| `--with-audio` | | Include paired `.wav` audio track |

**Example:**
```bash
showreel export capture.processed.sr --format mp4 --profile twitter --gpu
```

---

### `dashboard`
Launch the web-based visual editor.

```bash
showreel dashboard [OPTIONS]
```

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--port` | `-p` | `8080` | HTTP port to bind |

**Example:**
```bash
showreel dashboard --port 8080
```

---

### `config`
Manage user configuration.

```bash
showreel config <ACTION>
```

| Action | Description |
|--------|-------------|
| `show` | Print current config as TOML |
| `init` | Write default config to `~/.config/showreel/config.toml` |

---

### `ci-capture`
Automated capture for CI/CD pipelines.

```bash
showreel ci-capture <URL> [OPTIONS]
```

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--mode` | `-m` | `browser` | Capture mode |
| `--profile` | `-p` | `producthunt` | Export profile |
| `--output` | `-o` | `/tmp` | Output directory |

---

### `gpu-benchmark`
Benchmark available GPU encoders.

```bash
showreel gpu-benchmark [--duration <SECONDS>]
```

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--duration` | `-d` | `5` | Benchmark duration in seconds |

---

### `audio-devices`
List available audio input devices.

```bash
showreel audio-devices
```

---

## Global Flags

| Flag | Short | Description |
|------|-------|-------------|
| `--config` | `-c` | Path to custom config file |
| `--help` | `-h` | Show help |
| `--version` | `-V` | Show version |

---

## REST API Endpoints

Base URL: `http://127.0.0.1:8080/api/v1`

### Health

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/health` | Server health & version |

### Captures

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/captures` | List all `.sr` captures with metadata |
| `GET` | `/captures/:id` | Get capture metadata JSON |
| `GET` | `/captures/:id/timeline` | Get full Timeline object |
| `POST` | `/captures/:id/process` | AI process (captions, scene detection) |
| `POST` | `/captures/:id/export` | Start async export job |

**`POST /captures/:id/process` body:**
```json
{
  "captions": true,
  "detect_scenes": true
}
```

**`POST /captures/:id/export` body:**
```json
{
  "format": "mp4",
  "profile": "twitter",
  "watermark": { "text": "Demo by Acme" },
  "cloud_upload": false,
  "use_gpu": false
}
```

### Frames

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/captures/:id/frames` | List frame files |
| `GET` | `/captures/:id/frames/:frame_name` | Serve frame PNG |

### Captions

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/caption-styles` | Get 5 preset styles |
| `POST` | `/captures/:id/captions/style` | Update caption style |
| `POST` | `/captures/:id/captions/:caption_id` | Edit caption text/timing |

### Export Progress

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/export/progress` | SSE stream of export progress |
| `GET` | `/export/:id/status` | Poll export status |

### Auth

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/auth/google` | Initiate Google OAuth login |
| `GET` | `/auth/callback` | OAuth callback (query: `?code=...`) |
| `GET` | `/auth/me` | Get current user info |

### Audio

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/audio/devices` | List audio input devices |
| `POST` | `/audio/capture` | Start audio recording |
| `POST` | `/audio/capture/:id/stop` | Stop audio recording |
| `GET` | `/audio/capture/:id/status` | Get audio capture status |

### Workspaces

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/workspaces` | List user workspaces |
| `POST` | `/workspaces` | Create workspace |
| `GET` | `/workspaces/:id` | Get workspace details |
| `GET` | `/workspaces/:id/members` | List workspace members |
| `GET` | `/workspaces/:id/captures` | List shared captures |
| `POST` | `/workspaces/:id/captures` | Share a capture |
| `GET` | `/workspaces/:id/libraries` | List shared libraries |
| `POST` | `/workspaces/:id/libraries` | Create library |

---

## Dashboard Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Space` | Play / Pause |
| `J` | Rewind 5s |
| `K` | Pause |
| `L` | Forward 5s |
| `←` | Back 1s |
| `→` | Forward 1s |
| `Home` | Go to start |
| `End` | Go to end |

---

## Capture File Format

- `.sr` files are JSON timelines
- Browser captures include a `manifest.json` with frame list and metadata
- Terminal captures include a `.cast` file (asciinema-compatible)
- Processed files use extension `.processed.sr`
- Audio tracks are stored as `.wav` alongside the capture
