use crate::db;
use crate::excel::Kind;
use crate::excel_parse::{
    cell_of, cell_to_string, check_enum, find_header, group_of_sheet, parse_date_field,
    parse_money_field,
};
use crate::models::*;
use crate::options::FieldOptions;
use calamine::{open_workbook_auto, Reader};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowError {
    pub row: u32,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub file_name: String,
    pub label: &'static str,
    pub new_count: usize,
    pub existing_count: usize,
    pub error_count: usize,
    pub errors: Vec<RowError>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub summary: String,
    pub inserted: usize,
    pub updated: usize,
    pub failed: usize,
}

/// 项目行携带「所属计划」名称，写入前再解析为 plan_id
struct ProjectRow {
    plan_name: String,
    data: Project,
}

/// 计划行携带「所属公司级计划」名称，写入后统一解析为 parent_id
struct PlanRow {
    parent_name: String,
    data: Plan,
}

struct ParsedData {
    file_name: String,
    projects: Vec<ProjectRow>,
    issues: Vec<Issue>,
    plans: Vec<PlanRow>,
    regulations: Vec<Regulation>,
    errors: Vec<RowError>,
}

/// 解析「年度」列；留空时按日期字段优先级推断
fn parse_year(map: &HashMap<String, usize>, row: &[String], dates: &[&str]) -> String {
    let raw = db::year_of(&cell_of(map, row, "年度"));
    if !raw.is_empty() {
        return raw;
    }
    dates
        .iter()
        .map(|d| db::year_of(d))
        .find(|y| !y.is_empty())
        .unwrap_or_default()
}

/* ---------------- 工作簿读取 ---------------- */

fn read_sheets(path: &str) -> Result<(String, Vec<(String, Vec<Vec<String>>)>), String> {
    let path_buf = std::path::Path::new(path);
    if !path_buf.exists() {
        return Err(format!("文件不存在：{path}"));
    }
    let file_name = path_buf
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("导入文件.xlsx")
        .to_string();
    let mut wb = open_workbook_auto(path_buf).map_err(|e| format!("无法打开 Excel 文件：{e}"))?;
    let names: Vec<String> = wb.sheet_names().to_vec();
    let mut sheets = Vec::new();
    for name in names {
        let range = wb
            .worksheet_range(&name)
            .map_err(|e| format!("读取工作表「{name}」失败：{e}"))?;
        let grid: Vec<Vec<String>> = range
            .rows()
            .map(|r| r.iter().map(cell_to_string).collect())
            .collect();
        sheets.push((name, grid));
    }
    Ok((file_name, sheets))
}

/* ---------------- 各类型工作表解析（返回是否属于该类型） ---------------- */

