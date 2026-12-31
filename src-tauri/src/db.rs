use crate::models::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS projects (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  seq TEXT NOT NULL DEFAULT '',
  name TEXT NOT NULL,
  report_no TEXT NOT NULL DEFAULT '',
  business_mode TEXT NOT NULL DEFAULT '',
  audit_type TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT '',
  audited TEXT NOT NULL DEFAULT '',
  manager TEXT NOT NULL DEFAULT '',
  accountant TEXT NOT NULL DEFAULT '',
  chief TEXT NOT NULL DEFAULT '',
  plan_id INTEGER,
  contract_amount INTEGER,
  settlement_amount INTEGER,
  mgmt_fee_rate TEXT NOT NULL DEFAULT '',
  mgmt_fee_payable INTEGER,
  salary_payable INTEGER,
  paid_total INTEGER,
  book_profit INTEGER,
  profit_loss INTEGER,
  risk_deposit_payable INTEGER,
  risk_deposit_paid INTEGER,
  handover_date TEXT NOT NULL DEFAULT '',
  report_date TEXT NOT NULL DEFAULT '',
  submit_date TEXT NOT NULL DEFAULT '',
  decision_date TEXT NOT NULL DEFAULT '',
  remark TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS plans (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  plan_level TEXT NOT NULL DEFAULT '',
  audit_type TEXT NOT NULL DEFAULT '',
  audited_unit TEXT NOT NULL DEFAULT '',
  owner TEXT NOT NULL DEFAULT '',
  start_date TEXT NOT NULL DEFAULT '',
  end_date TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT '',
  remark TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS issues (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  description TEXT NOT NULL,
  category TEXT NOT NULL DEFAULT '',
  unit TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT '',
  found_date TEXT NOT NULL DEFAULT '',
  due_date TEXT NOT NULL DEFAULT '',
  close_date TEXT NOT NULL DEFAULT '',
  remark TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS regulations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  category TEXT NOT NULL DEFAULT '',
  doc_no TEXT NOT NULL DEFAULT '',
  summary TEXT NOT NULL DEFAULT '',
  url TEXT NOT NULL DEFAULT '',
  updated_date TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
"#;

fn e2s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// v2：应用设置（键值对，如自动备份间隔）
const SCHEMA_V2: &str = r#"
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL DEFAULT ''
);
"#;

/// v6：工作项目（名称唯一，关联本机文件夹）
const SCHEMA_V6: &str = r#"
CREATE TABLE IF NOT EXISTS work_projects (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  year TEXT NOT NULL DEFAULT '',
  name TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT '',
  owner TEXT NOT NULL DEFAULT '',
  start_date TEXT NOT NULL DEFAULT '',
  end_date TEXT NOT NULL DEFAULT '',
  folder_path TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
"#;

/// 口径：问题去重键 = 问题描述 + 责任单位
pub fn issue_key(description: &str, unit: &str) -> String {
    format!("{}||{}", description.trim(), unit.trim())
}

/// 计划级别归一化：空值按「集团级」处理（与前端展示口径一致）
pub fn normalize_plan_level(level: &str) -> &str {
    if level.trim().is_empty() {
        "集团级"
    } else {
        level.trim()
    }
}

/// 口径：计划去重键 = 计划名称 + 计划级别（同级同名唯一，集团级与公司级可同名）
pub fn plan_key(name: &str, level: &str) -> String {
    format!("{}||{}", name.trim(), normalize_plan_level(level))
}

pub fn open(db_path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(db_path).map_err(|e| format!("打开数据库失败：{e}"))?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")
        .map_err(|e| format!("初始化数据库失败：{e}"))?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<(), String> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| format!("读取数据库版本失败：{e}"))?;
    if version < 1 {
        conn.execute_batch(SCHEMA_V1)
            .map_err(|e| format!("创建数据表失败：{e}"))?;
        conn.execute_batch("PRAGMA user_version = 1;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    if version < 2 {
        conn.execute_batch(SCHEMA_V2)
            .map_err(|e| format!("创建设置表失败：{e}"))?;
        conn.execute_batch("PRAGMA user_version = 2;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    if version < 3 {
        crate::options::ensure_schema(conn)?;
        conn.execute_batch("PRAGMA user_version = 3;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    if version < 4 {
        // v4：四类数据增加「年度」；审计计划增加「所属公司级计划」关联
        for sql in [
            "ALTER TABLE projects ADD COLUMN year TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE issues ADD COLUMN year TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE plans ADD COLUMN year TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE regulations ADD COLUMN year TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE plans ADD COLUMN parent_id INTEGER",
        ] {
            conn.execute_batch(sql)
                .map_err(|e| format!("升级数据表失败：{e}"))?;
        }
        backfill_years(conn)?;
        conn.execute_batch("PRAGMA user_version = 4;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    if version < 5 {
        // v5：计划/问题/法规增加系统序号（审计项目沿用已有 seq 列），旧数据按 id 顺序补号
        for sql in [
            "ALTER TABLE plans ADD COLUMN seq_no INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE issues ADD COLUMN seq_no INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE regulations ADD COLUMN seq_no INTEGER NOT NULL DEFAULT 0",
        ] {
            conn.execute_batch(sql)
                .map_err(|e| format!("升级数据表失败：{e}"))?;
        }
        fill_missing_seq_no(conn)?;
        backfill_project_seq(conn)?;
        conn.execute_batch("PRAGMA user_version = 5;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    if version < 6 {
        // v6：新增「工作项目」模块
        conn.execute_batch(SCHEMA_V6)
            .map_err(|e| format!("创建工作项目表失败：{e}"))?;
        conn.execute_batch("PRAGMA user_version = 6;")
            .map_err(|e| format!("写入数据库版本失败：{e}"))?;
    }
    Ok(())
}

/// 从文本中提取 4 位年份（1900–2099），用于按日期字段推断「年度」
pub fn year_of(v: &str) -> String {
    let bytes = v.as_bytes();
    let is_digit = |b: u8| b.is_ascii_digit();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if is_digit(bytes[i])
            && is_digit(bytes[i + 1])
            && is_digit(bytes[i + 2])
            && is_digit(bytes[i + 3])
        {
            if let Some(s) = v.get(i..i + 4) {
                if s.starts_with("19") || s.starts_with("20") {
                    return s.to_string();
                }
            }
            while i < bytes.len() && is_digit(bytes[i]) {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    String::new()
}

/// 旧数据兼容：按各表日期字段优先级回填为空的「年度」
pub fn backfill_years(conn: &Connection) -> Result<(), String> {
    let tables: [(&str, &[&str]); 4] = [
        ("projects", &["report_date", "submit_date", "decision_date", "handover_date"]),
        ("issues", &["found_date", "due_date", "close_date"]),
        ("plans", &["start_date", "end_date"]),
        ("regulations", &["updated_date"]),
    ];
    for (table, date_cols) in tables {
        let cols_sql = date_cols.join(", ");
        let select_sql = format!("SELECT id, {cols_sql} FROM {table} WHERE year = '' OR year IS NULL");
        let rows: Vec<(i64, Vec<String>)> = {
            let mut stmt = conn
                .prepare(&select_sql)
                .map_err(|e| format!("回填年度失败：{e}"))?;
            let mapped = stmt
                .query_map([], |r| {
                    let id: i64 = r.get(0)?;
                    let mut vals = Vec::with_capacity(date_cols.len());
                    for idx in 0..date_cols.len() {
                        vals.push(r.get::<_, String>(idx + 1)?);
                    }
                    Ok((id, vals))
                })
                .map_err(|e| format!("回填年度失败：{e}"))?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(e2s)?);
            }
            out
        };
        for (id, vals) in rows {
            let year = vals
                .iter()
                .map(|v| year_of(v))
                .find(|y| !y.is_empty())
                .unwrap_or_default();
            if !year.is_empty() {
                conn.execute(
                    &format!("UPDATE {table} SET year = ?1 WHERE id = ?2"),
                    params![year, id],
                )
                .map_err(|e| format!("回填年度失败：{e}"))?;
            }
        }
    }
    Ok(())
}

/* ---------------- 序号 ---------------- */

/// 为缺少序号的计划/问题/法规按 id 顺序补号（v5 迁移与旧备份恢复共用）
pub fn fill_missing_seq_no(conn: &Connection) -> Result<(), String> {
    for table in ["plans", "issues", "regulations"] {
        let mut next: i64 = conn
            .query_row(
                &format!("SELECT COALESCE(MAX(seq_no), 0) FROM {table}"),
                [],
                |r| r.get(0),
            )
            .map_err(|e| format!("补写序号失败：{e}"))?;
        let ids: Vec<i64> = {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT id FROM {table} WHERE seq_no <= 0 ORDER BY id ASC"
                ))
                .map_err(|e| format!("补写序号失败：{e}"))?;
            let rows = stmt
                .query_map([], |r| r.get::<_, i64>(0))
                .map_err(|e| format!("补写序号失败：{e}"))?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row.map_err(e2s)?);
            }
            out
        };
        for id in ids {
            next += 1;
            conn.execute(
                &format!("UPDATE {table} SET seq_no = ?1 WHERE id = ?2"),
                params![next, id],
            )
            .map_err(|e| format!("补写序号失败：{e}"))?;
        }
    }
    Ok(())
}

/// 审计项目序号为空时从当前最大数字序号往后补号，已有值保持不变
pub fn backfill_project_seq(conn: &Connection) -> Result<(), String> {
    let mut next: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(CAST(seq AS INTEGER)), 0) FROM projects",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map_err(|e| format!("补写序号失败：{e}"))?;
    let rows: Vec<(i64, String)> = {
        let mut stmt = conn
            .prepare("SELECT id, seq FROM projects ORDER BY id ASC")
            .map_err(|e| format!("补写序号失败：{e}"))?;
        let mapped = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| format!("补写序号失败：{e}"))?;
        let mut out = Vec::new();
        for row in mapped {
            out.push(row.map_err(e2s)?);
        }
        out
    };
    for (id, seq) in rows {
        let trimmed = seq.trim();
        if trimmed.is_empty() {
            next += 1;
            conn.execute(
                "UPDATE projects SET seq = ?1 WHERE id = ?2",
                params![next.to_string(), id],
            )
            .map_err(|e| format!("补写序号失败：{e}"))?;
        } else if let Ok(n) = trimmed.parse::<i64>() {
            next = next.max(n);
        }
    }
    Ok(())
}

/// 计划/问题/法规的下一个序号（当前最大号 +1）
fn next_seq_no(conn: &Connection, table: &str) -> Result<i64, String> {
    conn.query_row(
        &format!("SELECT COALESCE(MAX(seq_no), 0) + 1 FROM {table}"),
        [],
        |r| r.get(0),
    )
    .map_err(|e| format!("生成序号失败：{e}"))
}

/// 审计项目的下一个序号：取「最大数字序号」与「记录数」的较大值 +1，非数字序号不计入
fn next_project_seq(conn: &Connection) -> Result<String, String> {
    let max_numeric: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(CAST(seq AS INTEGER)), 0) FROM projects",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("生成序号失败：{e}"))?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
        .map_err(|e| format!("生成序号失败：{e}"))?;
    Ok((max_numeric.max(count) + 1).to_string())
}

