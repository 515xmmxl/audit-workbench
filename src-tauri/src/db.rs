use crate::models::*;
use rusqlite::{params, Connection};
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

/// 口径：问题去重键 = 问题描述 + 责任单位
pub fn issue_key(description: &str, unit: &str) -> String {
    format!("{}||{}", description.trim(), unit.trim())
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
    Ok(())
}

/* ---------------- 查询 ---------------- */

pub fn load_all(conn: &Connection) -> Result<AllData, String> {
    let projects = load_projects(conn)?;
    let issues = load_issues(conn)?;
    let plans = load_plans(conn)?;
    let regulations = load_regulations(conn)?;
    Ok(AllData {
        projects,
        issues,
        plans,
        regulations,
    })
}

fn load_projects(conn: &Connection) -> Result<Vec<Project>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, seq, name, report_no, business_mode, audit_type, status, audited, manager, accountant, chief,
                    plan_id, contract_amount, settlement_amount, mgmt_fee_rate, mgmt_fee_payable, salary_payable,
                    paid_total, book_profit, profit_loss, risk_deposit_payable, risk_deposit_paid,
                    handover_date, report_date, submit_date, decision_date, remark
             FROM projects ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Project {
                id: r.get("id")?,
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
            "SELECT id, description, category, unit, status, found_date, due_date, close_date, remark
             FROM issues ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Issue {
                id: r.get("id")?,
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
            "SELECT id, name, plan_level, audit_type, audited_unit, owner, start_date, end_date, status, remark
             FROM plans ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Plan {
                id: r.get("id")?,
                name: r.get("name")?,
                level: r.get("plan_level")?,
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
            "SELECT id, title, category, doc_no, summary, url, updated_date
             FROM regulations ORDER BY id ASC",
        )
        .map_err(e2s)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Regulation {
                id: r.get("id")?,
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

/* ---------------- 项目 ---------------- */

pub fn insert_project(conn: &Connection, p: &Project) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO projects (seq, name, report_no, business_mode, audit_type, status, audited, manager, accountant,
            chief, plan_id, contract_amount, settlement_amount, mgmt_fee_rate, mgmt_fee_payable, salary_payable,
            paid_total, book_profit, profit_loss, risk_deposit_payable, risk_deposit_paid, handover_date,
            report_date, submit_date, decision_date, remark)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26)",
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
        ],
    )
    .map_err(|e| format!("保存项目失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_project(conn: &Connection, p: &Project) -> Result<(), String> {
    conn.execute(
        "UPDATE projects SET seq=?1, name=?2, report_no=?3, business_mode=?4, audit_type=?5, status=?6, audited=?7,
            manager=?8, accountant=?9, chief=?10, plan_id=?11, contract_amount=?12, settlement_amount=?13,
            mgmt_fee_rate=?14, mgmt_fee_payable=?15, salary_payable=?16, paid_total=?17, book_profit=?18,
            profit_loss=?19, risk_deposit_payable=?20, risk_deposit_paid=?21, handover_date=?22, report_date=?23,
            submit_date=?24, decision_date=?25, remark=?26, updated_at=datetime('now','localtime')
         WHERE id=?27",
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
            p.id,
        ],
    )
    .map_err(|e| format!("更新项目失败：{e}"))?;
    Ok(())
}

/* ---------------- 问题 ---------------- */

