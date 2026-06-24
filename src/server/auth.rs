use axum::{extract::{Query, State}, response::Redirect, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::server::routes::AppState;
use crate::config::AuthConfig;
use tracing::{info, error};

#[derive(Debug, Deserialize)]
pub struct AuthCallback {
    code: String,
    state: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    token: String,
    user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    id: String,
    email: String,
    name: String,
    picture: Option<String>,
}

pub async fn google_login(State(state): State<Arc<AppState>>) -> Result<Redirect, String> {
    let auth = &state.config.auth;
    if !auth.enabled {
        return Err("Auth not enabled".to_string());
    }

    let client_id = auth.google_client_id.as_ref()
        .ok_or("Google client ID not configured")?;
    let redirect_url = auth.redirect_url.as_ref()
        .ok_or("Redirect URL not configured")?;

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&access_type=offline",
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_url)
    );

    info!("Redirecting to Google OAuth");
    Ok(Redirect::temporary(&auth_url))
}

pub async fn google_callback(
    Query(params): Query<AuthCallback>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<AuthResponse>, String> {
    let auth = &state.config.auth;
    if !auth.enabled {
        return Err("Auth not enabled".to_string());
    }

    let client_id = auth.google_client_id.as_ref()
        .ok_or("Google client ID not configured")?;
    let client_secret = auth.google_client_secret.as_ref()
        .ok_or("Google client secret not configured")?;
    let redirect_url = auth.redirect_url.as_ref()
        .ok_or("Redirect URL not configured")?;

    // Exchange code for token
    let token_response = reqwest::Client::new()
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", params.code.as_str()),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("redirect_uri", redirect_url.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("Token exchange failed: {}", e))?;

    let token_data: serde_json::Value = token_response.json()
        .await
        .map_err(|e| format!("Token parse failed: {}", e))?;

    let access_token = token_data["access_token"]
        .as_str()
        .ok_or("No access token in response")?;

    // Get user info
    let user_response = reqwest::Client::new()
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .header("Authorization", format!("Bearer {}", access_token))
        .send()
        .await
        .map_err(|e| format!("User info failed: {}", e))?;

    let user_data: serde_json::Value = user_response.json()
        .await
        .map_err(|e| format!("User parse failed: {}", e))?;

    let user = UserInfo {
        id: user_data["id"].as_str().unwrap_or("").to_string(),
        email: user_data["email"].as_str().unwrap_or("").to_string(),
        name: user_data["name"].as_str().unwrap_or("").to_string(),
        picture: user_data["picture"].as_str().map(|s| s.to_string()),
    };

    // Generate JWT (simplified — use a proper JWT library in production)
    let jwt = format!("showreel_jwt_{}_{}", user.id, chrono::Utc::now().timestamp());

    info!("User authenticated: {}", user.email);

    Ok(Json(AuthResponse {
        token: jwt,
        user,
    }))
}

pub async fn auth_me(State(state): State<Arc<AppState>>) -> Result<Json<UserInfo>, String> {
    // In production, validate JWT from Authorization header
    // For now, return mock if auth is disabled
    if !state.config.auth.enabled {
        return Ok(Json(UserInfo {
            id: "local".to_string(),
            email: "local@showreel.dev".to_string(),
            name: "Local User".to_string(),
            picture: None,
        }));
    }
    Err("Not authenticated".to_string())
}
