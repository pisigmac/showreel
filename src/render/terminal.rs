use crate::error::{Result, ShowreelError};
use crate::process::timeline::TimelineEvent;
use image::{Rgba, RgbaImage};
use ab_glyph::{FontRef, PxScale, Glyph, point};
use ab_glyph::Font;
use std::path::PathBuf;

const CELL_WIDTH: u32 = 9;
const CELL_HEIGHT: u32 = 18;
const MARGIN: u32 = 8;
const BG_COLOR: Rgba<u8> = Rgba([10, 10, 11, 255]);
const FG_COLOR: Rgba<u8> = Rgba([245, 245, 245, 255]);

// ANSI 16-color palette
const ANSI_COLORS: [[u8; 4]; 16] = [
    [0, 0, 0, 255],         // Black
    [205, 49, 49, 255],     // Red
    [13, 188, 121, 255],    // Green
    [229, 229, 16, 255],    // Yellow
    [36, 114, 200, 255],    // Blue
    [188, 63, 188, 255],    // Magenta
    [17, 168, 205, 255],    // Cyan
    [229, 229, 229, 255],   // White
    [102, 102, 102, 255],   // Bright Black
    [241, 76, 76, 255],     // Bright Red
    [35, 209, 139, 255],    // Bright Green
    [245, 245, 67, 255],    // Bright Yellow
    [59, 142, 234, 255],    // Bright Blue
    [214, 112, 214, 255],   // Bright Magenta
    [41, 184, 219, 255],    // Bright Cyan
    [255, 255, 255, 255],   // Bright White
];

#[derive(Debug, Clone)]
struct Cell {
    ch: char,
    fg: Rgba<u8>,
    bg: Rgba<u8>,
    bold: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            ch: ' ',
            fg: FG_COLOR,
            bg: BG_COLOR,
            bold: false,
        }
    }
}

#[derive(Debug)]
struct Screen {
    rows: usize,
    cols: usize,
    cells: Vec<Vec<Cell>>,
    cursor_row: usize,
    cursor_col: usize,
    current_fg: Rgba<u8>,
    current_bg: Rgba<u8>,
    bold: bool,
}

impl Screen {
    fn new(rows: usize, cols: usize) -> Self {
        Screen {
            rows,
            cols,
            cells: vec![vec![Cell::default(); cols]; rows],
            cursor_row: 0,
            cursor_col: 0,
            current_fg: FG_COLOR,
            current_bg: BG_COLOR,
            bold: false,
        }
    }

    fn write(&mut self, ch: char) {
        if self.cursor_row >= self.rows {
            self.scroll_up();
            self.cursor_row = self.rows - 1;
        }
        if self.cursor_col < self.cols {
            self.cells[self.cursor_row][self.cursor_col] = Cell {
                ch,
                fg: self.current_fg,
                bg: self.current_bg,
                bold: self.bold,
            };
            self.cursor_col += 1;
        }
    }

    fn scroll_up(&mut self) {
        self.cells.remove(0);
        self.cells.push(vec![Cell::default(); self.cols]);
    }

    fn clear(&mut self) {
        self.cells = vec![vec![Cell::default(); self.cols]; self.rows];
        self.cursor_row = 0;
        self.cursor_col = 0;
    }

    fn clear_line(&mut self) {
        if self.cursor_row < self.rows {
            for col in 0..self.cols {
                self.cells[self.cursor_row][col] = Cell::default();
            }
        }
    }

    fn carriage_return(&mut self) {
        self.cursor_col = 0;
    }

    fn line_feed(&mut self) {
        self.cursor_row += 1;
        if self.cursor_row >= self.rows {
            self.scroll_up();
            self.cursor_row = self.rows - 1;
        }
    }

    fn move_cursor(&mut self, row: usize, col: usize) {
        self.cursor_row = row.min(self.rows.saturating_sub(1));
        self.cursor_col = col.min(self.cols.saturating_sub(1));
    }

    fn set_sgr(&mut self, params: &[u16]) {
        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => {
                    self.current_fg = FG_COLOR;
                    self.current_bg = BG_COLOR;
                    self.bold = false;
                }
                1 => self.bold = true,
                30..=37 => self.current_fg = Rgba(ANSI_COLORS[(params[i] - 30) as usize]),
                40..=47 => self.current_bg = Rgba(ANSI_COLORS[(params[i] - 40) as usize]),
                90..=97 => self.current_fg = Rgba(ANSI_COLORS[(params[i] - 90 + 8) as usize]),
                100..=107 => self.current_bg = Rgba(ANSI_COLORS[(params[i] - 100 + 8) as usize]),
                _ => {}
            }
            i += 1;
        }
    }
}