/* ---------------- 查询 ---------------- */
pub fn load_all(conn: &Connection) -> Result<AllData, String> {
    let projects = load_projects(conn)?;
    let issues = load_issues(conn)?;
    let plans = load_plans(conn)?;
    let regulations = load_regulations(conn)?;
    let work_projects = load_work_projects(conn)?;
    Ok(AllData {
        projects,
        issues,
        plans,
        regulations,
        work_projects,
    })
}

fn load_projects(conn: &Connection) -> Result<Vec<Project>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, seq, name, report_no, business_mode, audit_type, status, audited, manager, accountant, chief,
                    plan_id, contract_amount, settlement_amount, mgmt_fee_rate, mgmt_fee_payable, salary_payable,
                    paid_total, book_profit, profit_loss, risk_deposit_payable, risk_deposit_paid,
                    handover_date, report_date, submit_date, decision_date, remark, year
             FROM projects ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Project {
                id: r.get("id")?,
                year: r.get("year")?,
                seq: r.get("seq")?,
                name: r.get("name")?,
                report_no: r.get("report_no")?,
                business_mode: r.get("business_mode")?,
                audit_type: r.get("audit_type")?,
                status: r.get("status")?,
                audited: r.get("audited")?,
                manager: r.get("manager")?,
                accountant: r.get("accountant")?,
                chief: r.get("chief")?,
                plan_id: r.get("plan_id")?,
                contract_amount: r.get("contract_amount")?,
                settlement_amount: r.get("settlement_amount")?,
                mgmt_fee_rate: r.get("mgmt_fee_rate")?,
                mgmt_fee_payable: r.get("mgmt_fee_payable")?,
                salary_payable: r.get("salary_payable")?,
                paid_total: r.get("paid_total")?,
                book_profit: r.get("book_profit")?,
                profit_loss: r.get("profit_loss")?,
                risk_deposit_payable: r.get("risk_deposit_payable")?,
                risk_deposit_paid: r.get("risk_deposit_paid")?,
                handover_date: r.get("handover_date")?,
                report_date: r.get("report_date")?,
                submit_date: r.get("submit_date")?,
                decision_date: r.get("decision_date")?,
                remark: r.get("remark")?,
            })
        })
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    Ok(out)
}

