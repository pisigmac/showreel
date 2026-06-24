use crate::config::Config;
use crate::error::{Result, ShowreelError};
use std::path::PathBuf;
use tokio::fs;
use tracing::{info, error};
use serde_json::json;

#[derive(Debug, Clone)]
pub struct CloudStorage {
    bucket: String,
    region: String,
    endpoint: Option<String>,
    access_key: Option<String>,
    secret_key: Option<String>,
    prefix: String,
}

impl CloudStorage {
    pub fn from_config(config: &Config) -> Option<Self> {
        // Check for S3-compatible env vars or config
        let bucket = std::env::var("SHOWREEL_S3_BUCKET")
            .or_else(|_| std::env::var("AWS_BUCKET_NAME")).ok()?;
        let region = std::env::var("SHOWREEL_S3_REGION")
            .or_else(|_| std::env::var("AWS_REGION"))
            .unwrap_or_else(|_| "us-east-1".to_string());
        let endpoint = std::env::var("SHOWREEL_S3_ENDPOINT")
            .or_else(|_| std::env::var("AWS_ENDPOINT_URL")).ok();
        let access_key = std::env::var("SHOWREEL_S3_ACCESS_KEY")
            .or_else(|_| std::env::var("AWS_ACCESS_KEY_ID")).ok();
        let secret_key = std::env::var("SHOWREEL_S3_SECRET_KEY")
            .or_else(|_| std::env::var("AWS_SECRET_ACCESS_KEY")).ok();

        Some(CloudStorage {
            bucket,
            region,
            endpoint,
            access_key,
            secret_key,
            prefix: "showreel/exports".to_string(),
        })
    }

    pub async fn upload_export(&self, file_path: &PathBuf, object_key: &str) -> Result<String> {
        let url = self.build_upload_url(object_key);
        let file_bytes = fs::read(file_path).await
            .map_err(ShowreelError::Io)?;

        let client = reqwest::Client::new();
        let mut req = client.put(&url)
            .header("Content-Type", "video/mp4")
            .body(file_bytes);

        // Add auth headers if credentials available
        if let (Some(ak), Some(sk)) = (&self.access_key, &self.secret_key) {
            let auth_header = self.sign_request("PUT", object_key, ak, sk);
            req = req.header("Authorization", auth_header);
        }

        let response = req.send().await
            .map_err(|e| ShowreelError::Unknown(format!("Upload failed: {}", e)))?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(ShowreelError::Unknown(format!("S3 upload failed: {}", body)));
        }

        let public_url = self.build_public_url(object_key);
        info!("Uploaded to cloud storage: {}", public_url);
        Ok(public_url)
    }

    pub async fn sync_captures(&self, captures_dir: &PathBuf) -> Result<Vec<String>> {
        let mut uploaded = vec![];
        let mut entries = fs::read_dir(captures_dir).await
            .map_err(ShowreelError::Io)?;

        while let Some(entry) = entries.next_entry().await.map_err(ShowreelError::Io)? {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("mp4") {
                let filename = path.file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("export.mp4");
                let key = format!("{}/{}", self.prefix, filename);

                match self.upload_export(&path, &key).await {
                    Ok(url) => uploaded.push(url),
                    Err(e) => error!("Failed to upload {}: {}", path.display(), e),
                }
            }
        }

        Ok(uploaded)
    }

    fn build_upload_url(&self, object_key: &str) -> String {
        if let Some(endpoint) = &self.endpoint {
            format!("{}/{}/{}", endpoint.trim_end_matches('/'), self.bucket, object_key)
        } else {
            format!("https://{}.s3.{}.amazonaws.com/{}", self.bucket, self.region, object_key)
        }
    }

    fn build_public_url(&self, object_key: &str) -> String {
        self.build_upload_url(object_key)
    }

    fn sign_request(&self, _method: &str, _object_key: &str, _ak: &str, _sk: &str) -> String {
        // Simplified — use aws-sigv4 crate in production
        format!("AWS4-HMAC-SHA256 Credential={}/...", _ak)
    }
}

pub async fn upload_to_cloud(file_path: &PathBuf, config: &Config) -> Result<Option<String>> {
    if let Some(storage) = CloudStorage::from_config(config) {
        let filename = file_path.file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("export.mp4");
        let key = format!("showreel/exports/{}", filename);
        let url = storage.upload_export(file_path, &key).await?;
        Ok(Some(url))
    } else {
        Ok(None)
    }
}