fn parse_projects(
    sheet_name: &str,
    grid: &[Vec<String>],
    opts: &FieldOptions,
    out: &mut Vec<ProjectRow>,
    errors: &mut Vec<RowError>,
) -> bool {
    let (header_idx, map) = match find_header(grid) {
        Some(v) => v,
        None => return false,
    };
    if !map.contains_key("项目名称") {
        return false;
    }
    let sheet_group = group_of_sheet(sheet_name, &opts.audit_type);
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Project::default();
        // 「序号」由系统自动接号，导入文件中的序号不写库，避免与已有序号冲突
        d.name = cell_of(&map, row, "项目名称");
        if d.name.is_empty() {
            msgs.push("项目名称不能为空".into());
        }
        d.report_no = cell_of(&map, row, "报告号");
        d.business_mode = cell_of(&map, row, "经营方式");
        d.audit_type = check_enum(
            &cell_of(&map, row, "审计类型"),
            &opts.audit_type,
            "审计类型",
            &mut msgs,
        );
        if d.audit_type.is_empty() {
            if let Some(g) = sheet_group {
                d.audit_type = g.to_string();
            }
        }
        d.status = check_enum(
            &cell_of(&map, row, "进度状态"),
            &opts.project_status,
            "进度状态",
            &mut msgs,
        );
        d.audited = check_enum(
            &cell_of(&map, row, "是否经过审计"),
            &opts.yes_no,
            "是否经过审计",
            &mut msgs,
        );
        d.manager = cell_of(&map, row, "项目经理");
        d.accountant = cell_of(&map, row, "主管会计");
        d.chief = cell_of(&map, row, "主审");
        let plan_name = cell_of(&map, row, "所属计划");
        d.contract_amount = parse_money_field(&cell_of(&map, row, "合同金额"), "合同金额", &mut msgs);
        d.settlement_amount = parse_money_field(
            &cell_of(&map, row, "含税结算金额"),
            "含税结算金额",
            &mut msgs,
        );
        d.mgmt_fee_rate = cell_of(&map, row, "管理费上缴比例");
        d.mgmt_fee_payable =
            parse_money_field(&cell_of(&map, row, "应上缴管理费"), "应上缴管理费", &mut msgs);
        d.salary_payable =
            parse_money_field(&cell_of(&map, row, "应上缴人员工资"), "应上缴人员工资", &mut msgs);
        d.paid_total = parse_money_field(
            &cell_of(&map, row, "实际上缴管理费与人员工资"),
            "实际上缴管理费与人员工资",
            &mut msgs,
        );
        d.book_profit = parse_money_field(&cell_of(&map, row, "账面利润"), "账面利润", &mut msgs);
        d.profit_loss = parse_money_field(&cell_of(&map, row, "盈亏"), "盈亏", &mut msgs);
        d.risk_deposit_payable = parse_money_field(
            &cell_of(&map, row, "应缴风险抵押金"),
            "应缴风险抵押金",
            &mut msgs,
        );
        d.risk_deposit_paid = parse_money_field(
            &cell_of(&map, row, "实缴风险抵押金"),
            "实缴风险抵押金",
            &mut msgs,
        );
        d.handover_date = parse_date_field(&cell_of(&map, row, "资料交接日期"), "资料交接日期", &mut msgs);
        d.report_date = parse_date_field(&cell_of(&map, row, "报告日期"), "报告日期", &mut msgs);
        d.submit_date = parse_date_field(&cell_of(&map, row, "上报日期"), "上报日期", &mut msgs);
        d.decision_date = parse_date_field(&cell_of(&map, row, "审计决定日期"), "审计决定日期", &mut msgs);
        d.remark = cell_of(&map, row, "备注");
        let inferred_year = {
            let dates = [
                d.report_date.as_str(),
                d.submit_date.as_str(),
                d.decision_date.as_str(),
                d.handover_date.as_str(),
            ];
            parse_year(&map, row, &dates)
        };
        d.year = inferred_year;
        if msgs.is_empty() {
            out.push(ProjectRow {
                plan_name,
                data: d,
            });
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    true
}

fn parse_issues(
    sheet_name: &str,
    grid: &[Vec<String>],
    opts: &FieldOptions,
    out: &mut Vec<Issue>,
    errors: &mut Vec<RowError>,
) -> bool {
    let (header_idx, map) = match find_header(grid) {
        Some(v) => v,
        None => return false,
    };
    if !map.contains_key("问题描述") {
        return false;
    }
    let sheet_group = group_of_sheet(sheet_name, &opts.issue_category);
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Issue::default();
        d.description = cell_of(&map, row, "问题描述");
        if d.description.is_empty() {
            msgs.push("问题描述不能为空".into());
        }
        d.category = check_enum(
            &cell_of(&map, row, "问题分类"),
            &opts.issue_category,
            "问题分类",
            &mut msgs,
        );
        if d.category.is_empty() {
            if let Some(g) = sheet_group {
                d.category = g.to_string();
            }
        }
        d.unit = cell_of(&map, row, "责任单位");
        d.status = check_enum(
            &cell_of(&map, row, "销号状态"),
            &opts.issue_status,
            "销号状态",
            &mut msgs,
        );
        d.found_date = parse_date_field(&cell_of(&map, row, "发现日期"), "发现日期", &mut msgs);
        d.due_date = parse_date_field(&cell_of(&map, row, "整改期限"), "整改期限", &mut msgs);
        d.close_date = parse_date_field(&cell_of(&map, row, "销号日期"), "销号日期", &mut msgs);
        d.remark = cell_of(&map, row, "备注");
        let inferred_year = {
            let dates = [
                d.found_date.as_str(),
                d.due_date.as_str(),
                d.close_date.as_str(),
            ];
            parse_year(&map, row, &dates)
        };
        d.year = inferred_year;
        if msgs.is_empty() {
            out.push(d);
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    true
}

fn parse_plans(
    sheet_name: &str,
    grid: &[Vec<String>],
    opts: &FieldOptions,
    out: &mut Vec<PlanRow>,
    errors: &mut Vec<RowError>,
) -> bool {
    let (header_idx, map) = match find_header(grid) {
        Some(v) => v,
        None => return false,
    };
    if !map.contains_key("计划名称") {
        return false;
    }
    let sheet_group = group_of_sheet(sheet_name, &opts.audit_type);
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Plan::default();
        d.name = cell_of(&map, row, "计划名称");
        if d.name.is_empty() {
            msgs.push("计划名称不能为空".into());
        }
        // 按文档填写的计划级别导入，留空默认「公司级」（兼容旧模板）
        d.level = check_enum(
            &cell_of(&map, row, "计划级别"),
            &opts.plan_level,
            "计划级别",
            &mut msgs,
        );
        if d.level.is_empty() {
            d.level = "公司级".to_string();
        }
        // 「所属公司级计划」仅对集团级计划生效
        let parent_name = if d.level == "集团级" {
            cell_of(&map, row, "所属公司级计划")
        } else {
            String::new()
        };
        d.audit_type = check_enum(
            &cell_of(&map, row, "审计类型"),
            &opts.audit_type,
            "审计类型",
            &mut msgs,
        );
        if d.audit_type.is_empty() {
            if let Some(g) = sheet_group {
                d.audit_type = g.to_string();
            }
        }
        d.audited_unit = cell_of(&map, row, "被审计单位");
        d.owner = cell_of(&map, row, "责任人");
        d.start_date = parse_date_field(&cell_of(&map, row, "计划开始"), "计划开始", &mut msgs);
        d.end_date = parse_date_field(&cell_of(&map, row, "计划完成"), "计划完成", &mut msgs);
        d.status = check_enum(
            &cell_of(&map, row, "计划状态"),
            &opts.plan_status,
            "计划状态",
            &mut msgs,
        );
        d.remark = cell_of(&map, row, "备注");
        let inferred_year = {
            let dates = [d.start_date.as_str(), d.end_date.as_str()];
            parse_year(&map, row, &dates)
        };
        d.year = inferred_year;
        if msgs.is_empty() {
            out.push(PlanRow {
                parent_name,
                data: d,
            });
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    true
}

fn parse_regulations(
    sheet_name: &str,
    grid: &[Vec<String>],
    opts: &FieldOptions,
    out: &mut Vec<Regulation>,
    errors: &mut Vec<RowError>,
) -> bool {
    let (header_idx, map) = match find_header(grid) {
        Some(v) => v,
        None => return false,
    };
    if !map.contains_key("标题") {
        return false;
    }
    let sheet_group = group_of_sheet(sheet_name, &opts.reg_category);
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Regulation::default();
        d.title = cell_of(&map, row, "标题");
        if d.title.is_empty() {
            msgs.push("标题不能为空".into());
        }
        d.category = check_enum(
            &cell_of(&map, row, "分类"),
            &opts.reg_category,
            "分类",
            &mut msgs,
        );
        if d.category.is_empty() {
            if let Some(g) = sheet_group {
                d.category = g.to_string();
            }
        }
        d.doc_no = cell_of(&map, row, "文号");
        d.summary = cell_of(&map, row, "要点摘要");
        d.url = cell_of(&map, row, "原文链接");
        d.updated_date = parse_date_field(&cell_of(&map, row, "更新时间"), "更新时间", &mut msgs);
        let inferred_year = {
            let dates = [d.updated_date.as_str()];
            parse_year(&map, row, &dates)
        };
        d.year = inferred_year;
        if msgs.is_empty() {
            out.push(d);
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    true
}

fn parse_workbook(kind: Kind, path: &str, opts: &FieldOptions) -> Result<ParsedData, String> {
    let (file_name, sheets) = read_sheets(path)?;
    let mut parsed = ParsedData {
        file_name,
        projects: Vec::new(),
        issues: Vec::new(),
        plans: Vec::new(),
        regulations: Vec::new(),
        errors: Vec::new(),
    };
    let mut found = false;
    for (name, grid) in &sheets {
        let hit = match kind {
            Kind::Projects => {
                parse_projects(name, grid, opts, &mut parsed.projects, &mut parsed.errors)
            }
            Kind::Issues => parse_issues(name, grid, opts, &mut parsed.issues, &mut parsed.errors),
            Kind::Plans => parse_plans(name, grid, opts, &mut parsed.plans, &mut parsed.errors),
            Kind::Regulations => parse_regulations(
                name,
                grid,
                opts,
                &mut parsed.regulations,
                &mut parsed.errors,
            ),
        };
        if hit {
            found = true;
        }
    }
    if !found {
        return Err(format!(
            "未找到可导入的工作表（需包含「{}」列）",
            kind.required_column()
        ));
    }
    Ok(parsed)
}

/* ---------------- 预览 / 写入 ---------------- */

fn count_keys<I: Iterator<Item = String>>(keys: I, existing: &HashSet<String>) -> (usize, usize) {
    let mut new_keys: HashSet<String> = HashSet::new();
    let mut existing_count = 0usize;
    for k in keys {
        if existing.contains(&k) {
            existing_count += 1;
        } else if !new_keys.insert(k) {
            existing_count += 1;
        }
    }
    (new_keys.len(), existing_count)
}

pub fn preview(conn: &Connection, kind: Kind, path: &str) -> Result<ImportPreview, String> {
    let opts = FieldOptions::load(conn)?;
    let parsed = parse_workbook(kind, path, &opts)?;
    let existing = db::existing_keys(conn)?;
    let mut notes = Vec::new();
    let counts = match kind {
        Kind::Projects => {
            let counts = count_keys(
                parsed
                    .projects
                    .iter()
                    .map(|r| r.data.name.trim().to_string()),
                &existing.project_names,
            );
            let plan_ids = db::plan_name_id_map(conn)?;
            let unmatched = parsed
                .projects
                .iter()
                .filter(|r| {
                    let pn = r.plan_name.trim();
                    !pn.is_empty() && !plan_ids.contains_key(pn)
                })
                .count();
            if unmatched > 0 {
                notes.push(format!(
                    "有 {unmatched} 行「所属计划」未匹配到现有计划，导入后该字段将留空（可先导入审计计划或核对名称）"
                ));
            }
            counts
        }
        Kind::Issues => count_keys(
            parsed
                .issues
                .iter()
                .map(|r| db::issue_key(&r.description, &r.unit)),
            &existing.issue_keys,
        ),
        Kind::Plans => {
            let counts = count_keys(
                parsed
                    .plans
                    .iter()
                    .map(|r| db::plan_key(&r.data.name, &r.data.level)),
                &existing.plan_keys,
            );
            let company_ids = db::company_plan_name_id_map(conn)?;
            let unmatched = parsed
                .plans
                .iter()
                .filter(|r| {
                    let pn = r.parent_name.trim();
                    !pn.is_empty() && !company_ids.contains_key(pn)
                })
                .count();
            if unmatched > 0 {
                notes.push(format!(
                    "有 {unmatched} 行「所属公司级计划」未匹配到现有公司级计划，导入后该字段将留空（可先导入审计计划或核对名称）"
                ));
            }
            counts
        }
        Kind::Regulations => count_keys(
            parsed
                .regulations
                .iter()
                .map(|r| r.title.trim().to_string()),
            &existing.regulation_titles,
        ),
    };
    Ok(ImportPreview {
        file_name: parsed.file_name,
        label: kind.label(),
        new_count: counts.0,
        existing_count: counts.1,
        error_count: parsed.errors.len(),
        errors: parsed.errors.iter().take(50).cloned().collect(),
        notes,
    })
}

/// 写入：按去重键匹配已有记录则整行覆盖，未匹配则新增；全程一个事务
pub fn apply(conn: &mut Connection, kind: Kind, path: &str) -> Result<ImportResult, String> {
    let opts = FieldOptions::load(&*conn)?;
    let parsed = parse_workbook(kind, path, &opts)?;
    let tx = conn
        .transaction()
        .map_err(|e| format!("开启事务失败：{e}"))?;
    let mut inserted = 0usize;
    let mut updated = 0usize;

    match kind {
        Kind::Projects => {
            let plan_map = db::plan_name_id_map(&tx)?;
            let mut project_map = db::project_name_id_map(&tx)?;
            for r in &parsed.projects {
                let mut d = r.data.clone();
                d.plan_id = if r.plan_name.trim().is_empty() {
                    None
                } else {
                    plan_map.get(r.plan_name.trim()).copied()
                };
                let name = d.name.trim().to_string();
                if let Some(&id) = project_map.get(&name) {
                    d.id = id;
                    db::update_project(&tx, &d)?;
                    updated += 1;
                } else {
                    let id = db::insert_project(&tx, &d)?;
                    project_map.insert(name, id);
                    inserted += 1;
                }
            }
        }
        Kind::Issues => {
            let mut issue_map = db::issue_key_id_map(&tx)?;
            for d in &parsed.issues {
                let key = db::issue_key(&d.description, &d.unit);
                if let Some(&id) = issue_map.get(&key) {
                    let mut row = d.clone();
                    row.id = id;
                    db::update_issue(&tx, &row)?;
                    updated += 1;
                } else {
                    let id = db::insert_issue(&tx, d)?;
                    issue_map.insert(key, id);
                    inserted += 1;
                }
            }
        }
        Kind::Plans => {
            // 计划按「名称 + 级别」去重（两级计划可同名）
            let mut plan_map = db::plan_key_id_map(&tx)?;
            let mut company_map = db::company_plan_name_id_map(&tx)?;
            // 第一遍：写入计划本身（所属公司级计划先清空）
            for r in &parsed.plans {
                let mut d = r.data.clone();
                d.parent_id = None;
                let key = db::plan_key(&d.name, &d.level);
                let id = if let Some(&id) = plan_map.get(&key) {
                    d.id = id;
                    db::update_plan(&tx, &d)?;
                    updated += 1;
                    id
                } else {
                    let id = db::insert_plan(&tx, &d)?;
                    plan_map.insert(key, id);
                    inserted += 1;
                    id
                };
                // 公司级计划登记为父级候选（含本次新增或覆盖的），供第二遍按名称回填
                if db::normalize_plan_level(&d.level) == "公司级" {
                    company_map.insert(d.name.trim().to_string(), id);
                }
            }
            // 第二遍：按名称从公司级计划中回填「所属公司级计划」关联
            for r in &parsed.plans {
                let pn = r.parent_name.trim();
                if pn.is_empty() {
                    continue;
                }
                let key = db::plan_key(&r.data.name, &r.data.level);
                let Some(&id) = plan_map.get(&key) else {
                    continue;
                };
                let parent_id = company_map.get(pn).copied().filter(|&p| p != id);
                tx.execute(
                    "UPDATE plans SET parent_id = ?1 WHERE id = ?2",
                    rusqlite::params![parent_id, id],
                )
                .map_err(|e| format!("写入所属公司级计划失败：{e}"))?;
            }
        }
        Kind::Regulations => {
            let mut reg_map = db::regulation_title_id_map(&tx)?;
            for d in &parsed.regulations {
                let title = d.title.trim().to_string();
                if let Some(&id) = reg_map.get(&title) {
                    let mut row = d.clone();
                    row.id = id;
                    db::update_regulation(&tx, &row)?;
                    updated += 1;
                } else {
                    let id = db::insert_regulation(&tx, d)?;
                    reg_map.insert(title, id);
                    inserted += 1;
                }
            }
        }
    }

    db::mark_plans_completed(&tx)?;
    tx.commit().map_err(|e| format!("写入数据库失败：{e}"))?;
    Ok(ImportResult {
        summary: format!(
            "新增 {inserted} 条，覆盖 {updated} 条，忽略错误行 {} 行",
            parsed.errors.len()
        ),
        inserted,
        updated,
        failed: parsed.errors.len(),
    })
}