fn load_issues(conn: &Connection) -> Result<Vec<Issue>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, description, category, unit, status, found_date, due_date, close_date, remark, year, seq_no
             FROM issues ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Issue {
                id: r.get("id")?,
                year: r.get("year")?,
                seq_no: r.get("seq_no")?,
                description: r.get("description")?,
                category: r.get("category")?,
                unit: r.get("unit")?,
                status: r.get("status")?,
                found_date: r.get("found_date")?,
                due_date: r.get("due_date")?,
                close_date: r.get("close_date")?,
                remark: r.get("remark")?,
            })
        })
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    Ok(out)
}

fn load_plans(conn: &Connection) -> Result<Vec<Plan>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, plan_level, audit_type, audited_unit, owner, start_date, end_date, status, remark, year, parent_id, seq_no
             FROM plans ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Plan {
                id: r.get("id")?,
                year: r.get("year")?,
                seq_no: r.get("seq_no")?,
                name: r.get("name")?,
                level: r.get("plan_level")?,
                parent_id: r.get("parent_id")?,
                audit_type: r.get("audit_type")?,
                audited_unit: r.get("audited_unit")?,
                owner: r.get("owner")?,
                start_date: r.get("start_date")?,
                end_date: r.get("end_date")?,
                status: r.get("status")?,
                remark: r.get("remark")?,
            })
        })
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    Ok(out)
}

