use rusqlite::{params, Connection, OpenFlags};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 备份统一保留最近 5 份（关闭软件、恢复前、导入前共用）
const MAX_BACKUPS: usize = 5;
/// 退出备份去重窗口：1 分钟内已有快照则跳过
const EXIT_BACKUP_MIN_GAP: u64 = 60;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub path: String,
    pub created_at: String,
    pub size_bytes: i64,
}

/// 迁移包信息：导出后回显、导入前预览共用
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationInfo {
    pub path: String,
    pub created_at: String,
    pub size_bytes: i64,
    pub projects: i64,
    pub issues: i64,
    pub plans: i64,
    pub regulations: i64,
    pub work_projects: i64,
    pub schema_version: i64,
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn millis_from_path(path: &Path) -> Option<i64> {
    let stem = path.file_stem()?.to_str()?;
    stem.strip_prefix("audit-")?.parse::<i64>().ok()
}

/// 用 SQLite 自身格式化时间，避免为 chrono 引入 clock 特性
fn format_unix(conn: &Connection, secs: i64) -> String {
    conn.query_row(
        "SELECT datetime(?1, 'unixepoch', 'localtime')",
        params![secs],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_default()
}

fn format_created_at(conn: &Connection, millis: i64) -> String {
    format_unix(conn, millis / 1000)
}

/// 迁移包的创建时间取文件修改时间（用户拷贝文件后仍能反映导出时刻附近）
fn modified_at(conn: &Connection, path: &Path) -> String {
    let secs = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    format_unix(conn, secs)
}

fn backup_info(conn: &Connection, path: &Path) -> BackupInfo {
    let created_at = millis_from_path(path)
        .map(|m| format_created_at(conn, m))
        .unwrap_or_default();
    let size_bytes = std::fs::metadata(path)
        .map(|m| m.len() as i64)
        .unwrap_or(0);
    BackupInfo {
        path: path.to_string_lossy().to_string(),
        created_at,
        size_bytes,
    }
}

fn backup_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "db").unwrap_or(false))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

