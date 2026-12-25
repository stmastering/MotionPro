#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod image_engine;

fn main() {
    tauri::Builder::default()
        .manage(image_engine::RawPreviewCache::default())
        .invoke_handler(tauri::generate_handler![image_engine::render_preview, image_engine::render_raw_preview, image_engine::read_raw_metadata])
        .run(tauri::generate_context!())
        .expect("failed to run MotionPro");
}
