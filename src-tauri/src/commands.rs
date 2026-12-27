use crate::db;
use crate::excel;
use crate::models::*;
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn lock_db<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state
        .db
        .lock()
        .map_err(|_| "数据库连接异常，请重启应用".to_string())
}

#[tauri::command]
pub fn get_all(state: State<'_, AppState>) -> Result<AllData, String> {
    let conn = lock_db(&state)?;
    db::load_all(&conn)
}

#[tauri::command]
pub fn save_project(state: State<'_, AppState>, record: Project) -> Result<i64, String> {
    let mut conn = lock_db(&state)?;
    db::save_project(&mut conn, &record)
}

#[tauri::command]
pub fn save_issue(state: State<'_, AppState>, record: Issue) -> Result<i64, String> {
    let mut conn = lock_db(&state)?;
    db::save_issue(&mut conn, &record)
}

#[tauri::command]
pub fn save_plan(state: State<'_, AppState>, record: Plan) -> Result<i64, String> {
    let mut conn = lock_db(&state)?;
    db::save_plan(&mut conn, &record)
}

#[tauri::command]
pub fn save_regulation(state: State<'_, AppState>, record: Regulation) -> Result<i64, String> {
    let mut conn = lock_db(&state)?;
    db::save_regulation(&mut conn, &record)
}

#[tauri::command]
pub fn delete_record(state: State<'_, AppState>, table: String, id: i64) -> Result<(), String> {
    let conn = lock_db(&state)?;
    db::delete_record(&conn, &table, id)
}

#[tauri::command]
pub fn close_issue(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::close_issue(&mut conn, id)
}

#[tauri::command]
pub fn close_project(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::close_project(&mut conn, id)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    pub summary: String,
}

#[tauri::command]
pub fn export_excel(state: State<'_, AppState>, path: String) -> Result<ExportResult, String> {
    let conn = lock_db(&state)?;
    let data = db::load_all(&conn)?;
    excel::export_workbook(&data, &path)?;
    let summary = format!(
        "已导出 {} 个项目、{} 个问题、{} 个计划、{} 条法规",
        data.projects.len(),
        data.issues.len(),
        data.plans.len(),
        data.regulations.len()
    );
    Ok(ExportResult { path, summary })
}

#[tauri::command]
pub fn export_template(path: String) -> Result<(), String> {
    excel::export_template(&path)
}

#[tauri::command]
pub fn import_preview(state: State<'_, AppState>, path: String) -> Result<excel::ImportPreview, String> {
    let conn = lock_db(&state)?;
    excel::preview(&conn, &path)
}

#[tauri::command]
pub fn import_apply(
    state: State<'_, AppState>,
    path: String,
    mode: String,
) -> Result<excel::ImportResult, String> {
    let mut conn = lock_db(&state)?;
    excel::apply(&mut conn, &path, &mode)
}

/// 用系统默认浏览器打开法规原文链接（仅允许 http/https）
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let u = url.trim();
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("仅支持打开 http/https 链接".into());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", u])
            .spawn()
            .map_err(|e| format!("打开链接失败：{e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(u)
            .spawn()
            .map_err(|e| format!("打开链接失败：{e}"))?;
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(u)
            .spawn()
            .map_err(|e| format!("打开链接失败：{e}"))?;
    }
    Ok(())
}