fn prune_backups(dir: &Path) {
    let files = backup_files(dir);
    if files.len() > MAX_BACKUPS {
        for f in &files[..files.len() - MAX_BACKUPS] {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// 立即备份一次（VACUUM INTO 生成一致快照：WAL 中已提交的数据也会包含）
pub fn backup_now(conn: &Connection, backup_dir: &Path) -> Result<BackupInfo, String> {
    std::fs::create_dir_all(backup_dir).map_err(|e| format!("创建备份目录失败：{e}"))?;
    let millis = now_millis();
    let target = backup_dir.join(format!("audit-{millis}.db"));
    // VACUUM INTO 要求目标文件不存在
    if target.exists() {
        let _ = std::fs::remove_file(&target);
    }
    let escaped = target.to_string_lossy().replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}'"))
        .map_err(|e| format!("备份数据库失败：{e}"))?;
    prune_backups(backup_dir);
    Ok(backup_info(conn, &target))
}

/// 最近一次备份文件
pub fn latest_backup(backup_dir: &Path) -> Option<PathBuf> {
    backup_files(backup_dir).pop()
}

pub fn latest_backup_info(conn: &Connection, backup_dir: &Path) -> Option<BackupInfo> {
    latest_backup(backup_dir).map(|p| backup_info(conn, &p))
}

/// 关闭软件时是否需要备份：1 分钟内已有快照则跳过，避免频繁开关产生重复文件
pub fn should_backup_on_exit(backup_dir: &Path) -> bool {
    match latest_backup_age(backup_dir) {
        Some(age) => age >= Duration::from_secs(EXIT_BACKUP_MIN_GAP),
        None => true,
    }
}

fn latest_backup_age(dir: &Path) -> Option<Duration> {
    let mut newest: Option<SystemTime> = None;
    let rd = std::fs::read_dir(dir).ok()?;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.extension().map(|x| x == "db").unwrap_or(false) {
            continue;
        }
        if let Ok(modified) = entry.metadata().and_then(|m| m.modified()) {
            newest = Some(match newest {
                Some(t) if t > modified => t,
                _ => modified,
            });
        }
    }
    newest.and_then(|t| SystemTime::now().duration_since(t).ok())
}

/// 恢复到最近一次备份：先给当前库留快照，再用 ATTACH + 事务重建业务表
pub fn restore_latest(conn: &mut Connection, backup_dir: &Path) -> Result<BackupInfo, String> {
    let src = latest_backup(backup_dir).ok_or_else(|| "暂无可恢复的备份".to_string())?;
    let info = backup_info(conn, &src);
    // 恢复前自动备份当前数据，避免误恢复后无法回退
    backup_now(conn, backup_dir)?;
    let escaped = src.to_string_lossy().replace('\'', "''");
    conn.execute_batch(&format!("ATTACH DATABASE '{escaped}' AS bak"))
        .map_err(|e| format!("挂载备份库失败：{e}"))?;
    let copy_result = copy_from_bak(&mut *conn);
    let _ = conn.execute_batch("DETACH DATABASE bak");
    copy_result?;
    Ok(info)
}

fn has_column(conn: &Connection, schema: &str, table: &str, column: &str) -> Result<bool, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA {schema}.table_info({table})"))
        .map_err(|e| format!("读取备份结构失败：{e}"))?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| format!("读取备份结构失败：{e}"))?;
    for row in rows {
        if row.map_err(|e| format!("读取备份结构失败：{e}"))? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_table(conn: &Connection, schema: &str, table: &str) -> Result<bool, String> {
    let count: i64 = conn
        .query_row(
            &format!(
                "SELECT COUNT(*) FROM {schema}.sqlite_master WHERE type='table' AND name=?1"
            ),
            params![table],
            |r| r.get(0),
        )
        .map_err(|e| format!("读取备份结构失败：{e}"))?;
    Ok(count > 0)
}

/// 复制业务表：兼容旧版备份/迁移包缺少 year、parent_id、seq_no 列及工作项目表的情况
fn copy_business_tables(tx: &Connection, schema: &str) -> Result<(), String> {
    let has_year = has_column(tx, schema, "projects", "year")?;
    let has_parent = has_column(tx, schema, "plans", "parent_id")?;
    let has_plan_seq = has_column(tx, schema, "plans", "seq_no")?;
    let has_issue_seq = has_column(tx, schema, "issues", "seq_no")?;
    let has_reg_seq = has_column(tx, schema, "regulations", "seq_no")?;
    let has_work_projects = has_table(tx, schema, "work_projects")?;
    let year_expr = if has_year { "year" } else { "''" };
    let parent_expr = if has_parent { "parent_id" } else { "NULL" };
    let plan_seq_expr = if has_plan_seq { "seq_no" } else { "0" };
    let issue_seq_expr = if has_issue_seq { "seq_no" } else { "0" };
    let reg_seq_expr = if has_reg_seq { "seq_no" } else { "0" };

    let project_cols = "id, seq, name, report_no, business_mode, audit_type, status, audited, manager, accountant,
        chief, plan_id, contract_amount, settlement_amount, mgmt_fee_rate, mgmt_fee_payable, salary_payable,
        paid_total, book_profit, profit_loss, risk_deposit_payable, risk_deposit_paid, handover_date,
        report_date, submit_date, decision_date, remark, created_at, updated_at";
    let issue_cols = "id, description, category, unit, status, found_date, due_date, close_date, remark, created_at, updated_at";
    let plan_cols = "id, name, plan_level, audit_type, audited_unit, owner, start_date, end_date, status, remark, created_at, updated_at";
    let reg_cols = "id, title, category, doc_no, summary, url, updated_date, created_at, updated_at";

    let sql = format!(
        "DELETE FROM projects;
         DELETE FROM issues;
         DELETE FROM plans;
         DELETE FROM regulations;
         DELETE FROM work_projects;
         INSERT INTO projects ({project_cols}, year) SELECT {project_cols}, {year_expr} FROM {schema}.projects;
         INSERT INTO issues ({issue_cols}, year, seq_no) SELECT {issue_cols}, {year_expr}, {issue_seq_expr} FROM {schema}.issues;
         INSERT INTO plans ({plan_cols}, year, parent_id, seq_no) SELECT {plan_cols}, {year_expr}, {parent_expr}, {plan_seq_expr} FROM {schema}.plans;
         INSERT INTO regulations ({reg_cols}, year, seq_no) SELECT {reg_cols}, {year_expr}, {reg_seq_expr} FROM {schema}.regulations;"
    );
    tx.execute_batch(&sql)
        .map_err(|e| format!("恢复数据失败：{e}"))?;
    // 旧版备份/迁移包没有工作项目表：跳过复制，当前库的工作项目表保持为空
    if has_work_projects {
        tx.execute_batch(&format!(
            "INSERT INTO work_projects (id, year, name, status, owner, start_date, end_date, folder_path, created_at, updated_at)
             SELECT id, year, name, status, owner, start_date, end_date, folder_path, created_at, updated_at
             FROM {schema}.work_projects;"
        ))
        .map_err(|e| format!("恢复工作项目失败：{e}"))?;
    }
    // 旧版备份/迁移包没有年度列：按日期字段回填，避免数据全部变成未分类
    if !has_year {
        crate::db::backfill_years(tx)?;
    }
    // 旧版备份/迁移包没有序号：按 id 顺序补号，避免列表按序号排序时错乱
    if !(has_plan_seq && has_issue_seq && has_reg_seq) {
        crate::db::fill_missing_seq_no(tx)?;
    }
    crate::db::backfill_project_seq(tx)?;
    Ok(())
}

fn copy_from_bak(conn: &mut Connection) -> Result<(), String> {
    let tx = conn
        .transaction()
        .map_err(|e| format!("开启恢复事务失败：{e}"))?;
    copy_business_tables(&tx, "bak")?;
    // 备份来自旧版本时可能没有选项表，存在才复制
    let has_options: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM bak.sqlite_master WHERE type='table' AND name='option_items'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("读取备份结构失败：{e}"))?;
    if has_options > 0 {
        tx.execute_batch("DELETE FROM option_items; INSERT INTO option_items SELECT * FROM bak.option_items;")
            .map_err(|e| format!("恢复数据失败：{e}"))?;
    }
    tx.commit().map_err(|e| format!("提交恢复失败：{e}"))?;
    Ok(())
}

