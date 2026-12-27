//! 可配置的下拉选项（默认值来自 models.rs，可在设置中增删改）
use crate::models::*;
use rusqlite::{params, Connection};
use std::collections::HashMap;

/// 允许配置的分组：group_key 与默认值（「是否经过审计」固定为是/否，不在此列）
pub const GROUPS: [(&str, &[&str]); 7] = [
    ("auditType", &AUDIT_TYPES),
    ("projectStatus", &PROJECT_STATUS),
    ("issueCategory", &ISSUE_CATEGORIES),
    ("issueStatus", &ISSUE_STATUS),
    ("planLevel", &PLAN_LEVELS),
    ("planStatus", &PLAN_STATUS),
    ("regCategory", &REG_CATEGORIES),
];

fn e2s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

pub fn is_valid_group(group: &str) -> bool {
    GROUPS.iter().any(|(g, _)| *g == group)
}

fn default_values(group: &str) -> Option<Vec<String>> {
    GROUPS
        .iter()
        .find(|(g, _)| *g == group)
        .map(|(_, defaults)| defaults.iter().map(|s| s.to_string()).collect())
}

/// 建表并为缺失的分组写入默认值（幂等）
pub fn ensure_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS option_items (
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           group_key TEXT NOT NULL,
           value TEXT NOT NULL,
           sort_order INTEGER NOT NULL DEFAULT 0,
           UNIQUE(group_key, value)
         );",
    )
    .map_err(|e| format!("创建选项表失败：{e}"))?;
    for (group, defaults) in GROUPS {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM option_items WHERE group_key = ?1",
                params![group],
                |r| r.get(0),
            )
            .map_err(e2s)?;
        if count > 0 {
            continue;
        }
        for (i, value) in defaults.iter().enumerate() {
            conn.execute(
                "INSERT OR IGNORE INTO option_items (group_key, value, sort_order) VALUES (?1, ?2, ?3)",
                params![group, value, i as i64],
            )
            .map_err(|e| format!("初始化选项失败：{e}"))?;
        }
    }
    Ok(())
}

pub fn load_group(conn: &Connection, group: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT value FROM option_items WHERE group_key = ?1 ORDER BY sort_order, id")
        .map_err(e2s)?;
    let rows = stmt
        .query_map(params![group], |r| r.get::<_, String>(0))
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    // 配置意外为空时回退默认值，保证下拉不空
    if out.is_empty() {
        return default_values(group).ok_or_else(|| format!("未知的选项分组：{group}"));
    }
    Ok(out)
}

pub fn load_all(conn: &Connection) -> Result<HashMap<String, Vec<String>>, String> {
    let mut map = HashMap::new();
    for (group, _) in GROUPS {
        map.insert(group.to_string(), load_group(conn, group)?);
    }
    Ok(map)
}

pub fn save_group(
    conn: &mut Connection,
    group: &str,
    values: &[String],
) -> Result<Vec<String>, String> {
    if !is_valid_group(group) {
        return Err(format!("未知的选项分组：{group}"));
    }
    let mut clean: Vec<String> = Vec::new();
    for raw in values {
        let v = raw.trim().to_string();
        if v.is_empty() {
            continue;
        }
        if v.chars().count() > 20 {
            return Err(format!("选项「{v}」超过 20 个字符"));
        }
        if !clean.contains(&v) {
            clean.push(v);
        }
    }
    if clean.is_empty() {
        return Err("至少保留一个选项".into());
    }
    if clean.len() > 50 {
        return Err("每组最多 50 个选项".into());
    }
    let tx = conn.transaction().map_err(e2s)?;
    tx.execute(
        "DELETE FROM option_items WHERE group_key = ?1",
        params![group],
    )
    .map_err(e2s)?;
    for (i, value) in clean.iter().enumerate() {
        tx.execute(
            "INSERT INTO option_items (group_key, value, sort_order) VALUES (?1, ?2, ?3)",
            params![group, value, i as i64],
        )
        .map_err(e2s)?;
    }
    tx.commit().map_err(e2s)?;
    Ok(clean)
}

pub fn reset_group(conn: &mut Connection, group: &str) -> Result<Vec<String>, String> {
    let defaults = default_values(group).ok_or_else(|| format!("未知的选项分组：{group}"))?;
    save_group(conn, group, &defaults)
}

/// Excel 导入校验用的一组字段选项
pub struct FieldOptions {
    pub audit_type: Vec<String>,
    pub project_status: Vec<String>,
    pub issue_category: Vec<String>,
    pub issue_status: Vec<String>,
    pub plan_level: Vec<String>,
    pub plan_status: Vec<String>,
    pub reg_category: Vec<String>,
    /// 固定为「是 / 否」，不开放配置
    pub yes_no: Vec<String>,
}

impl FieldOptions {
    pub fn load(conn: &Connection) -> Result<Self, String> {
        Ok(Self {
            audit_type: load_group(conn, "auditType")?,
            project_status: load_group(conn, "projectStatus")?,
            issue_category: load_group(conn, "issueCategory")?,
            issue_status: load_group(conn, "issueStatus")?,
            plan_level: load_group(conn, "planLevel")?,
            plan_status: load_group(conn, "planStatus")?,
            reg_category: load_group(conn, "regCategory")?,
            yes_no: YES_NO.iter().map(|s| s.to_string()).collect(),
        })
    }
}
