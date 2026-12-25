mod log_files;
mod wiring;

#[cfg(test)]
mod e2e;

use cyrano_domain::ports::StopAllCommands;
use log_files::LogFiles;
use std::sync::Arc;
use tauri::{Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = cyrano_infrastructure::ipc::specta_builder::<tauri::Wry>();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            // The app works without its log.
            let _ = LogFiles::start(&app.path().app_log_dir()?);
            builder.mount_events(app)?;
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            tauri::async_runtime::block_on(wiring::register_use_cases(app.handle(), &data_dir))?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running Cyrano")
        .run(|app, event| {
            if let (RunEvent::Exit, Some(commands)) = (event, app.try_state::<Arc<dyn StopAllCommands>>()) {
                commands.execute();
            }
        });
}