fn load_regulations(conn: &Connection) -> Result<Vec<Regulation>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, category, doc_no, summary, url, updated_date, year, seq_no
             FROM regulations ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Regulation {
                id: r.get("id")?,
                year: r.get("year")?,
                seq_no: r.get("seq_no")?,
                title: r.get("title")?,
                category: r.get("category")?,
                doc_no: r.get("doc_no")?,
                summary: r.get("summary")?,
                url: r.get("url")?,
                updated_date: r.get("updated_date")?,
            })
        })
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    Ok(out)
}

fn load_work_projects(conn: &Connection) -> Result<Vec<WorkProject>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, year, name, status, owner, start_date, end_date, folder_path
             FROM work_projects ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(WorkProject {
                id: r.get("id")?,
                year: r.get("year")?,
                name: r.get("name")?,
                status: r.get("status")?,
                owner: r.get("owner")?,
                start_date: r.get("start_date")?,
                end_date: r.get("end_date")?,
                folder_path: r.get("folder_path")?,
            })
        })
        .map_err(e2s)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(e2s)?);
    }
    Ok(out)
}

/* ---------------- 项目 ---------------- */

pub fn insert_project(conn: &Connection, p: &Project) -> Result<i64, String> {
    // 序号留空时自动接号，避免手工录入出现空号
    let generated;
    let seq: &str = if p.seq.trim().is_empty() {
        generated = next_project_seq(conn)?;
        &generated
    } else {
        p.seq.as_str()
    };
    conn.execute(
        "INSERT INTO projects (seq, name, report_no, business_mode, audit_type, status, audited, manager, accountant,
            chief, plan_id, contract_amount, settlement_amount, mgmt_fee_rate, mgmt_fee_payable, salary_payable,
            paid_total, book_profit, profit_loss, risk_deposit_payable, risk_deposit_paid, handover_date,
            report_date, submit_date, decision_date, remark, year)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27)",
        params![
            seq,
            p.name,
            p.report_no,
            p.business_mode,
            p.audit_type,
            p.status,
            p.audited,
            p.manager,
            p.accountant,
            p.chief,
            p.plan_id,
            p.contract_amount,
            p.settlement_amount,
            p.mgmt_fee_rate,
            p.mgmt_fee_payable,
            p.salary_payable,
            p.paid_total,
            p.book_profit,
            p.profit_loss,
            p.risk_deposit_payable,
            p.risk_deposit_paid,
            p.handover_date,
            p.report_date,
            p.submit_date,
            p.decision_date,
            p.remark,
            p.year,
        ],
    )
    .map_err(|e| format!("保存项目失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_project(conn: &Connection, p: &Project) -> Result<(), String> {
    conn.execute(
        "UPDATE projects SET seq=CASE WHEN TRIM(?1) = '' THEN seq ELSE ?1 END, name=?2, report_no=?3, business_mode=?4, audit_type=?5, status=?6, audited=?7,
            manager=?8, accountant=?9, chief=?10, plan_id=?11, contract_amount=?12, settlement_amount=?13,
            mgmt_fee_rate=?14, mgmt_fee_payable=?15, salary_payable=?16, paid_total=?17, book_profit=?18,
            profit_loss=?19, risk_deposit_payable=?20, risk_deposit_paid=?21, handover_date=?22, report_date=?23,
            submit_date=?24, decision_date=?25, remark=?26, year=?27, updated_at=datetime('now','localtime')
         WHERE id=?28",
        params![
            p.seq,
            p.name,
            p.report_no,
            p.business_mode,
            p.audit_type,
            p.status,
            p.audited,
            p.manager,
            p.accountant,
            p.chief,
            p.plan_id,
            p.contract_amount,
            p.settlement_amount,
            p.mgmt_fee_rate,
            p.mgmt_fee_payable,
            p.salary_payable,
            p.paid_total,
            p.book_profit,
            p.profit_loss,
            p.risk_deposit_payable,
            p.risk_deposit_paid,
            p.handover_date,
            p.report_date,
            p.submit_date,
            p.decision_date,
            p.remark,
            p.year,
            p.id,
        ],
    )
    .map_err(|e| format!("更新项目失败：{e}"))?;
    Ok(())
}

/* ---------------- 问题 ---------------- */

pub fn insert_issue(conn: &Connection, i: &Issue) -> Result<i64, String> {
    let seq_no = next_seq_no(conn, "issues")?;
    conn.execute(
        "INSERT INTO issues (seq_no, description, category, unit, status, found_date, due_date, close_date, remark, year)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            seq_no,
            i.description,
            i.category,
            i.unit,
            i.status,
            i.found_date,
            i.due_date,
            i.close_date,
            i.remark,
            i.year
        ],
    )
    .map_err(|e| format!("保存问题失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_issue(conn: &Connection, i: &Issue) -> Result<(), String> {
    conn.execute(
        "UPDATE issues SET description=?1, category=?2, unit=?3, status=?4, found_date=?5, due_date=?6,
            close_date=?7, remark=?8, year=?9, updated_at=datetime('now','localtime')
         WHERE id=?10",
        params![
            i.description,
            i.category,
            i.unit,
            i.status,
            i.found_date,
            i.due_date,
            i.close_date,
            i.remark,
            i.year,
            i.id
        ],
    )
    .map_err(|e| format!("更新问题失败：{e}"))?;
    Ok(())
}

/* ---------------- 计划 ---------------- */

pub fn insert_plan(conn: &Connection, p: &Plan) -> Result<i64, String> {
    // 序号优先沿用传入值（「同步为另一级别计划」保持原序号），未指定时自动接号
    let seq_no = if p.seq_no > 0 {
        p.seq_no
    } else {
        next_seq_no(conn, "plans")?
    };
    conn.execute(
        "INSERT INTO plans (seq_no, name, plan_level, audit_type, audited_unit, owner, start_date, end_date, status, remark, year, parent_id)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            seq_no,
            p.name,
            p.level,
            p.audit_type,
            p.audited_unit,
            p.owner,
            p.start_date,
            p.end_date,
            p.status,
            p.remark,
            p.year,
            p.parent_id
        ],
    )
    .map_err(|e| format!("保存计划失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_plan(conn: &Connection, p: &Plan) -> Result<(), String> {
    conn.execute(
        "UPDATE plans SET name=?1, plan_level=?2, audit_type=?3, audited_unit=?4, owner=?5, start_date=?6,
            end_date=?7, status=?8, remark=?9, year=?10, parent_id=?11, updated_at=datetime('now','localtime')
         WHERE id=?12",
        params![
            p.name,
            p.level,
            p.audit_type,
            p.audited_unit,
            p.owner,
            p.start_date,
            p.end_date,
            p.status,
            p.remark,
            p.year,
            p.parent_id,
            p.id
        ],
    )
    .map_err(|e| format!("更新计划失败：{e}"))?;
    Ok(())
}

/* ---------------- 法规 ---------------- */

pub fn insert_regulation(conn: &Connection, r: &Regulation) -> Result<i64, String> {
    let seq_no = next_seq_no(conn, "regulations")?;
    conn.execute(
        "INSERT INTO regulations (seq_no, title, category, doc_no, summary, url, updated_date, year)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            seq_no,
            r.title,
            r.category,
            r.doc_no,
            r.summary,
            r.url,
            r.updated_date,
            r.year
        ],
    )
    .map_err(|e| format!("保存法规失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_regulation(conn: &Connection, r: &Regulation) -> Result<(), String> {
    conn.execute(
        "UPDATE regulations SET title=?1, category=?2, doc_no=?3, summary=?4, url=?5, updated_date=?6,
            year=?7, updated_at=datetime('now','localtime')
         WHERE id=?8",
        params![r.title, r.category, r.doc_no, r.summary, r.url, r.updated_date, r.year, r.id],
    )
    .map_err(|e| format!("更新法规失败：{e}"))?;
    Ok(())
}

/* ---------------- 工作项目 ---------------- */

/// 工作项目状态固定三档，空值按默认「筹备中」处理，非法值直接拒绝
fn normalize_work_project_status(status: &str) -> Result<String, String> {
    let s = status.trim();
    let value = if s.is_empty() { WORK_PROJECT_STATUS[0] } else { s };
    if !WORK_PROJECT_STATUS.contains(&value) {
        return Err(format!("不支持的工作项目状态：{s}"));
    }
    Ok(value.to_string())
}

fn insert_work_project(conn: &Connection, w: &WorkProject, status: &str) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO work_projects (year, name, status, owner, start_date, end_date, folder_path)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            w.year,
            w.name,
            status,
            w.owner,
            w.start_date,
            w.end_date,
            w.folder_path
        ],
    )
    .map_err(|e| format!("保存工作项目失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

fn update_work_project(conn: &Connection, w: &WorkProject, status: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE work_projects SET year=?1, name=?2, status=?3, owner=?4, start_date=?5, end_date=?6,
            folder_path=?7, updated_at=datetime('now','localtime')
         WHERE id=?8",
        params![
            w.year,
            w.name,
            status,
            w.owner,
            w.start_date,
            w.end_date,
            w.folder_path,
            w.id
        ],
    )
    .map_err(|e| format!("更新工作项目失败：{e}"))?;
    Ok(())
}

pub fn set_work_project_status(conn: &mut Connection, id: i64, status: &str) -> Result<(), String> {
    let status = normalize_work_project_status(status)?;
    let tx = conn.transaction().map_err(e2s)?;
    tx.execute(
        "UPDATE work_projects SET status=?1, updated_at=datetime('now','localtime') WHERE id=?2",
        params![status, id],
    )
    .map_err(|e| format!("切换状态失败：{e}"))?;
    tx.commit().map_err(e2s)?;
    Ok(())
}

/* ---------------- 带事务的保存 ---------------- */

/// 计划状态自动同步：仅当计划下关联项目全部「已完成」时，才把计划置为已完成
fn mark_plans_completed_impl(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE plans SET status='已完成', updated_at=datetime('now','localtime')
         WHERE status <> '已完成' AND id IN (
            SELECT plan_id FROM projects
            WHERE plan_id IS NOT NULL
            GROUP BY plan_id
            HAVING SUM(CASE WHEN status <> '已完成' THEN 1 ELSE 0 END) = 0
         )",
        [],
    )
    .map_err(|e| format!("同步计划状态失败：{e}"))?;
    // 子计划随项目完成而完成后，继续向上联动其所属公司级计划
    let parent_ids: Vec<i64> = {
        let mut stmt = conn
            .prepare("SELECT DISTINCT parent_id FROM plans WHERE parent_id IS NOT NULL")
            .map_err(|e| format!("同步计划状态失败：{e}"))?;
        let rows = stmt
            .query_map([], |r| r.get::<_, i64>(0))
            .map_err(|e| format!("同步计划状态失败：{e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(e2s)?);
        }
        out
    };
    for pid in parent_ids {
        sync_plan_parent_impl(conn, pid)?;
    }
    Ok(())
}

/// 计划包含联动：公司级计划下关联的集团级计划全部完成时，自动把公司级计划置为已完成
fn sync_plan_parent_impl(conn: &Connection, parent_id: i64) -> Result<(), String> {
    let statuses: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT status FROM plans WHERE parent_id = ?1")
            .map_err(|e| format!("同步计划状态失败：{e}"))?;
        let rows = stmt
            .query_map(params![parent_id], |r| r.get::<_, String>(0))
            .map_err(|e| format!("同步计划状态失败：{e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(e2s)?);
        }
        out
    };
    if statuses.is_empty() || !statuses.iter().all(|s| s == "已完成") {
        return Ok(());
    }
    conn.execute(
        "UPDATE plans SET status='已完成', updated_at=datetime('now','localtime')
         WHERE id=?1 AND status <> '已完成'",
        params![parent_id],
    )
    .map_err(|e| format!("同步计划状态失败：{e}"))?;
    Ok(())
}

pub fn mark_plans_completed(conn: &Connection) -> Result<(), String> {
    mark_plans_completed_impl(conn)
}

/// 新增/编辑保存前的名称查重：同模块内除自身外不允许重名（编辑时由 id 排除自身）
fn ensure_unique(
    conn: &Connection,
    check_sql: &str,
    params: &[&dyn rusqlite::ToSql],
    message: &str,
) -> Result<(), String> {
    let dup: bool = conn
        .query_row(check_sql, params, |r| r.get(0))
        .map_err(e2s)?;
    if dup {
        return Err(message.to_string());
    }
    Ok(())
}

pub fn save_project(conn: &mut Connection, p: &Project) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
    // 项目按名称查重（全表，不限年度）
    ensure_unique(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM projects WHERE TRIM(name) = TRIM(?1) AND id <> ?2)",
        &[&p.name, &p.id],
        &format!("已存在同名审计项目「{}」，请修改名称后再保存", p.name.trim()),
    )?;
    let id = if p.id > 0 {
        update_project(&tx, p)?;
        p.id
    } else {
        insert_project(&tx, p)?
    };
    mark_plans_completed_impl(&tx)?;
    tx.commit().map_err(e2s)?;
    Ok(id)
}

pub fn save_issue(conn: &mut Connection, i: &Issue) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
    // 问题按「问题描述 + 责任单位」查重，与导入去重口径一致
    ensure_unique(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM issues WHERE TRIM(description) = TRIM(?1) AND TRIM(unit) = TRIM(?2) AND id <> ?3)",
        &[&i.description, &i.unit, &i.id],
        "已存在「问题描述 + 责任单位」相同的整改问题，请核对后再保存",
    )?;
    let id = if i.id > 0 {
        update_issue(&tx, i)?;
        i.id
    } else {
        insert_issue(&tx, i)?
    };
    tx.commit().map_err(e2s)?;
    Ok(id)
}

