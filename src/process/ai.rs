use crate::config::Config;
use crate::error::{Result, ShowreelError};
use crate::process::timeline::Timeline;
use serde_json::json;
use tracing::{info, debug};

pub async fn detect_key_moments(timeline: &mut Timeline, config: &Config) -> Result<()> {
    if !config.ai.enabled {
        info!("AI disabled, skipping scene detection");
        return Ok(());
    }

    info!("Detecting key moments via AI...");

    // Build context from events
    let context: Vec<String> = timeline.events.iter()
        .filter(|e| e.event_type == "output" || e.event_type == "command")
        .map(|e| e.data["data"].as_str().unwrap_or("").to_string())
        .take(50)
        .collect();

    let prompt = format!(
        "Analyze this terminal/browser session and identify 3-5 key moments that should be highlighted in a demo video.         Return ONLY a JSON array of objects with 'timestamp_hint' (approximate ms from start), 'reason' (why this moment matters), and 'suggested_zoom' (true/false).

Session context:
{}",
        context.join("
")
    );

    let response = call_ai(&prompt, config).await?;
    debug!("AI scene detection response: {}", response);

    // Parse response and add zoom effects
    if let Ok(scenes) = serde_json::from_str::<Vec<serde_json::Value>>(&response) {
        for scene in scenes {
            if let Some(hint) = scene["timestamp_hint"].as_u64() {
                let reason = scene["reason"].as_str().unwrap_or("Key moment");
                let zoom = scene["suggested_zoom"].as_bool().unwrap_or(false);

                let mut params = std::collections::HashMap::new();
                params.insert("reason".to_string(), json!(reason));
                if zoom {
                    params.insert("scale".to_string(), json!(1.5));
                    params.insert("center_x".to_string(), json!(0.5));
                    params.insert("center_y".to_string(), json!(0.5));
                }

                timeline.add_effect("highlight", hint.saturating_sub(500), hint + 2000, params);
            }
        }
    }

    Ok(())
}

pub async fn generate_captions(timeline: &mut Timeline, config: &Config) -> Result<()> {
    if !config.ai.enabled {
        return Ok(());
    }

    info!("Generating AI captions...");

    let chunks: Vec<(u64, u64, String)> = timeline.events.chunks(20)
        .enumerate()
        .map(|(i, chunk)| {
            let start = chunk.first().map(|e| e.timestamp_ms).unwrap_or(0);
            let end = chunk.last().map(|e| e.timestamp_ms).unwrap_or(start);
            let text = chunk.iter()
                .filter_map(|e| e.data["data"].as_str())
                .collect::<Vec<_>>()
                .join(" ");
            (start, end, text)
        })
        .collect();

    for (start, end, text) in chunks {
        if text.trim().is_empty() {
            continue;
        }

        let prompt = format!(
            "Summarize this terminal/browser activity into a single concise caption (max 8 words) suitable for a product demo.

Activity:
{}",
            text.chars().take(500).collect::<String>()
        );

        let caption_text = call_ai(&prompt, config).await?;
        let clean_caption = caption_text.trim().trim_matches('"').to_string();

        if !clean_caption.is_empty() && clean_caption.len() < 100 {
            timeline.add_caption(start, end, &clean_caption);
        }
    }

    Ok(())
}

async fn call_ai(prompt: &str, config: &Config) -> Result<String> {
    let client = reqwest::Client::new();

    let api_key = config.ai.api_key.as_ref()
        .ok_or_else(|| ShowreelError::AiService("AI API key not configured".to_string()))?;

    let endpoint = config.ai.api_endpoint.as_ref()
        .ok_or_else(|| ShowreelError::AiService("AI endpoint not configured".to_string()))?;

    let body = json!({
        "model": config.ai.model,
        "messages": [
            {"role": "system", "content": "You are a technical demo video editor. Be concise."},
            {"role": "user", "content": prompt}
        ],
        "max_tokens": config.ai.max_tokens,
        "temperature": config.ai.temperature,
    });

    let resp = client.post(endpoint)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| ShowreelError::AiService(e.to_string()))?;

    let status = resp.status();
    let json_resp: serde_json::Value = resp.json()
        .await
        .map_err(|e| ShowreelError::AiService(e.to_string()))?;

    if !status.is_success() {
        return Err(ShowreelError::AiService(
            format!("AI API error {}: {}", status, json_resp)
        ));
    }

    let content = json_resp["choices"][0]["message"]["content"].as_str()
        .ok_or_else(|| ShowreelError::AiService("Invalid AI response format".to_string()))?;

    Ok(content.to_string())
}
