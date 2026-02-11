use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "macos")]
mod macos;

use crate::storage::{Database, Step};
use crate::screenshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    Click,
    DoubleClick,
    Type,
    Scroll,
    Navigate,
    Focus,
}

#[derive(Debug, Clone)]
pub enum RecordingState {
    Idle,
    Recording { guide_id: String },
    Paused { guide_id: String },
}

#[derive(Debug, Clone)]
pub struct CaptureEvent {
    pub action_type: ActionType,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub click_x: Option<i32>,
    pub click_y: Option<i32>,
    pub element_text: Option<String>,
    pub element_role: Option<String>,
    pub window_title: Option<String>,
    pub app_name: Option<String>,
    pub typed_text: Option<String>,
}

pub struct CaptureEngine {
    app_handle: AppHandle,
    database: Arc<Mutex<Database>>,
    event_sender: mpsc::Sender<CaptureEvent>,
    event_receiver: Arc<Mutex<mpsc::Receiver<CaptureEvent>>>,
    capture_thread: Option<thread::JoinHandle<()>>,
    current_guide_id: Option<String>,
    step_counter: usize,
}

impl CaptureEngine {
    pub fn new(app_handle: AppHandle, database: Arc<Mutex<Database>>) -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::channel();
        
        Ok(Self {
            app_handle,
            database,
            event_sender: tx,
            event_receiver: Arc::new(Mutex::new(rx)),
            capture_thread: None,
            current_guide_id: None,
            step_counter: 0,
        })
    }
    
    pub fn start_recording(&mut self, guide_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        if self.capture_thread.is_some() {
            return Err("Already recording".into());
        }
        
        self.current_guide_id = Some(guide_id.to_string());
        self.step_counter = 0;
        
        let sender = self.event_sender.clone();
        let receiver = self.event_receiver.clone();
        let db = self.database.clone();
        let guide_id = guide_id.to_string();
        let app_handle = self.app_handle.clone();
        
        // Start capture thread
        let capture_handle = thread::spawn(move || {
            #[cfg(target_os = "windows")]
            windows::start_capture(sender.clone());
            
            #[cfg(target_os = "macos")]
            macos::start_capture(sender.clone());
            
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            {
                eprintln!("Platform not supported for capture");
            }
        });
        
        // Start event processing thread
        let processing_handle = thread::spawn(move || {
            let mut step_num = 0;
            let mut last_screenshot: Option<Vec<u8>> = None;
            let mut typing_buffer = String::new();
            let mut last_event_time = std::time::Instant::now();
            
            while let Ok(event) = receiver.lock().unwrap().recv() {
                step_num += 1;
                
                // Handle typing consolidation
                if matches!(event.action_type, ActionType::Type) {
                    if last_event_time.elapsed().as_millis() < 1000 {
                        // Within typing window - accumulate
                        if let Some(text) = &event.typed_text {
                            typing_buffer.push_str(text);
                        }
                        continue;
                    } else {
                        // Typing window expired - flush buffer
                        if !typing_buffer.is_empty() {
                            // Create typing step
                            typing_buffer.clear();
                        }
                    }
                }
                
                last_event_time = std::time::Instant::now();
                
                // Capture screenshot
                let screenshot_result = screenshot::capture_screen();
                
                if let Ok(screenshot_data) = screenshot_result {
                    // Check for duplicate screenshots
                    let is_duplicate = if let Some(ref last) = last_screenshot {
                        screenshot::compare_screenshots(last, &screenshot_data) > 0.99
                    } else {
                        false
                    };
                    
                    if !is_duplicate {
                        // Save screenshot
                        let screenshot_path = format!("screenshots/{}/step_{}.webp", guide_id, step_num);
                        
                        if let Ok(annotated_data) = screenshot::annotate_screenshot(
                            &screenshot_data,
                            event.click_x,
                            event.click_y,
                            step_num,
                        ) {
                            let annotated_path = format!("screenshots/{}/step_{}_annotated.webp", guide_id, step_num);
                            
                            // Generate description
                            let description = generate_description(&event);
                            
                            // Save to database
                            let step = Step {
                                id: uuid::Uuid::new_v4().to_string(),
                                guide_id: guide_id.clone(),
                                step_number: step_num,
                                action_type: format!("{:?}", event.action_type),
                                description,
                                screenshot_path: Some(screenshot_path),
                                annotated_path: Some(annotated_path),
                                thumbnail: None,
                                click_x: event.click_x,
                                click_y: event.click_y,
                                element_text: event.element_text.clone(),
                                element_role: event.element_role.clone(),
                                window_title: event.window_title.clone(),
                                app_name: event.app_name.clone(),
                                timestamp: event.timestamp.to_rfc3339(),
                                metadata: None,
                            };
                            
                            if let Ok(mut db) = db.lock() {
                                let _ = db.add_step(&step);
                            }
                            
                            // Emit event to frontend
                            let _ = app_handle.emit_all("new-step", &step);
                        }
                        
                        last_screenshot = Some(screenshot_data);
                    }
                }
            }
        });
        
        self.capture_thread = Some(capture_handle);
        
        Ok(())
    }
    
    pub fn stop_recording(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.capture_thread.is_none() {
            return Err("Not recording".into());
        }
        
        #[cfg(target_os = "windows")]
        windows::stop_capture();
        
        #[cfg(target_os = "macos")]
        macos::stop_capture();
        
        self.current_guide_id = None;
        self.capture_thread = None;
        
        Ok(())
    }
}

fn generate_description(event: &CaptureEvent) -> String {
    match event.action_type {
        ActionType::Click => {
            let element = event.element_text.as_deref().unwrap_or("element");
            let role = event.element_role.as_deref().unwrap_or("button");
            let app = event.app_name.as_deref().unwrap_or("application");
            format!("Clicked '{}' {} in {}", element, role, app)
        }
        ActionType::DoubleClick => {
            let element = event.element_text.as_deref().unwrap_or("element");
            format!("Double-clicked '{}'", element)
        }
        ActionType::Type => {
            let text = event.typed_text.as_deref().unwrap_or("");
            let element = event.element_text.as_deref().unwrap_or("field");
            format!("Typed '{}' into '{}'", text, element)
        }
        ActionType::Scroll => {
            format!("Scrolled in window")
        }
        ActionType::Navigate => {
            let window = event.window_title.as_deref().unwrap_or("window");
            format!("Navigated to '{}'", window)
        }
        ActionType::Focus => {
            let window = event.window_title.as_deref().unwrap_or("window");
            format!("Switched to '{}'", window)
        }
    }
}