/* ---------------- 换机迁移 ---------------- */

fn count_rows(conn: &Connection, table: &str) -> Result<i64, String> {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .map_err(|e| format!("统计 {table} 失败：{e}"))
}

/// 校验迁移包（只读打开）并读取信息，不修改任何数据
pub fn peek_migration(path: &str) -> Result<MigrationInfo, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("文件不存在：{path}"));
    }
    let conn = Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("无法打开迁移包：{e}"))?;
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| format!("校验迁移包失败：{e}"))?;
    if check != "ok" {
        return Err("迁移包已损坏，无法导入".into());
    }
    for table in ["projects", "issues", "plans", "regulations"] {
        if !has_table(&conn, "main", table)? {
            return Err(format!("迁移包缺少数据表：{table}"));
        }
    }
    let work_projects = if has_table(&conn, "main", "work_projects")? {
        count_rows(&conn, "work_projects")?
    } else {
        0
    };
    let schema_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| format!("读取迁移包版本失败：{e}"))?;
    Ok(MigrationInfo {
        path: p.to_string_lossy().to_string(),
        created_at: modified_at(&conn, p),
        size_bytes: std::fs::metadata(p).map(|m| m.len() as i64).unwrap_or(0),
        projects: count_rows(&conn, "projects")?,
        issues: count_rows(&conn, "issues")?,
        plans: count_rows(&conn, "plans")?,
        regulations: count_rows(&conn, "regulations")?,
        work_projects,
        schema_version,
    })
}

/// 导出迁移包：整库快照写到用户选择的位置（含业务数据与设置）
pub fn export_migration(conn: &Connection, path: &str) -> Result<MigrationInfo, String> {
    let p = Path::new(path);
    if p.exists() {
        std::fs::remove_file(p).map_err(|e| format!("覆盖旧迁移包失败：{e}"))?;
    }
    let escaped = path.replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}'"))
        .map_err(|e| format!("导出迁移包失败：{e}"))?;
    peek_migration(path)
}

/// 导入迁移包：校验 → 自动备份当前数据 → ATTACH + 事务整库覆盖
pub fn import_migration(
    conn: &mut Connection,
    backup_dir: &Path,
    path: &str,
) -> Result<MigrationInfo, String> {
    let info = peek_migration(path)?;
    let current: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| format!("读取数据库版本失败：{e}"))?;
    if info.schema_version > current {
        return Err("迁移包来自更新版本的应用，请先升级本应用后再导入".into());
    }
    // 导入前自动备份当前数据，误导入后仍可回退
    backup_now(conn, backup_dir)?;
    let escaped = path.replace('\'', "''");
    conn.execute_batch(&format!("ATTACH DATABASE '{escaped}' AS mib"))
        .map_err(|e| format!("打开迁移包失败：{e}"))?;
    let copy_result = copy_from_migration(&mut *conn);
    let _ = conn.execute_batch("DETACH DATABASE mib");
    copy_result?;
    Ok(info)
}

fn copy_from_migration(conn: &mut Connection) -> Result<(), String> {
    let tx = conn
        .transaction()
        .map_err(|e| format!("开启导入事务失败：{e}"))?;
    copy_business_tables(&tx, "mib")?;
    // 旧版迁移包可能没有 settings 表：存在才复制
    let has_settings: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM mib.sqlite_master WHERE type='table' AND name='settings'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("读取迁移包结构失败：{e}"))?;
    let has_options: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM mib.sqlite_master WHERE type='table' AND name='option_items'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("读取迁移包结构失败：{e}"))?;
    if has_settings > 0 {
        tx.execute_batch("DELETE FROM settings; INSERT INTO settings SELECT * FROM mib.settings;")
            .map_err(|e| format!("导入数据失败：{e}"))?;
    }
    if has_options > 0 {
        tx.execute_batch("DELETE FROM option_items; INSERT INTO option_items SELECT * FROM mib.option_items;")
            .map_err(|e| format!("导入数据失败：{e}"))?;
    }
    tx.commit().map_err(|e| format!("提交导入失败：{e}"))?;
    Ok(())
}
