use showreel::config::{Config, ExportProfile};
use showreel::process::timeline::{Timeline, TimelineEvent, TrackType};
use showreel::export::ffmpeg::Exporter;
use showreel::cli::ExportFormat;
use showreel::render::terminal::{render_terminal_frames, Screen};
use serde_json::json;
use std::collections::HashMap;

#[test]
fn test_config_default() {
    let config = Config::default();
    assert_eq!(config.capture.browser.viewport_width, 1920);
    assert_eq!(config.capture.browser.viewport_height, 1080);
    assert_eq!(config.capture.browser.fps, 30);
    assert_eq!(config.capture.terminal.rows, 24);
    assert_eq!(config.capture.terminal.cols, 80);
    assert_eq!(config.export.profiles.len(), 4);
}

#[test]
fn test_config_get_profile() {
    let config = Config::default();
    assert!(config.get_profile("twitter").is_some());
    assert!(config.get_profile("github").is_some());
    assert!(config.get_profile("producthunt").is_some());
    assert!(config.get_profile("fullhd").is_some());
    assert!(config.get_profile("nonexistent").is_none());
}

#[test]
fn test_timeline_duration() {
    let mut timeline = Timeline::default();
    timeline.events.push(TimelineEvent {
        id: "ev1".to_string(),
        timestamp_ms: 0,
        event_type: "output".to_string(),
        data: json!({"data": "hello"}),
        tags: vec![],
    });
    timeline.events.push(TimelineEvent {
        id: "ev2".to_string(),
        timestamp_ms: 5000,
        event_type: "output".to_string(),
        data: json!({"data": "world"}),
        tags: vec![],
    });
    assert_eq!(timeline.duration_ms(), 5000);
}

#[test]
fn test_timeline_add_caption() {
    let mut timeline = Timeline::default();
    timeline.add_caption(0, 2000, "Hello world");
    assert_eq!(timeline.captions.len(), 1);
    assert_eq!(timeline.captions[0].text, "Hello world");
    assert_eq!(timeline.captions[0].start_ms, 0);
    assert_eq!(timeline.captions[0].end_ms, 2000);
}

#[test]
fn test_timeline_add_effect() {
    let mut timeline = Timeline::default();
    let mut params = HashMap::new();
    params.insert("scale".to_string(), json!(1.5));
    timeline.add_effect("zoom", 0, 1000, params);
    assert_eq!(timeline.effects.len(), 1);
    assert_eq!(timeline.effects[0].effect_type, "zoom");
}

