use crate::error::{Result, ShowreelError};
use crate::config::Config;
use sqlx::{PgPool, postgres::PgPoolOptions};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use tracing::{info, error};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Workspace {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub owner_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub plan: String, // free, pro, enterprise
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkspaceMember {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub user_id: String,
    pub role: String, // owner, admin, editor, viewer
    pub invited_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SharedCapture {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub capture_id: String,
    pub name: String,
    pub source_type: String,
    pub duration_ms: i64,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SharedLibrary {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .connect(database_url)
            .await
            .map_err(|e| ShowreelError::Unknown(format!("DB connection failed: {}", e)))?;

        info!("Database connected");
        Ok(Database { pool })
    }

    pub async fn migrate(&self) -> Result<()> {
        sqlx::migrate!("./migrations")
            .run(&self.pool)
            .await
            .map_err(|e| ShowreelError::Unknown(format!("Migration failed: {}", e)))?;

        info!("Database migrations complete");
        Ok(())
    }

    // Workspace CRUD
    pub async fn create_workspace(&self, name: &str, slug: &str, owner_id: &str) -> Result<Workspace> {
        let workspace = sqlx::query_as::<_, Workspace>(
            r#"
            INSERT INTO workspaces (id, name, slug, owner_id, plan)
            VALUES ($1, $2, $3, $4, 'free')
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .bind(slug)
        .bind(owner_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Create workspace failed: {}", e)))?;

        // Add owner as member
        self.add_workspace_member(workspace.id, owner_id, "owner", Some(owner_id)).await?;

        Ok(workspace)
    }

    pub async fn get_workspace(&self, id: Uuid) -> Result<Option<Workspace>> {
        let workspace = sqlx::query_as::<_, Workspace>(
            "SELECT * FROM workspaces WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Get workspace failed: {}", e)))?;

        Ok(workspace)
    }

    pub async fn list_user_workspaces(&self, user_id: &str) -> Result<Vec<Workspace>> {
        let workspaces = sqlx::query_as::<_, Workspace>(
            r#"
            SELECT w.* FROM workspaces w
            JOIN workspace_members wm ON w.id = wm.workspace_id
            WHERE wm.user_id = $1
            ORDER BY w.created_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("List workspaces failed: {}", e)))?;

        Ok(workspaces)
    }

    // Members
    pub async fn add_workspace_member(
        &self,
        workspace_id: Uuid,
        user_id: &str,
        role: &str,
        invited_by: Option<&str>,
    ) -> Result<WorkspaceMember> {
        let member = sqlx::query_as::<_, WorkspaceMember>(
            r#"
            INSERT INTO workspace_members (id, workspace_id, user_id, role, invited_by)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (workspace_id, user_id) DO UPDATE SET role = $4
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4())
        .bind(workspace_id)
        .bind(user_id)
        .bind(role)
        .bind(invited_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Add member failed: {}", e)))?;

        Ok(member)
    }

    pub async fn list_workspace_members(&self, workspace_id: Uuid) -> Result<Vec<WorkspaceMember>> {
        let members = sqlx::query_as::<_, WorkspaceMember>(
            "SELECT * FROM workspace_members WHERE workspace_id = $1"
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("List members failed: {}", e)))?;

        Ok(members)
    }

    pub async fn remove_workspace_member(&self, workspace_id: Uuid, user_id: &str) -> Result<()> {
        sqlx::query(
            "DELETE FROM workspace_members WHERE workspace_id = $1 AND user_id = $2"
        )
        .bind(workspace_id)
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Remove member failed: {}", e)))?;

        Ok(())
    }

    // Shared Captures
    pub async fn share_capture(
        &self,
        workspace_id: Uuid,
        capture_id: &str,
        name: &str,
        source_type: &str,
        duration_ms: i64,
        created_by: &str,
        tags: Vec<String>,
        metadata: serde_json::Value,
    ) -> Result<SharedCapture> {
        let capture = sqlx::query_as::<_, SharedCapture>(
            r#"
            INSERT INTO shared_captures (id, workspace_id, capture_id, name, source_type, duration_ms, created_by, tags, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4())
        .bind(workspace_id)
        .bind(capture_id)
        .bind(name)
        .bind(source_type)
        .bind(duration_ms)
        .bind(created_by)
        .bind(tags)
        .bind(metadata)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Share capture failed: {}", e)))?;

        Ok(capture)
    }

    pub async fn list_workspace_captures(&self, workspace_id: Uuid) -> Result<Vec<SharedCapture>> {
        let captures = sqlx::query_as::<_, SharedCapture>(
            r#"
            SELECT * FROM shared_captures 
            WHERE workspace_id = $1 
            ORDER BY created_at DESC
            "#
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("List captures failed: {}", e)))?;

        Ok(captures)
    }

    pub async fn delete_shared_capture(&self, id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM shared_captures WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| ShowreelError::Unknown(format!("Delete capture failed: {}", e)))?;

        Ok(())
    }

    // Shared Libraries
    pub async fn create_library(
        &self,
        workspace_id: Uuid,
        name: &str,
        description: Option<&str>,
        created_by: &str,
    ) -> Result<SharedLibrary> {
        let library = sqlx::query_as::<_, SharedLibrary>(
            r#"
            INSERT INTO shared_libraries (id, workspace_id, name, description, created_by)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4())
        .bind(workspace_id)
        .bind(name)
        .bind(description)
        .bind(created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("Create library failed: {}", e)))?;

        Ok(library)
    }

    pub async fn list_workspace_libraries(&self, workspace_id: Uuid) -> Result<Vec<SharedLibrary>> {
        let libraries = sqlx::query_as::<_, SharedLibrary>(
            "SELECT * FROM shared_libraries WHERE workspace_id = $1 ORDER BY created_at DESC"
        )
        .bind(workspace_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| ShowreelError::Unknown(format!("List libraries failed: {}", e)))?;

        Ok(libraries)
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

pub async fn init_db(config: &Config) -> Result<Option<Database>> {
    let database_url = std::env::var("DATABASE_URL")
        .or_else(|_| std::env::var("SHOWREEL_DATABASE_URL"))
        .ok();

    if let Some(url) = database_url {
        let db = Database::connect(&url).await?;
        db.migrate().await?;
        Ok(Some(db))
    } else {
        info!("No DATABASE_URL configured, running without database");
        Ok(None)
    }
}
