#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::Manager;

#[tauri::command]
fn quit(app: tauri::AppHandle) { app.exit(0); }

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![quit])
        .setup(|app| {
            let w = app.get_webview_window("main").unwrap();
            if let Ok(Some(m)) = w.primary_monitor() {
                let s = m.size();
                let ws = w.outer_size()?;
                let x = m.position().x + (s.width as i32 - ws.width as i32) / 2;
                let y = m.position().y + s.height as i32 - ws.height as i32 - (64.0 * m.scale_factor()) as i32;
                w.set_position(tauri::PhysicalPosition::new(x, y))?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("GlassDock konnte nicht starten");
}