pub fn save_plan(conn: &mut Connection, p: &Plan) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
    // 计划按「同级别 + 名称」查重（不限年度，空级别按集团级处理，与 plan_key 口径一致）
    let level = normalize_plan_level(&p.level);
    ensure_unique(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM plans WHERE TRIM(name) = TRIM(?1)
            AND IFNULL(NULLIF(TRIM(plan_level), ''), '集团级') = ?2 AND id <> ?3)",
        &[&p.name, &level, &p.id],
        &format!("已存在同名{level}计划「{}」，请修改名称后再保存", p.name.trim()),
    )?;
    let id = if p.id > 0 {
        update_plan(&tx, p)?;
        p.id
    } else {
        insert_plan(&tx, p)?
    };
    // 计划包含联动：保存后检查其所属公司级计划是否可由子计划状态自动完成
    if let Some(parent_id) = p.parent_id {
        sync_plan_parent_impl(&tx, parent_id)?;
    }
    tx.commit().map_err(e2s)?;
    Ok(id)
}

pub fn save_regulation(conn: &mut Connection, r: &Regulation) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
    // 法规按标题查重（全表，不限年度）
    ensure_unique(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM regulations WHERE TRIM(title) = TRIM(?1) AND id <> ?2)",
        &[&r.title, &r.id],
        &format!("已存在同名法规制度「{}」，请修改标题后再保存", r.title.trim()),
    )?;
    let id = if r.id > 0 {
        update_regulation(&tx, r)?;
        r.id
    } else {
        insert_regulation(&tx, r)?
    };
    tx.commit().map_err(e2s)?;
    Ok(id)
}