pub fn insert_issue(conn: &Connection, i: &Issue) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO issues (description, category, unit, status, found_date, due_date, close_date, remark)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            i.description,
            i.category,
            i.unit,
            i.status,
            i.found_date,
            i.due_date,
            i.close_date,
            i.remark
        ],
    )
    .map_err(|e| format!("保存问题失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_issue(conn: &Connection, i: &Issue) -> Result<(), String> {
    conn.execute(
        "UPDATE issues SET description=?1, category=?2, unit=?3, status=?4, found_date=?5, due_date=?6,
            close_date=?7, remark=?8, updated_at=datetime('now','localtime')
         WHERE id=?9",
        params![
            i.description,
            i.category,
            i.unit,
            i.status,
            i.found_date,
            i.due_date,
            i.close_date,
            i.remark,
            i.id
        ],
    )
    .map_err(|e| format!("更新问题失败：{e}"))?;
    Ok(())
}

/* ---------------- 计划 ---------------- */

pub fn insert_plan(conn: &Connection, p: &Plan) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO plans (name, plan_level, audit_type, audited_unit, owner, start_date, end_date, status, remark)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            p.name,
            p.level,
            p.audit_type,
            p.audited_unit,
            p.owner,
            p.start_date,
            p.end_date,
            p.status,
            p.remark
        ],
    )
    .map_err(|e| format!("保存计划失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_plan(conn: &Connection, p: &Plan) -> Result<(), String> {
    conn.execute(
        "UPDATE plans SET name=?1, plan_level=?2, audit_type=?3, audited_unit=?4, owner=?5, start_date=?6,
            end_date=?7, status=?8, remark=?9, updated_at=datetime('now','localtime')
         WHERE id=?10",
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
            p.id
        ],
    )
    .map_err(|e| format!("更新计划失败：{e}"))?;
    Ok(())
}

/* ---------------- 法规 ---------------- */

pub fn insert_regulation(conn: &Connection, r: &Regulation) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO regulations (title, category, doc_no, summary, url, updated_date)
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![
            r.title,
            r.category,
            r.doc_no,
            r.summary,
            r.url,
            r.updated_date
        ],
    )
    .map_err(|e| format!("保存法规失败：{e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn update_regulation(conn: &Connection, r: &Regulation) -> Result<(), String> {
    conn.execute(
        "UPDATE regulations SET title=?1, category=?2, doc_no=?3, summary=?4, url=?5, updated_date=?6,
            updated_at=datetime('now','localtime')
         WHERE id=?7",
        params![r.title, r.category, r.doc_no, r.summary, r.url, r.updated_date, r.id],
    )
    .map_err(|e| format!("更新法规失败：{e}"))?;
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
    Ok(())
}

pub fn mark_plans_completed(conn: &Connection) -> Result<(), String> {
    mark_plans_completed_impl(conn)
}

pub fn save_project(conn: &mut Connection, p: &Project) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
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
    let id = if p.id > 0 {
        update_plan(&tx, p)?;
        p.id
    } else {
        insert_plan(&tx, p)?
    };
    tx.commit().map_err(e2s)?;
    Ok(id)
}

pub fn save_regulation(conn: &mut Connection, r: &Regulation) -> Result<i64, String> {
    let tx = conn.transaction().map_err(e2s)?;
    let id = if r.id > 0 {
        update_regulation(&tx, r)?;
        r.id
    } else {
        insert_regulation(&tx, r)?
    };
    tx.commit().map_err(e2s)?;
    Ok(id)
}

/* ---------------- 删除 / 一键办结 ---------------- */

pub fn delete_record(conn: &mut Connection, table: &str, id: i64) -> Result<(), String> {
    let sql = match table {
        "projects" => "DELETE FROM projects WHERE id = ?1",
        "issues" => "DELETE FROM issues WHERE id = ?1",
        "plans" => "DELETE FROM plans WHERE id = ?1",
        "regulations" => "DELETE FROM regulations WHERE id = ?1",
        _ => return Err(format!("未知的数据类型：{table}")),
    };
    let tx = conn.transaction().map_err(e2s)?;
    // 删除计划时同时解除项目关联，避免项目残留指向已删除计划的 plan_id
    if table == "plans" {
        tx.execute("UPDATE projects SET plan_id = NULL WHERE plan_id = ?1", params![id])
            .map_err(|e| format!("解除项目关联失败：{e}"))?;
    }
    tx.execute(sql, params![id])
        .map_err(|e| format!("删除失败：{e}"))?;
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

/* ---------------- Excel 导入辅助 ---------------- */

#[derive(Debug, Default)]
pub struct ExistingKeys {
    pub project_names: HashSet<String>,
    pub plan_names: HashSet<String>,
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

    let mut stmt = conn.prepare("SELECT name FROM plans").map_err(e2s)?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(e2s)?;
    for row in rows {
        out.plan_names.insert(row.map_err(e2s)?.trim().to_string());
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

pub fn plan_name_id_map(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let mut map = HashMap::new();
    let mut stmt = conn.prepare("SELECT id, name FROM plans").map_err(e2s)?;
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
