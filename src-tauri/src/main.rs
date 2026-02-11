// Prevents additional console window on Windows in release mode
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::sync::{Arc, Mutex};
use tauri::{CustomMenuItem, Manager, SystemTray, SystemTrayEvent, SystemTrayMenu, SystemTrayMenuItem};

mod capture;
mod storage;
mod guide;
mod screenshot;

use capture::{CaptureEngine, CaptureEvent, RecordingState};
use storage::{Database, Guide, Step};

// Shared application state
struct AppState {
    capture_engine: Arc<Mutex<CaptureEngine>>,
    database: Arc<Mutex<Database>>,
    recording_state: Arc<Mutex<RecordingState>>,
}

#[tauri::command]
async fn start_recording(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
    guide_title: String,
) -> Result<String, String> {
    let app_state = state.lock().unwrap();
    let mut db = app_state.database.lock().unwrap();
    
    // Create new guide
    let guide = db.create_guide(&guide_title)
        .map_err(|e| e.to_string())?;
    
    // Start capture engine
    let mut engine = app_state.capture_engine.lock().unwrap();
    engine.start_recording(&guide.id)
        .map_err(|e| e.to_string())?;
    
    let mut recording_state = app_state.recording_state.lock().unwrap();
    *recording_state = RecordingState::Recording { guide_id: guide.id.clone() };
    
    Ok(guide.id)
}

#[tauri::command]
async fn stop_recording(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
) -> Result<(), String> {
    let app_state = state.lock().unwrap();
    let mut engine = app_state.capture_engine.lock().unwrap();
    
    engine.stop_recording()
        .map_err(|e| e.to_string())?;
    
    let mut recording_state = app_state.recording_state.lock().unwrap();
    *recording_state = RecordingState::Idle;
    
    Ok(())
}

#[tauri::command]
async fn get_guides(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
) -> Result<Vec<Guide>, String> {
    let app_state = state.lock().unwrap();
    let db = app_state.database.lock().unwrap();
    
    db.get_all_guides()
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_guide_steps(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
    guide_id: String,
) -> Result<Vec<Step>, String> {
    let app_state = state.lock().unwrap();
    let db = app_state.database.lock().unwrap();
    
    db.get_guide_steps(&guide_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_guide_html(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
    guide_id: String,
    output_path: String,
) -> Result<(), String> {
    let app_state = state.lock().unwrap();
    let db = app_state.database.lock().unwrap();
    
    let guide = db.get_guide(&guide_id)
        .map_err(|e| e.to_string())?;
    let steps = db.get_guide_steps(&guide_id)
        .map_err(|e| e.to_string())?;
    
    drop(db); // Release lock before async operation
    
    guide::export_html(&guide, &steps, &output_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_guide_pdf(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
    guide_id: String,
    output_path: String,
) -> Result<(), String> {
    let app_state = state.lock().unwrap();
    let db = app_state.database.lock().unwrap();
    
    let guide = db.get_guide(&guide_id)
        .map_err(|e| e.to_string())?;
    let steps = db.get_guide_steps(&guide_id)
        .map_err(|e| e.to_string())?;
    
    drop(db);
    
    guide::export_pdf(&guide, &steps, &output_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_guide(
    state: tauri::State<'_, Arc<Mutex<AppState>>>,
    guide_id: String,
) -> Result<(), String> {
    let app_state = state.lock().unwrap();
    let mut db = app_state.database.lock().unwrap();
    
    db.delete_guide(&guide_id)
        .map_err(|e| e.to_string())
}

fn main() {
    // Create system tray
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    let show = CustomMenuItem::new("show".to_string(), "Show");
    let start = CustomMenuItem::new("start".to_string(), "Start Recording");
    let stop = CustomMenuItem::new("stop".to_string(), "Stop Recording").disabled();
    
    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_item(start)
        .add_item(stop)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit);
    
    let system_tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::LeftClick { .. } => {
                let window = app.get_window("main").unwrap();
                window.show().unwrap();
                window.set_focus().unwrap();
            }
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "quit" => {
                    std::process::exit(0);
                }
                "show" => {
                    let window = app.get_window("main").unwrap();
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
                "start" => {
                    // Emit event to frontend
                    app.emit_all("quick-start-recording", ()).unwrap();
                }
                "stop" => {
                    app.emit_all("quick-stop-recording", ()).unwrap();
                }
                _ => {}
            },
            _ => {}
        })
        .setup(|app| {
            // Initialize database
            let db = Database::new()
                .expect("Failed to initialize database");
            
            // Initialize capture engine
            let capture_engine = CaptureEngine::new(
                app.handle(),
                Arc::new(Mutex::new(db.clone()))
            ).expect("Failed to initialize capture engine");
            
            // Create shared state
            let state = Arc::new(Mutex::new(AppState {
                capture_engine: Arc::new(Mutex::new(capture_engine)),
                database: Arc::new(Mutex::new(db)),
                recording_state: Arc::new(Mutex::new(RecordingState::Idle)),
            }));
            
            app.manage(state);
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_recording,
            stop_recording,
            get_guides,
            get_guide_steps,
            export_guide_html,
            export_guide_pdf,
            delete_guide,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
