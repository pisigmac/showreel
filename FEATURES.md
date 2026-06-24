# Feature Documentation — Showreel

## Capture Features

### Browser Capture
- Headless Chrome automation via CDP
- Configurable viewport (default 1920×1080, 2x device scale)
- Frame-rate control (default 30 FPS)
- Automatic frame sequence storage with manifest
- Support for authenticated sessions (Chrome user data dir)

### Terminal Capture
- Cross-platform PTY allocation
- Shell auto-detection from $SHELL
- Configurable terminal dimensions (rows/cols)
- Scrollback buffer capture
- Asciinema-compatible cast output

## Processing Features

### AI Scene Detection
- Analyzes terminal output / browser events
- Identifies 3-5 key moments per session
- Suggests zoom regions and highlight timing
- Configurable via AI provider (OpenAI, Anthropic, local)

### AI Caption Generation
- Chunk-based activity summarization
- Max 8 words per caption for readability
- Styled overlay positioning (bottom-center default)
- Font: Inter, 24px, white on dark background

### Effects
- **Zoom Pulse**: 1.02x scale on command execution (300ms)
- **Highlight**: 1.5x zoom on AI-detected key moments (2s duration)
- **Cursor Smooth**: Cubic interpolation for cursor path
- **Auto-trim**: Removes leading silence (>2s)

## Export Features

### Profiles
| Profile | Resolution | FPS | Format | Max Duration | Use Case |
|---------|-----------|-----|--------|-------------|----------|
| Twitter | 1200×675 | 30 | MP4 | 140s | Social media posts |
| GitHub | 800×400 | 10 | GIF | 30s | README embeds |
| ProductHunt | 1920×1080 | 30 | MP4 | 60s | Launch demos |
| FullHD | 1920×1080 | 60 | MP4 | None | High-quality archive |

### Technical
- H.264 encoding with CRF 23 (Twitter/FullHD)
- GIF palette optimization (128 colors, lanczos scale)
- VP9 WebM for transparency support
- Faststart moov atom for web streaming
- Concat demuxer for frame-sequence assembly

## Dashboard Features

### Editor
- Timeline scrubber with event markers
- Track-based clip organization
- Preview pane with playback controls
- Export settings sidebar

### Settings
- AI provider configuration
- FFmpeg path override
- Default export profile selection
- Capture dimension presets

## CLI Commands

```bash
showreel capture <target> --mode browser|terminal [--output path]
showreel process <file> [--captions] [--detect-scenes]
showreel export <file> --format mp4|gif|webm [--profile name]
showreel dashboard [--port 8080]
showreel config [show|init]
```
