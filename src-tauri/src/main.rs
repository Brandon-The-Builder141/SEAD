// Prevents additional console window on Windows in release mode
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod orchestrator;
mod system_info;
mod tray;
mod updater;

use config::{AppConfig, NodeConfig};
use orchestrator::Orchestrator;
use std::sync::Arc;
use tauri::{Manager, State, SystemTray};
use tokio::sync::Mutex;
use updater::UpdateChecker;

pub struct AppState {
    config: Arc<Mutex<AppConfig>>,
    orchestrator: Arc<Mutex<Orchestrator>>,
    update_checker: Arc<Mutex<UpdateChecker>>,
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<NodeConfig, String> {
    let config = state.config.lock().await;
    Ok(config.node.clone())
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, config: NodeConfig) -> Result<(), String> {
    let mut app_config = state.config.lock().await;
    app_config.node = config.clone();
    app_config.save().map_err(|e| e.to_string())?;

    // Update auto-start setting
    if let Err(e) = update_auto_start(&config) {
        eprintln!("Failed to update auto-start: {}", e);
    }

    Ok(())
}

#[tauri::command]
async fn get_system_info() -> Result<serde_json::Value, String> {
    Ok(system_info::get_system_info())
}

#[tauri::command]
async fn check_connection(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let orchestrator = state.orchestrator.lock().await;
    Ok(orchestrator.get_status())
}

#[tauri::command]
async fn register_node(state: State<'_, AppState>) -> Result<(), String> {
    let config = state.config.lock().await;
    let mut orchestrator = state.orchestrator.lock().await;
    
    orchestrator
        .register(&config.node)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_updates(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let config = state.config.lock().await;
    let mut update_checker = state.update_checker.lock().await;
    
    update_checker
        .check_for_updates(&config.node.orchestrator_url)
        .await
        .map_err(|e| e.to_string())
}

fn update_auto_start(config: &NodeConfig) -> Result<(), Box<dyn std::error::Error>> {
    let app_name = "SEAD";
    let app_path = std::env::current_exe()?;

    let auto = auto_launch::AutoLaunchBuilder::new()
        .set_app_name(app_name)
        .set_app_path(&app_path.to_string_lossy())
        .build()?;

    if config.auto_start {
        auto.enable()?;
    } else {
        auto.disable()?;
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    // Initialize configuration
    let mut app_config = AppConfig::load().unwrap_or_else(|e| {
        eprintln!("Failed to load config, using defaults: {}", e);
        AppConfig::default()
    });

    // Ensure we have a node ID
    if app_config.node.node_id.is_empty() {
        app_config.node.node_id = uuid::Uuid::new_v4().to_string();
        let _ = app_config.save();
    }

    let orchestrator = Orchestrator::new(app_config.node.orchestrator_url.clone());
    let update_checker = UpdateChecker::new();

    let app_state = AppState {
        config: Arc::new(Mutex::new(app_config)),
        orchestrator: Arc::new(Mutex::new(orchestrator)),
        update_checker: Arc::new(Mutex::new(update_checker)),
    };

    // Build system tray
    let tray = SystemTray::new().with_menu(tray::create_tray_menu());

    tauri::Builder::default()
        .manage(app_state)
        .system_tray(tray)
        .on_system_tray_event(tray::handle_tray_event)
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_system_info,
            check_connection,
            register_node,
            check_updates,
        ])
        .setup(|app| {
            let handle = app.handle();

            // Start background tasks
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                
                // Try to register node on startup
                if let Some(state) = handle.try_state::<AppState>() {
                    let config = state.config.lock().await;
                    let mut orchestrator = state.orchestrator.lock().await;
                    
                    if let Err(e) = orchestrator.register(&config.node).await {
                        eprintln!("Failed to register node on startup: {}", e);
                    }
                    drop(config);
                    drop(orchestrator);

                    // Start periodic ping loop
                    loop {
                        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
                        
                        let config = state.config.lock().await;
                        let mut orchestrator = state.orchestrator.lock().await;
                        
                        if let Err(e) = orchestrator.ping(&config.node).await {
                            eprintln!("Ping failed: {}", e);
                        }
                    }
                }
            });

            // Start update checker (check every hour)
            let handle_clone = app.handle();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
                    
                    if let Some(state) = handle_clone.try_state::<AppState>() {
                        let config = state.config.lock().await;
                        let mut update_checker = state.update_checker.lock().await;
                        
                        match update_checker
                            .check_for_updates(&config.node.orchestrator_url)
                            .await
                        {
                            Ok(update_info) => {
                                if update_info["available"].as_bool().unwrap_or(false) {
                                    println!("Update available!");
                                    // In future: show notification
                                }
                            }
                            Err(e) => {
                                eprintln!("Update check failed: {}", e);
                            }
                        }
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

