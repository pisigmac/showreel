#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, Window, WindowEvent};
use std::sync::Arc;
use tokio::sync::Mutex;

struct AppState {
    server_handle: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

#[tauri::command]
async fn start_server(window: Window) -> Result<String, String> {
    let state = window.state::<AppState>();
    let mut handle = state.server_handle.lock().await;
    
    if handle.is_some() {
        return Ok("Server already running".to_string());
    }
    
    let server_task = tokio::spawn(async move {
        // Start the embedded Showreel server
        let config = showreel::config::Config::load_or_default(None).unwrap_or_default();
        if let Err(e) = showreel::server::start(8080, &config).await {
            eprintln!("Server error: {}", e);
        }
    });
    
    *handle = Some(server_task);
    Ok("Server started on http://localhost:8080".to_string())
}

#[tauri::command]
async fn stop_server(window: Window) -> Result<String, String> {
    let state = window.state::<AppState>();
    let mut handle = state.server_handle.lock().await;
    
    if let Some(task) = handle.take() {
        task.abort();
        Ok("Server stopped".to_string())
    } else {
        Ok("Server not running".to_string())
    }
}

#[tauri::command]
async fn get_server_status() -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    match client.get("http://localhost:8080/api/v1/health")
        .timeout(std::time::Duration::from_secs(2))
        .send()
        .await
    {
        Ok(resp) => {
            let json = resp.json::<serde_json::Value>().await
                .map_err(|e| e.to_string())?;
            Ok(json)
        }
        Err(_) => Ok(serde_json::json!({"status": "offline"})),
    }
}

#[tauri::command]
async fn open_external(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            server_handle: Arc::new(Mutex::new(None)),
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            println!("Single instance triggered: {:?} {:?}", argv, cwd);
            let window = app.get_window("main").unwrap();
            window.set_focus().unwrap();
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_store::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            start_server,
            stop_server,
            get_server_status,
            open_external
        ])
        .setup(|app| {
            // Auto-start server on launch
            let window = app.get_window("main").unwrap();
            let window_clone = window.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                let _ = start_server(window_clone).await;
            });
            
            // On window close, stop server
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { .. } = event {
                    let window = window.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = stop_server(window).await;
                    });
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
