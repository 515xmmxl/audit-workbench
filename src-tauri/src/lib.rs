mod commands;
mod db;
mod excel;
mod models;

use commands::AppState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_data_dir().map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("无法定位应用数据目录：{e}"),
                )
            })?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("audit.db");
            let backup_dir = dir.join("backup");
            // 启动前先备份上一次的数据库（保留最近 10 份）
            let _ = db::backup_on_startup(&db_path, &backup_dir);
            let conn = db::open(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_all,
            commands::save_project,
            commands::save_issue,
            commands::save_plan,
            commands::save_regulation,
            commands::delete_record,
            commands::close_issue,
            commands::close_project,
            commands::export_excel,
            commands::export_template,
            commands::import_preview,
            commands::import_apply,
            commands::open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 内审工作台");
}