pub fn save_work_project(conn: &mut Connection, w: &WorkProject) -> Result<i64, String> {
    if w.name.trim().is_empty() {
        return Err("请填写项目名称".into());
    }
    let status = normalize_work_project_status(&w.status)?;
    let tx = conn.transaction().map_err(e2s)?;
    // 工作项目按名称查重（全表，不限年度）
    ensure_unique(
        &tx,
        "SELECT EXISTS(SELECT 1 FROM work_projects WHERE TRIM(name) = TRIM(?1) AND id <> ?2)",
        &[&w.name, &w.id],
        &format!("已存在同名工作项目「{}」，请修改名称后再保存", w.name.trim()),
    )?;
    let id = if w.id > 0 {
        update_work_project(&tx, w, &status)?;
        w.id
    } else {
        insert_work_project(&tx, w, &status)?
    };
    tx.commit().map_err(e2s)?;
    Ok(id)
}

/* ---------------- 删除 / 一键办结 ---------------- */

pub fn delete_record(conn: &mut Connection, table: &str, id: i64) -> Result<(), String> {
    delete_records(conn, table, &[id])
}

/// 批量删除：单事务内逐条删除；删计划时解除项目与子计划关联，规则与单条删除一致
pub fn delete_records(conn: &mut Connection, table: &str, ids: &[i64]) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }
    let sql = match table {
        "projects" => "DELETE FROM projects WHERE id = ?1",
        "issues" => "DELETE FROM issues WHERE id = ?1",
        "plans" => "DELETE FROM plans WHERE id = ?1",
        "regulations" => "DELETE FROM regulations WHERE id = ?1",
        "workProjects" => "DELETE FROM work_projects WHERE id = ?1",
        _ => return Err(format!("未知的数据类型：{table}")),
    };
    let tx = conn.transaction().map_err(e2s)?;
    let mut parents: HashSet<i64> = HashSet::new();
    for &id in ids {
        if table == "plans" {
            // 记录所属公司级计划，删除完成后统一判断是否需要联动置为已完成
            let parent_id = tx
                .query_row(
                    "SELECT parent_id FROM plans WHERE id = ?1",
                    params![id],
                    |r| r.get::<_, Option<i64>>(0),
                )
                .optional()
                .map_err(|e| format!("读取计划关联失败：{e}"))?
                .flatten();
            if let Some(pid) = parent_id {
                parents.insert(pid);
            }
            tx.execute("UPDATE projects SET plan_id = NULL WHERE plan_id = ?1", params![id])
                .map_err(|e| format!("解除项目关联失败：{e}"))?;
            tx.execute("UPDATE plans SET parent_id = NULL WHERE parent_id = ?1", params![id])
                .map_err(|e| format!("解除计划关联失败：{e}"))?;
        }
        tx.execute(sql, params![id])
            .map_err(|e| format!("删除失败：{e}"))?;
    }
    for pid in parents {
        // 父计划本身也在本次删除范围内时无需再同步状态
        if ids.contains(&pid) {
            continue;
        }
        sync_plan_parent_impl(&tx, pid)?;
    }
    tx.commit().map_err(e2s)?;
    Ok(())
}

