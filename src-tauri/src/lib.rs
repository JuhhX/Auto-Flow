use once_cell::sync::Lazy;
use tauri::AppHandle;
use tauri::Manager;
use thirtyfour::DesiredCapabilities;
use thirtyfour::WebDriver;
use tokio::sync::Mutex;
use thirtyfour::ChromiumLikeCapabilities;

mod data_controller;
mod driver_controller;
mod script_reader;

use driver_controller::{init_driver, stop_driver};
use script_reader::{execute_content, read_content};

static GLOBAL_DRIVER: Lazy<Mutex<Option<WebDriver>>> = Lazy::new(|| Mutex::new(None));

#[tauri::command]
async fn execute_bookmarklet(app_handle: AppHandle, label: String, code: String) {

    if let Some(webview) = app_handle.get_webview_window(&label) {
        let _ = webview.eval(&(code));
    }
}

#[tauri::command]
async fn start_driver() {
    init_driver();

    let mut capabilities = DesiredCapabilities::edge();

    // 1. Remove a flag "navigator.webdriver" e outras marcas de automação
    let _  = capabilities.add_arg("--disable-blink-features=AutomationControlled");

    // 2. Evita que o Edge mostre a barra "O Edge está sendo controlado por software de teste"
    let _  = capabilities.add_arg("use-automation-extension=false");
    let _  = capabilities.add_arg("excludeSwitches=enable-automation");

    // 3. Define um User-Agent de uma pessoa real (exemplo de Windows 11)
    let _  = capabilities.add_arg("user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0");

    let _ = capabilities.add_arg("--disable-notifications");

    let driver = WebDriver::new("http://localhost:3333", capabilities)
        .await
        .ok()
        .unwrap();

    let mut lock = GLOBAL_DRIVER.lock().await;
    *lock = Some(driver);
}

#[tauri::command]
async fn execute_commands(path: String) {
    let lock = GLOBAL_DRIVER.lock().await;

    // Verificamos se o driver foi inicializado
    let driver = lock.as_ref().unwrap();

    execute_content(read_content(&path), driver).await;
}

#[tauri::command]
async fn stop_commands() {
    let mut lock = GLOBAL_DRIVER.lock().await;
    let _ = lock.take().expect("Error").quit().await;

    stop_driver();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            execute_bookmarklet,
            execute_commands,
            stop_commands,
            start_driver
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
