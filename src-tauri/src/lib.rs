mod backup;
mod commands;
mod db;
mod excel;
mod excel_import;
mod excel_parse;
mod models;
mod options;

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
            let conn = db::open(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        // 关闭软件时自动备份一次（1 分钟内已有快照则跳过）
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app = window.app_handle();
                let Ok(dir) = app.path().app_data_dir() else {
                    return;
                };
                let backup_dir = dir.join("backup");
                if !backup::should_backup_on_exit(&backup_dir) {
                    return;
                }
                let state = app.state::<AppState>();
                let locked = state.db.lock();
                if let Ok(conn) = locked {
                    let _ = backup::backup_now(&conn, &backup_dir);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_all,
            commands::get_options,
            commands::save_options,
            commands::reset_options,
            commands::save_project,
            commands::save_issue,
            commands::save_plan,
            commands::save_regulation,
            commands::save_work_project,
            commands::set_work_project_status,
            commands::delete_record,
            commands::delete_records,
            commands::close_issue,
            commands::close_issues,
            commands::close_project,
            commands::export_excel,
            commands::export_template,
            commands::import_preview,
            commands::import_apply,
            commands::get_backup_status,
            commands::restore_latest,
            commands::backup_now,
            commands::peek_migration,
            commands::export_migration,
            commands::import_migration,
            commands::open_url,
            commands::open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 内审工作台");
}
