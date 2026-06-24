use axum::{response::Html, http::StatusCode};

const FALLBACK_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Showreel Dashboard</title>
    <style>
        body { background: #0a0a0b; color: #f5f5f5; font-family: Inter, system-ui, sans-serif; 
               display: flex; align-items: center; justify-content: center; height: 100vh; margin: 0; }
        .msg { text-align: center; }
        .msg h1 { font-size: 24px; margin-bottom: 12px; }
        .msg p { color: #a0a0a0; font-size: 14px; }
        .msg code { background: #1c1c1f; padding: 4px 8px; border-radius: 4px; font-size: 13px; }
    </style>
</head>
<body>
    <div class="msg">
        <h1>Showreel Dashboard</h1>
        <p>Build the dashboard first:</p>
        <code>cd dashboard && npm install && npm run build</code>
        <p style="margin-top: 16px; font-size: 12px; color: #6b6b6b;">
            Then restart the server to serve the built assets.
        </p>
    </div>
</body>
</html>"#;

pub async fn static_handler() -> Result<Html<String>, StatusCode> {
    // In production, serve built dashboard files from dashboard/dist
    // For development, this fallback reminds you to build the dashboard
    Ok(Html(FALLBACK_HTML.to_string()))
}
