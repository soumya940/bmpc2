// Hide the extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{engine::general_purpose::STANDARD, Engine as _};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// Open a web link in the user's default browser (http, https, mailto only).
#[tauri::command]
fn open_external(app: tauri::AppHandle, url: String) -> Result<(), String> {
    let lower = url.to_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")) {
        return Err("Blocked URL scheme".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Show a native "Save as" dialog and write the given bytes (base64) to the chosen path.
#[tauri::command]
async fn save_file(app: tauri::AppHandle, file_name: String, data_base64: String) -> Result<bool, String> {
    let bytes = STANDARD.decode(data_base64).map_err(|e| e.to_string())?;
    let picked = app
        .dialog()
        .file()
        .set_file_name(file_name)
        .blocking_save_file();
    match picked {
        Some(path) => {
            let p = path.into_path().map_err(|e| e.to_string())?;
            std::fs::write(p, bytes).map_err(|e| e.to_string())?;
            Ok(true)
        }
        None => Ok(false),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![open_external, save_file])
        .run(tauri::generate_context!())
        .expect("error while running Nook");
}
