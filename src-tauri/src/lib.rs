use std::net::TcpStream;
use std::process::Command;
use std::thread;
use std::time::Duration;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    Command::new("python3")
        .arg("/Users/zay/cleanup_tool/app.py")
        .spawn()
        .expect("failed to start Flask backend");

    // Wait up to 15s for Flask to be ready
    for _ in 0..30 {
        if TcpStream::connect("127.0.0.1:5001").is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(500));
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
