// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", dir.join("webview_data"));
        }
    }

    script_manager_lib::run()
}
