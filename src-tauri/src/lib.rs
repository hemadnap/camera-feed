mod camera;

use camera::{get_camera_processor, CameraFrame, ProcessingOptions};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn capture_frame(options: ProcessingOptions) -> Result<CameraFrame, String> {
    match get_camera_processor() {
        Ok(processor) => {
            processor.capture_frame(&options)
                .map_err(|e| format!("Failed to capture frame: {}", e))
        }
        Err(e) => Err(format!("Camera not available: {}", e))
    }
}

#[tauri::command]
async fn start_camera() -> Result<String, String> {
    match get_camera_processor() {
        Ok(processor) => {
            processor.start();
            Ok("Camera started successfully".to_string())
        }
        Err(e) => Err(format!("Failed to start camera: {}", e))
    }
}

#[tauri::command]
async fn stop_camera() -> Result<String, String> {
    match get_camera_processor() {
        Ok(processor) => {
            processor.stop();
            Ok("Camera stopped successfully".to_string())
        }
        Err(e) => Err(format!("Failed to stop camera: {}", e))
    }
}

#[tauri::command]
async fn is_camera_running() -> Result<bool, String> {
    match get_camera_processor() {
        Ok(processor) => Ok(processor.is_running()),
        Err(e) => Err(format!("Camera not available: {}", e))
    }
}

#[tauri::command]
async fn get_default_processing_options() -> ProcessingOptions {
    ProcessingOptions::default()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            capture_frame,
            start_camera,
            stop_camera,
            is_camera_running,
            get_default_processing_options
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
