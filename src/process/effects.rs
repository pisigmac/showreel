use crate::config::Config;
use crate::process::timeline::Timeline;
use serde_json::json;
use std::collections::HashMap;

pub fn apply_default_effects(timeline: &mut Timeline, _config: &Config) {
    // Auto-trim leading silence (first 2 seconds if no events)
    if let Some(first_event) = timeline.events.first() {
        if first_event.timestamp_ms > 2000 {
            // Add a skip effect or trim — handled at export time
        }
    }

    // Collect effects to add first, then apply them
    let mut effects_to_add: Vec<(&str, u64, u64, HashMap<String, serde_json::Value>)> = vec![];

    // Add subtle zoom on command executions
    for event in &timeline.events {
        if event.event_type == "command" || event.event_type == "input" {
            let mut params = HashMap::new();
            params.insert("scale".to_string(), json!(1.02));
            params.insert("duration_ms".to_string(), json!(300));
            effects_to_add.push((
                "zoom_pulse",
                event.timestamp_ms,
                event.timestamp_ms + 300,
                params
            ));
        }
    }

    // Mouse click visualization
    for event in &timeline.events {
        if event.event_type == "mouse_click" || event.event_type == "click" {
            let mut params = HashMap::new();
            params.insert("x".to_string(), event.data["x"].clone());
            params.insert("y".to_string(), event.data["y"].clone());
            params.insert("radius".to_string(), json!(20));
            params.insert("color".to_string(), json!("#00d4aa"));
            params.insert("duration_ms".to_string(), json!(500));
            effects_to_add.push((
                "mouse_click",
                event.timestamp_ms,
                event.timestamp_ms + 500,
                params
            ));
        }
    }

    // Smooth cursor: add interpolation hints for export
    let mut cursor_events: Vec<(u64, f64, f64)> = vec![];
    for event in &timeline.events {
        if event.event_type == "cursor_move" || event.event_type == "mouse_move" {
            if let (Some(x), Some(y)) = (
                event.data["x"].as_f64(),
                event.data["y"].as_f64()
            ) {
                cursor_events.push((event.timestamp_ms, x, y));
            }
        }
    }

    if !cursor_events.is_empty() {
        let mut params = HashMap::new();
        params.insert("interpolation".to_string(), json!("cubic"));
        params.insert("points".to_string(), json!(cursor_events));
        effects_to_add.push(("cursor_smooth", 0, timeline.duration_ms(), params));
    }

    // Apply all collected effects
    for (effect_type, start, end, params) in effects_to_add {
        timeline.add_effect(effect_type, start, end, params);
    }
}

pub fn detect_clicks_from_events(timeline: &mut Timeline) {
    // Infer clicks from rapid cursor stops or explicit click events
    let mut prev_pos: Option<(f64, f64)> = None;
    let mut prev_time: u64 = 0;
    let mut effects_to_add: Vec<(&str, u64, u64, HashMap<String, serde_json::Value>)> = vec![];

    for event in &timeline.events {
        if event.event_type == "cursor_move" || event.event_type == "mouse_move" {
            if let (Some(x), Some(y)) = (event.data["x"].as_f64(), event.data["y"].as_f64()) {
                if let Some((px, py)) = prev_pos {
                    let dist = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
                    let time_delta = event.timestamp_ms - prev_time;

                    // If cursor barely moved and time passed, likely a click
                    if dist < 5.0 && time_delta > 100 && time_delta < 1000 {
                        let mut params = HashMap::new();
                        params.insert("x".to_string(), json!(x));
                        params.insert("y".to_string(), json!(y));
                        params.insert("inferred".to_string(), json!(true));
                        params.insert("radius".to_string(), json!(15));
                        params.insert("color".to_string(), json!("#ff6b6b"));
                        params.insert("duration_ms".to_string(), json!(400));
                        effects_to_add.push((
                            "mouse_click_inferred",
                            event.timestamp_ms,
                            event.timestamp_ms + 400,
                            params
                        ));
                    }
                }
                prev_pos = Some((x, y));
                prev_time = event.timestamp_ms;
            }
        }
    }

    for (effect_type, start, end, params) in effects_to_add {
        timeline.add_effect(effect_type, start, end, params);
    }
}
