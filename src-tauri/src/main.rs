#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gpu_renderer;
mod image_engine;
mod decode { pub mod white_balance; }
mod render { pub mod color_space; }

fn main() {
    tauri::Builder::default()
        .manage(image_engine::RawPreviewCache::default())
        .setup(|app| {
            rapidraw_engine::motionpro_engine::setup_embedded(app)
                .map_err(std::io::Error::other)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![image_engine::render_preview, image_engine::render_raw_preview, image_engine::read_raw_metadata, image_engine::render_image_to_display, image_engine::render_raw_to_display, rapidraw_engine::motionpro_engine::update_embedded_display_transform])
        .run(tauri::generate_context!())
        .expect("failed to run MotionPro");
}
