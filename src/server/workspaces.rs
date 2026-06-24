use axum::{Json, extract::{Path, State}, http::StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;
use tracing::{info, error};
use crate::server::routes::AppState;
use crate::db::{Workspace, WorkspaceMember, SharedCapture, SharedLibrary};

#[derive(serde::Deserialize)]
pub struct CreateWorkspaceRequest {
    name: String,
    slug: String,
}

pub async fn create_workspace(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateWorkspaceRequest>,
) -> Result<Json<Value>, StatusCode> {
    // In production, extract user_id from JWT
    let user_id = "local_user".to_string();

    if let Some(ref db) = state.db {
        let workspace = db.create_workspace(&req.name, &req.slug, &user_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({
            "success": true,
            "workspace": workspace,
        })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

pub async fn list_workspaces(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let user_id = "local_user".to_string();

    if let Some(ref db) = state.db {
        let workspaces = db.list_user_workspaces(&user_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({ "workspaces": workspaces })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

pub async fn get_workspace(
    Path(id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(ref db) = state.db {
        let workspace = db.get_workspace(id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;

        Ok(Json(json!({ "workspace": workspace })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

pub async fn list_workspace_members(
    Path(id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(ref db) = state.db {
        let members = db.list_workspace_members(id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({ "members": members })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

#[derive(serde::Deserialize)]
pub struct ShareCaptureRequest {
    capture_id: String,
    name: String,
    source_type: String,
    duration_ms: i64,
    tags: Vec<String>,
    metadata: Option<Value>,
}

pub async fn share_capture(
    Path(workspace_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<ShareCaptureRequest>,
) -> Result<Json<Value>, StatusCode> {
    let user_id = "local_user".to_string();

    if let Some(ref db) = state.db {
        let capture = db.share_capture(
            workspace_id,
            &req.capture_id,
            &req.name,
            &req.source_type,
            req.duration_ms,
            &user_id,
            req.tags,
            req.metadata.unwrap_or(json!({})),
        )
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({
            "success": true,
            "capture": capture,
        })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

pub async fn list_workspace_captures(
    Path(workspace_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(ref db) = state.db {
        let captures = db.list_workspace_captures(workspace_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({ "captures": captures })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

#[derive(serde::Deserialize)]
pub struct CreateLibraryRequest {
    name: String,
    description: Option<String>,
}

pub async fn create_library(
    Path(workspace_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateLibraryRequest>,
) -> Result<Json<Value>, StatusCode> {
    let user_id = "local_user".to_string();

    if let Some(ref db) = state.db {
        let library = db.create_library(workspace_id, &req.name, req.description.as_deref(), &user_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({
            "success": true,
            "library": library,
        })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

pub async fn list_workspace_libraries(
    Path(workspace_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(ref db) = state.db {
        let libraries = db.list_workspace_libraries(workspace_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({ "libraries": libraries })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}
