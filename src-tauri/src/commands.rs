use crate::backup;
use crate::db;
use crate::excel;
use crate::excel_import;
use crate::models::*;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn lock_db<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state
        .db
        .lock()
        .map_err(|_| "数据库连接异常，请重启应用".to_string())
}

fn backup_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|d| d.join("backup"))
        .map_err(|e| format!("无法定位应用数据目录：{e}"))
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
pub fn save_work_project(state: State<'_, AppState>, record: WorkProject) -> Result<i64, String> {
    let mut conn = lock_db(&state)?;
    db::save_work_project(&mut conn, &record)
}

#[tauri::command]
pub fn set_work_project_status(
    state: State<'_, AppState>,
    id: i64,
    status: String,
) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::set_work_project_status(&mut conn, id, &status)
}

#[tauri::command]
pub fn delete_record(state: State<'_, AppState>, table: String, id: i64) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::delete_record(&mut conn, &table, id)
}

#[tauri::command]
pub fn delete_records(state: State<'_, AppState>, table: String, ids: Vec<i64>) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::delete_records(&mut conn, &table, &ids)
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

#[tauri::command]
pub fn close_issues(state: State<'_, AppState>, ids: Vec<i64>) -> Result<(), String> {
    let mut conn = lock_db(&state)?;
    db::close_issues(&mut conn, &ids)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    pub summary: String,
}

#[tauri::command]
pub fn export_excel(
    state: State<'_, AppState>,
    kind: String,
    path: String,
    year: Option<String>,
) -> Result<ExportResult, String> {
    let k = excel::Kind::from_key(&kind)?;
    let conn = lock_db(&state)?;
    let data = db::load_all(&conn)?;
    let options = crate::options::load_all(&conn)?;
    let groups = options.get(k.group_key()).cloned().unwrap_or_default();
    let year = year
        .map(|y| y.trim().to_string())
        .filter(|y| !y.is_empty());
    let summary = excel::export_workbook(k, &data, &path, &groups, year.as_deref())?;
    let prefix = match &year {
        Some(y) => format!("已导出 {y} 年 "),
        None => "已导出 ".to_string(),
    };
    Ok(ExportResult {
        path,
        summary: format!(
            "{prefix}{} 条{}，共 {} 个工作表",
            summary.count, summary.label, summary.sheets
        ),
    })
}

#[tauri::command]
pub fn export_template(
    state: State<'_, AppState>,
    kind: String,
    path: String,
) -> Result<(), String> {
    let k = excel::Kind::from_key(&kind)?;
    let conn = lock_db(&state)?;
    let options = crate::options::load_all(&conn)?;
    excel::export_template(k, &options, &path)
}

#[tauri::command]
pub fn import_preview(
    state: State<'_, AppState>,
    kind: String,
    path: String,
) -> Result<excel_import::ImportPreview, String> {
    let k = excel::Kind::from_key(&kind)?;
    let conn = lock_db(&state)?;
    excel_import::preview(&conn, k, &path)
}

#[tauri::command]
pub fn import_apply(
    state: State<'_, AppState>,
    kind: String,
    path: String,
) -> Result<excel_import::ImportResult, String> {
    let k = excel::Kind::from_key(&kind)?;
    let mut conn = lock_db(&state)?;
    excel_import::apply(&mut conn, k, &path)
}

/* ---------------- 下拉选项配置 ---------------- */

#[tauri::command]
pub fn get_options(
    state: State<'_, AppState>,
) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
    let conn = lock_db(&state)?;
    crate::options::load_all(&conn)
}

#[tauri::command]
pub fn save_options(
    state: State<'_, AppState>,
    group: String,
    values: Vec<String>,
) -> Result<Vec<String>, String> {
    let mut conn = lock_db(&state)?;
    crate::options::save_group(&mut conn, &group, &values)
}

#[tauri::command]
pub fn reset_options(state: State<'_, AppState>, group: String) -> Result<Vec<String>, String> {
    let mut conn = lock_db(&state)?;
    crate::options::reset_group(&mut conn, &group)
}

/* ---------------- 备份 / 恢复 / 迁移 ---------------- */

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    pub latest: Option<backup::BackupInfo>,
}

#[tauri::command]
pub fn get_backup_status(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<BackupStatus, String> {
    let dir = backup_dir(&app)?;
    let conn = lock_db(&state)?;
    Ok(BackupStatus {
        latest: backup::latest_backup_info(&conn, &dir),
    })
}

#[tauri::command]
pub fn restore_latest(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<backup::BackupInfo, String> {
    let dir = backup_dir(&app)?;
    let mut conn = lock_db(&state)?;
    backup::restore_latest(&mut conn, &dir)
}

#[tauri::command]
pub fn backup_now(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<backup::BackupInfo, String> {
    let dir = backup_dir(&app)?;
    let conn = lock_db(&state)?;
    backup::backup_now(&conn, &dir)
}

#[tauri::command]
pub fn peek_migration(path: String) -> Result<backup::MigrationInfo, String> {
    backup::peek_migration(&path)
}

#[tauri::command]
pub fn export_migration(
    state: State<'_, AppState>,
    path: String,
) -> Result<backup::MigrationInfo, String> {
    let conn = lock_db(&state)?;
    backup::export_migration(&conn, &path)
}

#[tauri::command]
pub fn import_migration(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<backup::MigrationInfo, String> {
    let dir = backup_dir(&app)?;
    let mut conn = lock_db(&state)?;
    backup::import_migration(&mut conn, &dir, &path)
}

/// 用系统默认浏览器打开法规原文链接（仅允许 http/https）
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let u = url.trim();
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("仅支持打开 http/https 链接".into());
    }
    // 链接会作为命令行参数交给系统，引号或控制字符会破坏参数边界
    if u.contains('"') || u.chars().any(|c| c.is_control()) {
        return Err("链接包含非法字符，无法打开".into());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // URL 必须整体带引号：cmd 会把未加引号的 & 当成命令分隔符，带查询参数的链接会被截断
        std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .raw_arg(format!("\"{u}\""))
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

/// 用系统文件管理器打开本机文件夹（仅允许已存在的目录）
#[tauri::command]
pub fn open_folder(path: String) -> Result<(), String> {
    let p = path.trim();
    if p.is_empty() {
        return Err("未设置文件夹路径".into());
    }
    let dir = std::path::Path::new(p);
    if !dir.exists() {
        return Err(format!("文件夹不存在或已失效：{p}"));
    }
    if !dir.is_dir() {
        return Err(format!("路径不是文件夹：{p}"));
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("打开文件夹失败：{e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("打开文件夹失败：{e}"))?;
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("打开文件夹失败：{e}"))?;
    }
    Ok(())
}
