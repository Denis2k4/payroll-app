#![windows_subsystem = "windows"]
mod desktop;
mod excel;
mod jobs;
mod portal;
mod printer;
mod slip;

use std::sync::Mutex;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(excel::Book::default()))
        .manage(Mutex::new(desktop::Desktop::default()))
        .manage(printer::Pending::default())
        .manage(jobs::JobLock::default())
        .manage(portal::client())
        .setup(|app| {
            #[cfg(not(feature = "smoke-test"))]
            app.get_webview_window("main").unwrap().show()?;
            #[cfg(feature = "smoke-test")]
            {
                use tauri::Listener;
                let dir = std::env::current_dir()?;
                assert!(dir.join("synthetic.xlsx").is_file());
                app.state::<Mutex<desktop::Desktop>>().lock().unwrap().folder=Some(dir.clone());
                let handle=app.handle().clone();
                app.once("smoke-finished",move |event| {
                    std::fs::write(dir.join("result.json"),event.payload()).unwrap();
                    handle.exit(0);
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            excel::import_excel,
            desktop::choose,
            desktop::open_url,
            desktop::settings,
            jobs::run_job,
            jobs::portal_chunk,
            portal::portal_request,
            printer::page_ready
        ])
        .run(tauri::generate_context!())
        .expect("HeheHR");
}