pub fn close_issue(conn: &mut Connection, id: i64) -> Result<(), String> {
    let tx = conn.transaction().map_err(e2s)?;
    tx.execute(
        "UPDATE issues SET status='已销号', close_date=date('now','localtime'),
            updated_at=datetime('now','localtime') WHERE id=?1",
        params![id],
    )
    .map_err(|e| format!("销号失败：{e}"))?;
    tx.commit().map_err(e2s)?;
    Ok(())
}

pub fn close_project(conn: &mut Connection, id: i64) -> Result<(), String> {
    let tx = conn.transaction().map_err(e2s)?;
    tx.execute(
        "UPDATE projects SET status='已完成', updated_at=datetime('now','localtime') WHERE id=?1",
        params![id],
    )
    .map_err(|e| format!("标记完成失败：{e}"))?;
    mark_plans_completed_impl(&tx)?;
    tx.commit().map_err(e2s)?;
    Ok(())
}

/// 批量销号：所选问题一次性置为「已销号」，销号日期记为当天
pub fn close_issues(conn: &mut Connection, ids: &[i64]) -> Result<(), String> {
    let tx = conn.transaction().map_err(e2s)?;
    for id in ids {
        tx.execute(
            "UPDATE issues SET status='已销号', close_date=date('now','localtime'),
                updated_at=datetime('now','localtime') WHERE id=?1",
            params![id],
        )
        .map_err(|e| format!("销号失败：{e}"))?;
    }
    tx.commit().map_err(e2s)?;
    Ok(())
}