pub fn render_terminal_frames(
    events: &[TimelineEvent],
    rows: usize,
    cols: usize,
    fps: u32,
    output_dir: &PathBuf,
) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(output_dir).map_err(ShowreelError::Io)?;

    let mut screen = Screen::new(rows, cols);
    let mut frames = vec![];
    let mut last_frame_time = 0u64;
    let frame_interval = 1000 / fps as u64;

    // Find a system font
    let font_data = find_font().ok_or_else(|| {
        ShowreelError::Processing("No monospace font found for terminal rendering".to_string())
    })?;
    let font = FontRef::try_from_slice(&font_data)
        .map_err(|e| ShowreelError::Processing(format!("Font parse error: {}", e)))?;

    let mut event_idx = 0;
    let max_time = events.last().map(|e| e.timestamp_ms).unwrap_or(0);

    let mut t = 0u64;
    while t <= max_time {
        // Apply all events up to this time
        while event_idx < events.len() && events[event_idx].timestamp_ms <= t {
            apply_event(&mut screen, &events[event_idx]);
            event_idx += 1;
        }

        // Render frame
        if t >= last_frame_time + frame_interval || t == 0 {
            let frame_path = output_dir.join(format!("frame_{:08}.png", t));
            render_screen_to_image(&screen, &font, &frame_path)?;
            frames.push(frame_path);
            last_frame_time = t;
        }

        t += frame_interval;
    }

    Ok(frames)
}

fn apply_event(screen: &mut Screen, event: &TimelineEvent) {
    let data = event.data["data"].as_str().unwrap_or("");

    for ch in data.chars() {
        match ch {
            '\r' => screen.carriage_return(),
            '\n' => screen.line_feed(),
            '\x08' => {
                if screen.cursor_col > 0 {
                    screen.cursor_col -= 1;
                }
            }
            '' => {
                // Skip escape sequences (simplified - real vte parsing would be better)
                // For v1, we do basic parsing
            }
            '' => {} // Bell
            '' => screen.clear(), // Form feed
            _ => {
                if ch.is_control() {
                    // Skip other control characters
                } else {
                    screen.write(ch);
                }
            }
        }
    }
}

fn render_screen_to_image(
    screen: &Screen,
    font: &FontRef,
    path: &PathBuf,
) -> Result<()> {
    let width = (screen.cols as u32 * CELL_WIDTH) + (MARGIN * 2);
    let height = (screen.rows as u32 * CELL_HEIGHT) + (MARGIN * 2);

    let mut img = RgbaImage::from_pixel(width, height, BG_COLOR);
    let scale = PxScale::from(14.0);

    for row in 0..screen.rows {
        for col in 0..screen.cols {
            let cell = &screen.cells[row][col];
            let x = MARGIN + (col as u32 * CELL_WIDTH);
            let y = MARGIN + (row as u32 * CELL_HEIGHT);

            // Draw background
            for dy in 0..CELL_HEIGHT {
                for dx in 0..CELL_WIDTH {
                    let px = x + dx;
                    let py = y + dy;
                    if px < width && py < height {
                        img.put_pixel(px, py, cell.bg);
                    }
                }
            }

            // Draw character
            if cell.ch != ' ' {
                let glyph = font.glyph_id(cell.ch);
                let glyph = Glyph {
                    id: glyph,
                    scale,
                    position: point(x as f32 + 1.0, y as f32 + 14.0),
                };

                if let Some(outlined) = font.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, v| {
                        let px = (bounds.min.x as u32 + gx) as u32;
                        let py = (bounds.min.y as u32 + gy) as u32;
                        if px < width && py < height {
                            let alpha = (v * 255.0) as u8;
                            let existing = img.get_pixel(px, py);
                            let blended = blend_colors(existing, &cell.fg, alpha);
                            img.put_pixel(px, py, blended);
                        }
                    });
                }
            }
        }
    }

    img.save(path).map_err(|e| ShowreelError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
    Ok(())
}

fn blend_colors(bg: &Rgba<u8>, fg: &Rgba<u8>, alpha: u8) -> Rgba<u8> {
    let a = alpha as f32 / 255.0;
    let r = (fg.0[0] as f32 * a + bg.0[0] as f32 * (1.0 - a)) as u8;
    let g = (fg.0[1] as f32 * a + bg.0[1] as f32 * (1.0 - a)) as u8;
    let b = (fg.0[2] as f32 * a + bg.0[2] as f32 * (1.0 - a)) as u8;
    Rgba([r, g, b, 255])
}

fn find_font() -> Option<Vec<u8>> {
    let candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoMono-Regular.ttf",
        "/System/Library/Fonts/Menlo.ttc",
        "/System/Library/Fonts/Monaco.dfont",
        "/Library/Fonts/JetBrainsMono-Regular.ttf",
        "/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf",
    ];

    for path in &candidates {
        if let Ok(data) = std::fs::read(path) {
            return Some(data);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::timeline::TimelineEvent;
    use serde_json::json;

    #[test]
    fn test_screen_write() {
        let mut screen = Screen::new(24, 80);
        screen.write('H');
        screen.write('i');
        assert_eq!(screen.cells[0][0].ch, 'H');
        assert_eq!(screen.cells[0][1].ch, 'i');
        assert_eq!(screen.cursor_col, 2);
    }

    #[test]
    fn test_screen_newline() {
        let mut screen = Screen::new(24, 80);
        screen.write('A');
        screen.line_feed();
        screen.write('B');
        assert_eq!(screen.cells[1][0].ch, 'B');
    }

    #[test]
    fn test_render_frame() {
        let mut screen = Screen::new(2, 4);
        screen.write('T');
        screen.write('e');
        screen.write('s');
        screen.write('t');

        let font_data = find_font();
        if let Some(data) = font_data {
            let font = FontRef::try_from_slice(&data).unwrap();
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("test.png");
            render_screen_to_image(&screen, &font, &path).unwrap();
            assert!(path.exists());
        }
    }
}
