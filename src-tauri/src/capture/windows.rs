use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Accessibility::*;
use super::{CaptureEvent, ActionType};

static mut EVENT_SENDER: Option<Arc<Mutex<Sender<CaptureEvent>>>> = None;
static mut HOOK_HANDLE: Option<HHOOK> = None;

pub fn start_capture(sender: Sender<CaptureEvent>) {
    unsafe {
        EVENT_SENDER = Some(Arc::new(Mutex::new(sender)));
        
        // Install low-level mouse hook
        let hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_hook_proc),
            None,
            0,
        ).expect("Failed to install mouse hook");
        
        HOOK_HANDLE = Some(hook);
        
        // Message loop
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

pub fn stop_capture() {
    unsafe {
        if let Some(hook) = HOOK_HANDLE {
            let _ = UnhookWindowsHookEx(hook);
            HOOK_HANDLE = None;
        }
        
        PostQuitMessage(0);
    }
}

unsafe extern "system" fn mouse_hook_proc(
    ncode: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if ncode >= 0 {
        match wparam.0 as u32 {
            WM_LBUTTONDOWN => {
                if let Some(ref sender) = EVENT_SENDER {
                    let hook_struct = *(lparam.0 as *const MSLLHOOKSTRUCT);
                    let point = hook_struct.pt;
                    
                    // Get element at point using UI Automation
                    if let Ok((element_text, element_role, window_title, app_name)) = 
                        get_element_at_point(point.x, point.y) {
                        
                        let event = CaptureEvent {
                            action_type: ActionType::Click,
                            timestamp: chrono::Utc::now(),
                            click_x: Some(point.x),
                            click_y: Some(point.y),
                            element_text: Some(element_text),
                            element_role: Some(element_role),
                            window_title: Some(window_title),
                            app_name: Some(app_name),
                            typed_text: None,
                        };
                        
                        let _ = sender.lock().unwrap().send(event);
                    }
                }
            }
            _ => {}
        }
    }
    
    CallNextHookEx(None, ncode, wparam, lparam)
}

fn get_element_at_point(x: i32, y: i32) -> Result<(String, String, String, String), Box<dyn std::error::Error>> {
    // This is a simplified implementation
    // In production, you'd use the uiautomation crate to properly query the UI Automation tree
    
    let element_text = String::from("Button");
    let element_role = String::from("button");
    let window_title = String::from("Application Window");
    let app_name = String::from("Application");
    
    Ok((element_text, element_role, window_title, app_name))
}