/* ---------------- Excel 导入辅助 ---------------- */

#[derive(Debug, Default)]
pub struct ExistingKeys {
    pub project_names: HashSet<String>,
    pub plan_keys: HashSet<String>,
    pub issue_keys: HashSet<String>,
    pub regulation_titles: HashSet<String>,
}

pub fn existing_keys(conn: &Connection) -> Result<ExistingKeys, String> {
    let mut out = ExistingKeys::default();

    let mut stmt = conn.prepare("SELECT name FROM projects").map_err(e2s)?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(e2s)?;
    for row in rows {
        out.project_names.insert(row.map_err(e2s)?.trim().to_string());
    }

    let mut stmt = conn.prepare("SELECT name, plan_level FROM plans").map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
            ))
        })
        .map_err(e2s)?;
    for row in rows {
        let (name, level) = row.map_err(e2s)?;
        out.plan_keys.insert(plan_key(&name, &level));
    }

    let mut stmt = conn
        .prepare("SELECT description, unit FROM issues")
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(issue_key(
                &r.get::<_, String>(0)?,
                &r.get::<_, String>(1)?,
            ))
        })
        .map_err(e2s)?;
    for row in rows {
        out.issue_keys.insert(row.map_err(e2s)?);
    }

    let mut stmt = conn.prepare("SELECT title FROM regulations").map_err(e2s)?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(e2s)?;
    for row in rows {
        out.regulation_titles
            .insert(row.map_err(e2s)?.trim().to_string());
    }

    Ok(out)
}

/// 计划「名称 + 级别」→ id 映射（计划导入去重用）
pub fn plan_key_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn
        .prepare("SELECT id, name, plan_level FROM plans")
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(e2s)?;
    for row in rows {
        let (id, name, level) = row.map_err(e2s)?;
        map.insert(plan_key(&name, &level), id);
    }
    Ok(map)
}

/// 计划名称 → id 映射：两级计划同名时优先取「公司级」，没有公司级再取集团级
/// （用于项目导入「所属计划」等只有名称的关联匹配）
pub fn plan_name_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    // 公司级排前，配合 or_insert 实现公司级优先
    let mut stmt = conn
        .prepare(
            "SELECT id, name FROM plans ORDER BY
                CASE WHEN IFNULL(NULLIF(TRIM(plan_level), ''), '集团级') = '公司级' THEN 0 ELSE 1 END,
                id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(e2s)?;
    for row in rows {
        let (id, name) = row.map_err(e2s)?;
        map.entry(name.trim().to_string()).or_insert(id);
    }
    Ok(map)
}

/// 公司级计划名称 → id 映射（计划导入「所属公司级计划」父级回填用）
pub fn company_plan_name_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn
        .prepare(
            "SELECT id, name FROM plans
             WHERE IFNULL(NULLIF(TRIM(plan_level), ''), '集团级') = '公司级'",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(e2s)?;
    for row in rows {
        let (id, name) = row.map_err(e2s)?;
        map.insert(name.trim().to_string(), id);
    }
    Ok(map)
}

pub fn project_name_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn.prepare("SELECT id, name FROM projects").map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(e2s)?;
    for row in rows {
        let (id, name) = row.map_err(e2s)?;
        map.insert(name.trim().to_string(), id);
    }
    Ok(map)
}

pub fn issue_key_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn
        .prepare("SELECT id, description, unit FROM issues")
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(e2s)?;
    for row in rows {
        let (id, desc, unit) = row.map_err(e2s)?;
        map.insert(issue_key(&desc, &unit), id);
    }
    Ok(map)
}

pub fn regulation_title_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn.prepare("SELECT id, title FROM regulations").map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(e2s)?;
    for row in rows {
        let (id, title) = row.map_err(e2s)?;
        map.insert(title.trim().to_string(), id);
    }
    Ok(map)
}
