use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use core_graphics::event::{CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, EventField};
use core_graphics::geometry::CGPoint;
use objc::runtime::{Object, Class};
use objc::{msg_send, sel, sel_impl};
use super::{CaptureEvent, ActionType};

static mut EVENT_SENDER: Option<Arc<Mutex<Sender<CaptureEvent>>>> = None;

pub fn start_capture(sender: Sender<CaptureEvent>) {
    unsafe {
        EVENT_SENDER = Some(Arc::new(Mutex::new(sender)));
        
        // Check for accessibility permissions
        if !check_accessibility_permission() {
            eprintln!("Accessibility permissions not granted!");
            return;
        }
        
        // Create event tap
        let event_types = vec![
            CGEventType::LeftMouseDown,
            CGEventType::RightMouseDown,
            CGEventType::KeyDown,
        ];
        
        match CGEventTap::new(
            CGEventTapLocation::HID,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            event_types,
            event_callback,
        ) {
            Ok(tap) => {
                // Enable the tap
                tap.enable();
                
                // Run the event loop
                let run_loop_source = tap.mach_port.create_runloop_source(0).unwrap();
                
                let run_loop: *mut Object = msg_send![
                    class!(CFRunLoop),
                    currentRunLoop
                ];
                
                let mode: *mut Object = msg_send![
                    class!(CFString),
                    stringWithUTF8String: "kCFRunLoopDefaultMode"
                ];
                
                let _: () = msg_send![
                    run_loop,
                    addSource: run_loop_source
                    forMode: mode
                ];
                
                let _: () = msg_send![run_loop, run];
            }
            Err(e) => {
                eprintln!("Failed to create event tap: {:?}", e);
            }
        }
    }
}

pub fn stop_capture() {
    // Stop run loop
    unsafe {
        let run_loop: *mut Object = msg_send![
            class!(CFRunLoop),
            currentRunLoop
        ];
        let _: () = msg_send![run_loop, stop];
    }
}

fn event_callback(
    _proxy: CGEventTapProxy,
    event_type: CGEventType,
    event: &CGEvent,
) -> Option<CGEvent> {
    unsafe {
        if let Some(ref sender) = EVENT_SENDER {
            match event_type {
                CGEventType::LeftMouseDown | CGEventType::RightMouseDown => {
                    let location = event.location();
                    
                    // Get element at point using Accessibility API
                    if let Ok((element_text, element_role, window_title, app_name)) =
                        get_element_at_point(location.x as f32, location.y as f32) {
                        
                        let capture_event = CaptureEvent {
                            action_type: ActionType::Click,
                            timestamp: chrono::Utc::now(),
                            click_x: Some(location.x as i32),
                            click_y: Some(location.y as i32),
                            element_text: Some(element_text),
                            element_role: Some(element_role),
                            window_title: Some(window_title),
                            app_name: Some(app_name),
                            typed_text: None,
                        };
                        
                        let _ = sender.lock().unwrap().send(capture_event);
                    }
                }
                CGEventType::KeyDown => {
                    // Handle keyboard events if needed
                }
                _ => {}
            }
        }
    }
    
    // Return None to allow the event to propagate
    None
}

fn check_accessibility_permission() -> bool {
    unsafe {
        let options: *mut Object = msg_send![
            class!(NSDictionary),
            dictionaryWithObject: true
            forKey: "AXTrustedCheckOptionPrompt"
        ];
        
        let trusted: bool = msg_send![
            class!(AXIsProcessTrustedWithOptions),
            AXIsProcessTrustedWithOptions: options
        ];
        
        trusted
    }
}

fn get_element_at_point(x: f32, y: f32) -> Result<(String, String, String, String), Box<dyn std::error::Error>> {
    // Simplified implementation
    // In production, use AXUIElementCopyElementAtPosition and extract attributes
    
    let element_text = String::from("Button");
    let element_role = String::from("button");
    let window_title = String::from("Application Window");
    let app_name = String::from("Application");
    
    Ok((element_text, element_role, window_title, app_name))
}

fn class(name: &str) -> *mut Class {
    unsafe { objc::runtime::objc_getClass(name.as_ptr() as *const i8) as *mut Class }
}