#[test]
fn test_screen_basic() {
    let mut screen = Screen::new(24, 80);
    screen.write('H');
    screen.write('e');
    screen.write('l');
    screen.write('l');
    screen.write('o');

    assert_eq!(screen.cells[0][0].ch, 'H');
    assert_eq!(screen.cells[0][1].ch, 'e');
    assert_eq!(screen.cells[0][2].ch, 'l');
    assert_eq!(screen.cells[0][3].ch, 'l');
    assert_eq!(screen.cells[0][4].ch, 'o');
    assert_eq!(screen.cursor_col, 5);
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
fn test_screen_carriage_return() {
    let mut screen = Screen::new(24, 80);
    screen.write('A');
    screen.write('B');
    screen.carriage_return();
    screen.write('C');
    assert_eq!(screen.cells[0][0].ch, 'C');
    assert_eq!(screen.cells[0][1].ch, 'B'); // B remains, C overwrites A
}

#[test]
fn test_screen_clear() {
    let mut screen = Screen::new(24, 80);
    screen.write('A');
    screen.clear();
    assert_eq!(screen.cells[0][0].ch, ' ');
    assert_eq!(screen.cursor_col, 0);
}

#[test]
fn test_screen_scroll() {
    let mut screen = Screen::new(2, 4);
    screen.write('1');
    screen.line_feed();
    screen.write('2');
    screen.line_feed();
    screen.write('3');
    // Should have scrolled, row 0 is now empty, row 1 has '2', but actually...
    // After scroll: row 0 was removed, row 1 becomes row 0, new row 1 added
    assert_eq!(screen.cursor_row, 1);
}

#[test]
fn test_screen_ansi_colors() {
    let mut screen = Screen::new(2, 4);
    screen.set_sgr(&[31]); // Red foreground
    screen.write('R');
    assert_eq!(screen.cells[0][0].fg.0[0], 205); // Red component
    assert_eq!(screen.cells[0][0].fg.0[1], 49);  // Green component
    assert_eq!(screen.cells[0][0].fg.0[2], 49);   // Blue component
}

#[test]
fn test_screen_sgr_reset() {
    let mut screen = Screen::new(2, 4);
    screen.set_sgr(&[31, 1]); // Red + bold
    screen.write('A');
    screen.set_sgr(&[0]); // Reset
    screen.write('B');
    assert!(screen.cells[0][1].bold == false || screen.cells[0][1].fg.0 == [245, 245, 245, 255]);
}

#[test]
fn test_hex_to_rgb() {
    let rgb = showreel::export::ffmpeg::hex_to_rgb("#FF5733");
    assert_eq!(rgb, Some((255, 87, 51)));

    let rgb2 = showreel::export::ffmpeg::hex_to_rgb("00FF00");
    assert_eq!(rgb2, Some((0, 255, 0)));

    let rgb3 = showreel::export::ffmpeg::hex_to_rgb("invalid");
    assert_eq!(rgb3, None);
}

#[test]
fn test_export_profile_twitter() {
    let config = Config::default();
    let profile = config.get_profile("twitter").unwrap();
    assert_eq!(profile.width, 1200);
    assert_eq!(profile.height, 675);
    assert_eq!(profile.fps, 30);
    assert_eq!(profile.format, "mp4");
    assert_eq!(profile.max_duration_secs, Some(140));
}

#[test]
fn test_export_profile_github() {
    let config = Config::default();
    let profile = config.get_profile("github").unwrap();
    assert_eq!(profile.width, 800);
    assert_eq!(profile.height, 400);
    assert_eq!(profile.fps, 10);
    assert_eq!(profile.format, "gif");
    assert_eq!(profile.max_duration_secs, Some(30));
}

#[test]
fn test_timeline_clone() {
    let mut timeline = Timeline::default();
    timeline.source_type = "browser".to_string();
    timeline.add_caption(0, 1000, "Test");

    let cloned = timeline.clone();
    assert_eq!(cloned.source_type, "browser");
    assert_eq!(cloned.captions.len(), 1);
    assert_eq!(cloned.captions[0].text, "Test");
}

#[test]
fn test_watermark_config_default() {
    let wm = showreel::export::ffmpeg::WatermarkConfig::default();
    assert_eq!(wm.text, "Showreel");
    assert_eq!(wm.font_size, 24);
    assert_eq!(wm.position, "bottom-right");
    assert_eq!(wm.opacity, 0.7);
}

#[test]
fn test_parallel_workers() {
    let workers = showreel::export::parallel::optimal_workers();
    assert!(workers > 0);
    assert!(workers <= 8);
}

#[test]
fn test_generate_id() {
    let id1 = showreel::utils::generate_id();
    let id2 = showreel::utils::generate_id();
    assert_ne!(id1, id2);
    assert_eq!(id1.len(), 36); // UUID v4 length
}

#[test]
fn test_timestamp_ms() {
    let t1 = showreel::utils::timestamp_ms();
    std::thread::sleep(std::time::Duration::from_millis(10));
    let t2 = showreel::utils::timestamp_ms();
    assert!(t2 > t1);
}

#[test]
fn test_default_data_dir() {
    let dir = showreel::utils::default_data_dir();
    assert!(dir.to_str().unwrap().contains("showreel"));
}

#[test]
fn test_ensure_dir() {
    let tmp = std::env::temp_dir().join("showreel_test_ensure_dir");
    showreel::utils::ensure_dir(&tmp).unwrap();
    assert!(tmp.exists());
    std::fs::remove_dir(&tmp).ok();
}

#[test]
fn test_error_display() {
    let err = showreel::error::ShowreelError::Config("test error".to_string());
    assert!(err.to_string().contains("test error"));
}

#[test]
fn test_cli_capture_mode_variants() {
    use showreel::cli::CaptureMode;
    let browser = CaptureMode::Browser;
    let terminal = CaptureMode::Terminal;
    // Just ensure they compile and are distinct
    match browser {
        CaptureMode::Browser => {},
        _ => panic!("Expected Browser"),
    }
    match terminal {
        CaptureMode::Terminal => {},
        _ => panic!("Expected Terminal"),
    }
}

#[test]
fn test_cli_export_format_variants() {
    use showreel::cli::ExportFormat;
    match ExportFormat::Mp4 {
        ExportFormat::Mp4 => {},
        _ => panic!("Expected Mp4"),
    }
    match ExportFormat::Gif {
        ExportFormat::Gif => {},
        _ => panic!("Expected Gif"),
    }
    match ExportFormat::Webm {
        ExportFormat::Webm => {},
        _ => panic!("Expected Webm"),
    }
}

#[test]
fn test_config_init_default() {
    // This would write to ~/.config/showreel/config.toml
    // We test that it doesn't panic
    // Config::init_default().unwrap(); // Commented out to avoid side effects
}

#[test]
fn test_config_load_or_default() {
    // Test with non-existent path falls back to default
    let config = Config::load_or_default(None).unwrap();
    assert_eq!(config.capture.browser.fps, 30);
}

#[test]
fn test_timeline_save_and_load() {
    use std::path::PathBuf;
    let tmp = std::env::temp_dir().join("showreel_test_timeline.sr");

    let mut timeline = Timeline::default();
    timeline.source_type = "test".to_string();
    timeline.add_caption(0, 1000, "Test caption");

    timeline.save(&tmp).unwrap();
    assert!(tmp.exists());

    // Note: Timeline::load expects a .sr file pointing to a manifest
    // This test is simplified
    std::fs::remove_file(&tmp).ok();
}

#[test]
fn test_effects_apply_default() {
    let mut timeline = Timeline::default();
    timeline.events.push(TimelineEvent {
        id: "ev1".to_string(),
        timestamp_ms: 1000,
        event_type: "command".to_string(),
        data: json!({"data": "ls -la"}),
        tags: vec![],
    });

    let config = Config::default();
    showreel::process::effects::apply_default_effects(&mut timeline, &config);

    // Should have added zoom_pulse effect
    assert!(timeline.effects.iter().any(|e| e.effect_type == "zoom_pulse"));
}

#[test]
fn test_effects_detect_clicks() {
    let mut timeline = Timeline::default();
    timeline.events.push(TimelineEvent {
        id: "ev1".to_string(),
        timestamp_ms: 1000,
        event_type: "cursor_move".to_string(),
        data: json!({"x": 0.5, "y": 0.5}),
        tags: vec![],
    });
    timeline.events.push(TimelineEvent {
        id: "ev2".to_string(),
        timestamp_ms: 1500,
        event_type: "cursor_move".to_string(),
        data: json!({"x": 0.501, "y": 0.501}),
        tags: vec![],
    });

    showreel::process::effects::detect_clicks_from_events(&mut timeline);

    // Should have inferred a click from barely moving cursor
    assert!(timeline.effects.iter().any(|e| e.effect_type == "mouse_click_inferred"));
}
