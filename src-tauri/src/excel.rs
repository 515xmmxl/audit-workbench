use crate::db;
use crate::models::*;
use calamine::{open_workbook_auto, Data, Reader};
use rusqlite::Connection;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook, Worksheet};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/* ============================ 导出 / 模板 ============================ */

const PROJECT_HEADERS: [&str; 26] = [
    "序号",
    "项目名称",
    "报告号",
    "经营方式",
    "审计类型",
    "进度状态",
    "是否经过审计",
    "项目经理",
    "主管会计",
    "主审",
    "所属计划",
    "合同金额",
    "含税结算金额",
    "管理费上缴比例",
    "应上缴管理费",
    "应上缴人员工资",
    "实际上缴管理费与人员工资",
    "账面利润",
    "盈亏",
    "应缴风险抵押金",
    "实缴风险抵押金",
    "资料交接日期",
    "报告日期",
    "上报日期",
    "审计决定日期",
    "备注",
];

const PROJECT_WIDTHS: [f64; 26] = [
    6.0, 34.0, 22.0, 12.0, 16.0, 10.0, 12.0, 10.0, 10.0, 10.0, 26.0, 14.0, 14.0, 14.0, 14.0, 14.0, 20.0,
    14.0, 14.0, 14.0, 14.0, 12.0, 12.0, 12.0, 12.0, 26.0,
];

const ISSUE_HEADERS: [&str; 8] = [
    "问题描述",
    "问题分类",
    "责任单位",
    "销号状态",
    "发现日期",
    "整改期限",
    "销号日期",
    "备注",
];
const ISSUE_WIDTHS: [f64; 8] = [44.0, 12.0, 22.0, 10.0, 12.0, 12.0, 12.0, 26.0];

const PLAN_HEADERS: [&str; 9] = [
    "计划名称",
    "计划级别",
    "审计类型",
    "被审计单位",
    "责任人",
    "计划开始",
    "计划完成",
    "计划状态",
    "备注",
];
const PLAN_WIDTHS: [f64; 9] = [36.0, 10.0, 16.0, 22.0, 10.0, 12.0, 12.0, 10.0, 26.0];

const REG_HEADERS: [&str; 6] = ["标题", "分类", "文号", "要点摘要", "原文链接", "更新时间"];
const REG_WIDTHS: [f64; 6] = [36.0, 12.0, 24.0, 44.0, 36.0, 12.0];

fn xe<E: std::fmt::Display>(e: E) -> String {
    format!("写入 Excel 失败：{e}")
}

fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(Color::RGB(0xFFFFFF))
        .set_background_color(Color::RGB(0x1F4E79))
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin)
}

fn amount_format() -> Format {
    Format::new().set_num_format("#,##0.00")
}

fn setup_sheet<'a>(
    wb: &'a mut Workbook,
    name: &str,
    headers: &[&str],
    widths: &[f64],
) -> Result<&'a mut Worksheet, String> {
    let sheet = wb.add_worksheet();
    sheet.set_name(name).map_err(xe)?;
    let fmt = header_format();
    for (c, h) in headers.iter().enumerate() {
        sheet
            .write_string_with_format(0, c as u16, *h, &fmt)
            .map_err(xe)?;
        let w = widths.get(c).copied().unwrap_or(14.0);
        sheet.set_column_width(c as u16, w).map_err(xe)?;
    }
    sheet.set_freeze_panes(1, 0).map_err(xe)?;
    Ok(sheet)
}

fn write_amount(
    sheet: &mut Worksheet,
    row: u32,
    col: u16,
    v: Option<i64>,
    fmt: &Format,
) -> Result<(), String> {
    if let Some(cents) = v {
        sheet
            .write_number_with_format(row, col, cents as f64 / 100.0, fmt)
            .map_err(xe)?;
    }
    Ok(())
}

/// 导出全部数据到 xlsx（四个工作表）
pub fn export_workbook(data: &AllData, path: &str) -> Result<(), String> {
    let mut wb = Workbook::new();
    let plan_names: HashMap<i64, String> = data
        .plans
        .iter()
        .map(|p| (p.id, p.name.clone()))
        .collect();
    let amt = amount_format();

    // 审计项目
    {
        let sheet = setup_sheet(&mut wb, "审计项目", &PROJECT_HEADERS, &PROJECT_WIDTHS)?;
        for (i, p) in data.projects.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet.write_string(r, 0, p.seq.as_str()).map_err(xe)?;
            sheet.write_string(r, 1, p.name.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 2, p.report_no.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 3, p.business_mode.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 4, p.audit_type.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 5, p.status.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 6, p.audited.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 7, p.manager.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 8, p.accountant.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 9, p.chief.as_str()).map_err(xe)?;
            let plan_name = p
                .plan_id
                .and_then(|id| plan_names.get(&id))
                .map(|s| s.as_str())
                .unwrap_or("");
            sheet.write_string(r, 10, plan_name).map_err(xe)?;
            write_amount(sheet, r, 11, p.contract_amount, &amt)?;
            write_amount(sheet, r, 12, p.settlement_amount, &amt)?;
            sheet
                .write_string(r, 13, p.mgmt_fee_rate.as_str())
                .map_err(xe)?;
            write_amount(sheet, r, 14, p.mgmt_fee_payable, &amt)?;
            write_amount(sheet, r, 15, p.salary_payable, &amt)?;
            write_amount(sheet, r, 16, p.paid_total, &amt)?;
            write_amount(sheet, r, 17, p.book_profit, &amt)?;
            write_amount(sheet, r, 18, p.profit_loss, &amt)?;
            write_amount(sheet, r, 19, p.risk_deposit_payable, &amt)?;
            write_amount(sheet, r, 20, p.risk_deposit_paid, &amt)?;
            sheet
                .write_string(r, 21, p.handover_date.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 22, p.report_date.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 23, p.submit_date.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 24, p.decision_date.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 25, p.remark.as_str()).map_err(xe)?;
        }
    }

    // 问题整改
    {
        let sheet = setup_sheet(&mut wb, "问题整改", &ISSUE_HEADERS, &ISSUE_WIDTHS)?;
        for (i, it) in data.issues.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet
                .write_string(r, 0, it.description.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 1, it.category.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 2, it.unit.as_str()).map_err(xe)?;
            sheet.write_string(r, 3, it.status.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 4, it.found_date.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 5, it.due_date.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 6, it.close_date.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 7, it.remark.as_str()).map_err(xe)?;
        }
    }

    // 审计计划
    {
        let sheet = setup_sheet(&mut wb, "审计计划", &PLAN_HEADERS, &PLAN_WIDTHS)?;
        for (i, pl) in data.plans.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet.write_string(r, 0, pl.name.as_str()).map_err(xe)?;
            sheet.write_string(r, 1, pl.level.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 2, pl.audit_type.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 3, pl.audited_unit.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 4, pl.owner.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 5, pl.start_date.as_str())
                .map_err(xe)?;
            sheet
                .write_string(r, 6, pl.end_date.as_str())
                .map_err(xe)?;
            sheet.write_string(r, 7, pl.status.as_str()).map_err(xe)?;
            sheet.write_string(r, 8, pl.remark.as_str()).map_err(xe)?;
        }
    }

    // 法规制度
    {
        let sheet = setup_sheet(&mut wb, "法规制度", &REG_HEADERS, &REG_WIDTHS)?;
        for (i, rg) in data.regulations.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet.write_string(r, 0, rg.title.as_str()).map_err(xe)?;
            sheet.write_string(r, 1, rg.category.as_str()).map_err(xe)?;
            sheet.write_string(r, 2, rg.doc_no.as_str()).map_err(xe)?;
            sheet.write_string(r, 3, rg.summary.as_str()).map_err(xe)?;
            sheet.write_string(r, 4, rg.url.as_str()).map_err(xe)?;
            sheet
                .write_string(r, 5, rg.updated_date.as_str())
                .map_err(xe)?;
        }
    }

    wb.save(path).map_err(xe)?;
    Ok(())
}

/// 生成导入模板（四个空表 + 填写说明）
pub fn export_template(path: &str) -> Result<(), String> {
    let mut wb = Workbook::new();
    setup_sheet(&mut wb, "审计项目", &PROJECT_HEADERS, &PROJECT_WIDTHS)?;
    setup_sheet(&mut wb, "问题整改", &ISSUE_HEADERS, &ISSUE_WIDTHS)?;
    setup_sheet(&mut wb, "审计计划", &PLAN_HEADERS, &PLAN_WIDTHS)?;
    setup_sheet(&mut wb, "法规制度", &REG_HEADERS, &REG_WIDTHS)?;

    let sheet = wb.add_worksheet();
    sheet.set_name("填写说明").map_err(xe)?;
    sheet.set_column_width(0, 120).map_err(xe)?;
    let title_fmt = Format::new().set_bold().set_font_color(Color::RGB(0x1F4E79));
    let lines: Vec<&str> = vec![
        "内审工作台 · Excel 导入模板填写说明",
        "",
        "1. 本文件包含四个数据工作表：审计项目、问题整改、审计计划、法规制度。只填写需要导入的工作表即可，不需要导入的工作表可留空或删除。",
        "2. 第 1 行为表头，请勿修改列名；从第 2 行开始逐行填写数据。列的顺序不影响导入。",
        "3. 日期格式统一为 YYYY-MM-DD（如 2026-03-31），也兼容 YYYY/M/D、YYYY.M.D；Excel 日期单元格可直接识别。",
        "4. 金额单位为元，可填写数字或带千分位/¥符号的文本（如 1,234.50），系统自动换算为分保存；盈亏可填负数。",
        "5. 带下拉选项的字段请使用下列可选值（留空允许，填写其他值该行会被标记为错误）：",
        "   · 审计类型：财务收支审计 / 经济责任审计 / 专项审计 / 竣工决算审计",
        "   · 进度状态（项目）：待启动 / 进行中 / 现场结束 / 报告阶段 / 已完成",
        "   · 是否经过审计：是 / 否",
        "   · 问题分类：财务管理 / 内部控制 / 工程管理 / 合规风控 / 其他",
        "   · 销号状态：未整改 / 整改中 / 已销号",
        "   · 计划级别：集团级 / 公司级",
        "   · 计划状态：计划中 / 已立项 / 进行中 / 已完成 / 已调整",
        "   · 法规分类：财务 / 内控 / 工程 / 国资监管 / 其他",
        "6. 必填项：项目名称、问题描述、计划名称、标题。",
        "7. 去重规则：审计项目按「项目名称」、问题整改按「问题描述 + 责任单位」、审计计划按「计划名称」、法规制度按「标题」判断是否已存在。导入时可选择跳过重复或覆盖更新。",
        "8. 审计项目中的「所属计划」填写计划名称，需与「审计计划」表中的计划名称（或系统内已有计划）一致，才能自动关联；未匹配到计划时该字段留空。",
    ];
    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            sheet
                .write_string_with_format(i as u32, 0, *line, &title_fmt)
                .map_err(xe)?;
        } else {
            sheet.write_string(i as u32, 0, *line).map_err(xe)?;
        }
    }
    wb.save(path).map_err(xe)?;
    Ok(())
}

/* ============================ 导入解析 ============================ */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowError {
    pub row: u32,
    pub message: String,
}

struct ProjectRow {
    row: u32,
    plan_name: String,
    data: Project,
}
struct IssueRow {
    row: u32,
    data: Issue,
}
struct PlanRow {
    row: u32,
    data: Plan,
}
struct RegRow {
    row: u32,
    data: Regulation,
}

struct TableData<T> {
    sheet_name: String,
    rows: Vec<T>,
    errors: Vec<RowError>,
}

struct ParsedWorkbook {
    file_name: String,
    projects: Option<TableData<ProjectRow>>,
    issues: Option<TableData<IssueRow>>,
    plans: Option<TableData<PlanRow>>,
    regulations: Option<TableData<RegRow>>,
}

enum Kind {
    Projects,
    Issues,
    Plans,
    Regulations,
}

fn detect_kind(name: &str) -> Option<Kind> {
    let n = name.trim();
    if n.contains("项目") {
        Some(Kind::Projects)
    } else if n.contains("问题") {
        Some(Kind::Issues)
    } else if n.contains("计划") {
        Some(Kind::Plans)
    } else if n.contains("法规") {
        Some(Kind::Regulations)
    } else {
        None
    }
}

fn cell_to_string(c: &Data) -> String {
    match c {
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract().abs() < 1e-9 && f.abs() < 9.0e15 {
                format!("{}", *f as i64)
            } else {
                format!("{}", f)
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => {
            if *b {
                "是".to_string()
            } else {
                "否".to_string()
            }
        }
        Data::DateTime(dt) => dt
            .as_datetime()
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn find_header(grid: &[Vec<String>]) -> Option<(usize, HashMap<String, usize>)> {
    for (i, row) in grid.iter().enumerate() {
        let mut map: HashMap<String, usize> = HashMap::new();
        for (j, cell) in row.iter().enumerate() {
            let h: String = cell.chars().filter(|c| !c.is_whitespace()).collect();
            if !h.is_empty() {
                map.entry(h).or_insert(j);
            }
        }
        if map.len() >= 2 {
            return Some((i, map));
        }
    }
    None
}

fn check_enum(raw: &str, allowed: &[&str], label: &str, msgs: &mut Vec<String>) -> String {
    let v = raw.trim();
    if v.is_empty() {
        return String::new();
    }
    if allowed.contains(&v) {
        v.to_string()
    } else {
        msgs.push(format!("{}「{}」不在可选值内", label, v));
        String::new()
    }
}

fn parse_date(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    let date_part = s
        .split(|c| c == ' ' || c == 'T')
        .next()
        .unwrap_or(s)
        .trim();
    let parts: Vec<&str> = date_part
        .split(|c| c == '-' || c == '/' || c == '.')
        .collect();
    let parsed = if parts.len() == 3 {
        (
            parts[0].parse::<i32>(),
            parts[1].parse::<i32>(),
            parts[2].parse::<i32>(),
        )
    } else if date_part.len() == 8 && date_part.chars().all(|c| c.is_ascii_digit()) {
        (
            date_part[0..4].parse::<i32>(),
            date_part[4..6].parse::<i32>(),
            date_part[6..8].parse::<i32>(),
        )
    } else {
        return Err(format!("无法识别（{s}），请使用 YYYY-MM-DD 格式"));
    };
    match parsed {
        (Ok(y), Ok(m), Ok(d))
            if (1900..=2200).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) =>
        {
            Ok(format!("{:04}-{:02}-{:02}", y, m, d))
        }
        _ => Err(format!("无法识别（{s}），请使用 YYYY-MM-DD 格式")),
    }
}

fn parse_date_field(raw: &str, label: &str, msgs: &mut Vec<String>) -> String {
    match parse_date(raw) {
        Ok(v) => v,
        Err(e) => {
            msgs.push(format!("{label}：{e}"));
            String::new()
        }
    }
}

fn parse_money(raw: &str) -> Result<Option<i64>, String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, '¥' | '￥' | ',' | '，' | ' ' | '元'))
        .collect();
    if cleaned.is_empty() {
        return Ok(None);
    }
    match cleaned.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(Some((v * 100.0).round() as i64)),
        _ => Err(format!("金额格式无法识别（{raw}）")),
    }
}

fn parse_money_field(raw: &str, label: &str, msgs: &mut Vec<String>) -> Option<i64> {
    match parse_money(raw) {
        Ok(v) => v,
        Err(e) => {
            msgs.push(format!("{label}：{e}"));
            None
        }
    }
}

fn parse_plans_sheet(
    sheet_name: &str,
    grid: &[Vec<String>],
) -> Result<(Vec<PlanRow>, Vec<RowError>), String> {
    let (header_idx, map) =
        find_header(grid).ok_or_else(|| format!("工作表「{sheet_name}」未找到表头行"))?;
    if !map.contains_key("计划名称") {
        return Err(format!("工作表「{sheet_name}」缺少必需列「计划名称」"));
    }
    let get = |row: &[String], col: &str| -> String {
        map.get(col)
            .and_then(|&j| row.get(j))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Plan::default();
        d.name = get(row, "计划名称");
        if d.name.is_empty() {
            msgs.push("计划名称不能为空".into());
        }
        d.level = check_enum(&get(row, "计划级别"), &PLAN_LEVELS, "计划级别", &mut msgs);
        d.audit_type = check_enum(&get(row, "审计类型"), &AUDIT_TYPES, "审计类型", &mut msgs);
        d.audited_unit = get(row, "被审计单位");
        d.owner = get(row, "责任人");
        d.start_date = parse_date_field(&get(row, "计划开始"), "计划开始", &mut msgs);
        d.end_date = parse_date_field(&get(row, "计划完成"), "计划完成", &mut msgs);
        d.status = check_enum(&get(row, "计划状态"), &PLAN_STATUS, "计划状态", &mut msgs);
        d.remark = get(row, "备注");
        if msgs.is_empty() {
            rows.push(PlanRow {
                row: excel_row,
                data: d,
            });
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    Ok((rows, errors))
}

fn parse_projects_sheet(
    sheet_name: &str,
    grid: &[Vec<String>],
) -> Result<(Vec<ProjectRow>, Vec<RowError>), String> {
    let (header_idx, map) =
        find_header(grid).ok_or_else(|| format!("工作表「{sheet_name}」未找到表头行"))?;
    if !map.contains_key("项目名称") {
        return Err(format!("工作表「{sheet_name}」缺少必需列「项目名称」"));
    }
    let get = |row: &[String], col: &str| -> String {
        map.get(col)
            .and_then(|&j| row.get(j))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Project::default();
        d.seq = get(row, "序号");
        d.name = get(row, "项目名称");
        if d.name.is_empty() {
            msgs.push("项目名称不能为空".into());
        }
        d.report_no = get(row, "报告号");
        d.business_mode = get(row, "经营方式");
        d.audit_type = check_enum(&get(row, "审计类型"), &AUDIT_TYPES, "审计类型", &mut msgs);
        d.status = check_enum(&get(row, "进度状态"), &PROJECT_STATUS, "进度状态", &mut msgs);
        d.audited = check_enum(&get(row, "是否经过审计"), &YES_NO, "是否经过审计", &mut msgs);
        d.manager = get(row, "项目经理");
        d.accountant = get(row, "主管会计");
        d.chief = get(row, "主审");
        let plan_name = get(row, "所属计划");
        d.contract_amount = parse_money_field(&get(row, "合同金额"), "合同金额", &mut msgs);
        d.settlement_amount = parse_money_field(
            &get(row, "含税结算金额"),
            "含税结算金额",
            &mut msgs,
        );
        d.mgmt_fee_rate = get(row, "管理费上缴比例");
        d.mgmt_fee_payable = parse_money_field(&get(row, "应上缴管理费"), "应上缴管理费", &mut msgs);
        d.salary_payable =
            parse_money_field(&get(row, "应上缴人员工资"), "应上缴人员工资", &mut msgs);
        d.paid_total = parse_money_field(
            &get(row, "实际上缴管理费与人员工资"),
            "实际上缴管理费与人员工资",
            &mut msgs,
        );
        d.book_profit = parse_money_field(&get(row, "账面利润"), "账面利润", &mut msgs);
        d.profit_loss = parse_money_field(&get(row, "盈亏"), "盈亏", &mut msgs);
        d.risk_deposit_payable = parse_money_field(
            &get(row, "应缴风险抵押金"),
            "应缴风险抵押金",
            &mut msgs,
        );
        d.risk_deposit_paid = parse_money_field(
            &get(row, "实缴风险抵押金"),
            "实缴风险抵押金",
            &mut msgs,
        );
        d.handover_date = parse_date_field(&get(row, "资料交接日期"), "资料交接日期", &mut msgs);
        d.report_date = parse_date_field(&get(row, "报告日期"), "报告日期", &mut msgs);
        d.submit_date = parse_date_field(&get(row, "上报日期"), "上报日期", &mut msgs);
        d.decision_date = parse_date_field(&get(row, "审计决定日期"), "审计决定日期", &mut msgs);
        d.remark = get(row, "备注");
        if msgs.is_empty() {
            rows.push(ProjectRow {
                row: excel_row,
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
    Ok((rows, errors))
}

fn parse_issues_sheet(
    sheet_name: &str,
    grid: &[Vec<String>],
) -> Result<(Vec<IssueRow>, Vec<RowError>), String> {
    let (header_idx, map) =
        find_header(grid).ok_or_else(|| format!("工作表「{sheet_name}」未找到表头行"))?;
    if !map.contains_key("问题描述") {
        return Err(format!("工作表「{sheet_name}」缺少必需列「问题描述」"));
    }
    let get = |row: &[String], col: &str| -> String {
        map.get(col)
            .and_then(|&j| row.get(j))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Issue::default();
        d.description = get(row, "问题描述");
        if d.description.is_empty() {
            msgs.push("问题描述不能为空".into());
        }
        d.category = check_enum(&get(row, "问题分类"), &ISSUE_CATEGORIES, "问题分类", &mut msgs);
        d.unit = get(row, "责任单位");
        d.status = check_enum(&get(row, "销号状态"), &ISSUE_STATUS, "销号状态", &mut msgs);
        d.found_date = parse_date_field(&get(row, "发现日期"), "发现日期", &mut msgs);
        d.due_date = parse_date_field(&get(row, "整改期限"), "整改期限", &mut msgs);
        d.close_date = parse_date_field(&get(row, "销号日期"), "销号日期", &mut msgs);
        d.remark = get(row, "备注");
        if msgs.is_empty() {
            rows.push(IssueRow {
                row: excel_row,
                data: d,
            });
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    Ok((rows, errors))
}

fn parse_regulations_sheet(
    sheet_name: &str,
    grid: &[Vec<String>],
) -> Result<(Vec<RegRow>, Vec<RowError>), String> {
    let (header_idx, map) =
        find_header(grid).ok_or_else(|| format!("工作表「{sheet_name}」未找到表头行"))?;
    if !map.contains_key("标题") {
        return Err(format!("工作表「{sheet_name}」缺少必需列「标题」"));
    }
    let get = |row: &[String], col: &str| -> String {
        map.get(col)
            .and_then(|&j| row.get(j))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (idx, row) in grid.iter().enumerate().skip(header_idx + 1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let excel_row = (idx + 1) as u32;
        let mut msgs: Vec<String> = Vec::new();
        let mut d = Regulation::default();
        d.title = get(row, "标题");
        if d.title.is_empty() {
            msgs.push("标题不能为空".into());
        }
        d.category = check_enum(&get(row, "分类"), &REG_CATEGORIES, "分类", &mut msgs);
        d.doc_no = get(row, "文号");
        d.summary = get(row, "要点摘要");
        d.url = get(row, "原文链接");
        d.updated_date = parse_date_field(&get(row, "更新时间"), "更新时间", &mut msgs);
        if msgs.is_empty() {
            rows.push(RegRow {
                row: excel_row,
                data: d,
            });
        } else {
            errors.push(RowError {
                row: excel_row,
                message: msgs.join("；"),
            });
        }
    }
    Ok((rows, errors))
}

fn parse_workbook(path: &str) -> Result<ParsedWorkbook, String> {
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
    let names: Vec<String> = wb.sheet_names().iter().cloned().collect();
    let mut parsed = ParsedWorkbook {
        file_name,
        projects: None,
        issues: None,
        plans: None,
        regulations: None,
    };
    let mut found_any = false;
    for name in names {
        let kind = match detect_kind(&name) {
            Some(k) => k,
            None => continue,
        };
        let range = wb
            .worksheet_range(&name)
            .map_err(|e| format!("读取工作表「{name}」失败：{e}"))?;
        let grid: Vec<Vec<String>> = range
            .rows()
            .map(|r| r.iter().map(cell_to_string).collect())
            .collect();
        match kind {
            Kind::Projects => {
                let (rows, errors) = parse_projects_sheet(&name, &grid)?;
                parsed.projects = Some(TableData {
                    sheet_name: name,
                    rows,
                    errors,
                });
                found_any = true;
            }
            Kind::Issues => {
                let (rows, errors) = parse_issues_sheet(&name, &grid)?;
                parsed.issues = Some(TableData {
                    sheet_name: name,
                    rows,
                    errors,
                });
                found_any = true;
            }
            Kind::Plans => {
                let (rows, errors) = parse_plans_sheet(&name, &grid)?;
                parsed.plans = Some(TableData {
                    sheet_name: name,
                    rows,
                    errors,
                });
                found_any = true;
            }
            Kind::Regulations => {
                let (rows, errors) = parse_regulations_sheet(&name, &grid)?;
                parsed.regulations = Some(TableData {
                    sheet_name: name,
                    rows,
                    errors,
                });
                found_any = true;
            }
        }
    }
    if !found_any {
        return Err("未在文件中找到可导入的工作表（需包含：审计项目、问题整改、审计计划、法规制度）".into());
    }
    Ok(parsed)
}

/* ============================ 导入预览 / 执行 ============================ */

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetPreview {
    pub sheet_name: String,
    pub new_count: usize,
    pub existing_count: usize,
    pub error_count: usize,
    pub errors: Vec<RowError>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub file_name: String,
    pub sheets: Vec<SheetPreview>,
    pub total_new: usize,
    pub total_existing: usize,
    pub total_errors: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub summary: String,
    pub inserted: usize,
    pub updated: usize,
    pub skipped: usize,
    pub failed: usize,
}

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

fn make_preview(
    sheet_name: &str,
    counts: (usize, usize),
    errors: &[RowError],
    notes: Vec<String>,
) -> SheetPreview {
    SheetPreview {
        sheet_name: sheet_name.to_string(),
        new_count: counts.0,
        existing_count: counts.1,
        error_count: errors.len(),
        errors: errors.iter().take(50).cloned().collect(),
        notes,
    }
}

pub fn preview(conn: &Connection, path: &str) -> Result<ImportPreview, String> {
    let parsed = parse_workbook(path)?;
    let existing = db::existing_keys(conn)?;
    let mut sheets: Vec<SheetPreview> = Vec::new();

    if let Some(t) = &parsed.plans {
        let counts = count_keys(
            t.rows.iter().map(|r| r.data.name.trim().to_string()),
            &existing.plan_names,
        );
        sheets.push(make_preview(&t.sheet_name, counts, &t.errors, vec![]));
    }
    if let Some(t) = &parsed.projects {
        let counts = count_keys(
            t.rows.iter().map(|r| r.data.name.trim().to_string()),
            &existing.project_names,
        );
        let mut notes = Vec::new();
        let unmatched = t
            .rows
            .iter()
            .filter(|r| {
                let pn = r.plan_name.trim();
                !pn.is_empty() && !existing.plan_names.contains(pn) && parsed.plans.is_none()
            })
            .count();
        if unmatched > 0 {
            notes.push(format!(
                "有 {unmatched} 行「所属计划」未匹配到现有计划，导入后该字段将留空（可先导入审计计划表或核对名称）"
            ));
        }
        sheets.push(make_preview(&t.sheet_name, counts, &t.errors, notes));
    }
    if let Some(t) = &parsed.issues {
        let counts = count_keys(
            t.rows
                .iter()
                .map(|r| db::issue_key(&r.data.description, &r.data.unit)),
            &existing.issue_keys,
        );
        sheets.push(make_preview(&t.sheet_name, counts, &t.errors, vec![]));
    }
    if let Some(t) = &parsed.regulations {
        let counts = count_keys(
            t.rows.iter().map(|r| r.data.title.trim().to_string()),
            &existing.regulation_titles,
        );
        sheets.push(make_preview(&t.sheet_name, counts, &t.errors, vec![]));
    }

    let total_new = sheets.iter().map(|s| s.new_count).sum();
    let total_existing = sheets.iter().map(|s| s.existing_count).sum();
    let total_errors = sheets.iter().map(|s| s.error_count).sum();

    Ok(ImportPreview {
        file_name: parsed.file_name,
        sheets,
        total_new,
        total_existing,
        total_errors,
    })
}

pub fn apply(conn: &mut Connection, path: &str, mode: &str) -> Result<ImportResult, String> {
    let parsed = parse_workbook(path)?;
    let overwrite = mode == "overwrite";
    let tx = conn.transaction().map_err(|e| format!("开启事务失败：{e}"))?;
    let mut inserted = 0usize;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;

    // 1. 审计计划（先导，供项目关联）
    let mut plan_map = db::plan_name_id_map(&tx)?;
    if let Some(t) = &parsed.plans {
        failed += t.errors.len();
        for r in &t.rows {
            let name = r.data.name.trim().to_string();
            if let Some(&id) = plan_map.get(&name) {
                if overwrite {
                    let mut d = r.data.clone();
                    d.id = id;
                    db::update_plan(&tx, &d)?;
                    updated += 1;
                } else {
                    skipped += 1;
                }
            } else {
                let id = db::insert_plan(&tx, &r.data)?;
                plan_map.insert(name, id);
                inserted += 1;
            }
        }
    }

    // 2. 审计项目
    let mut project_map = db::project_name_id_map(&tx)?;
    if let Some(t) = &parsed.projects {
        failed += t.errors.len();
        for r in &t.rows {
            let name = r.data.name.trim().to_string();
            let mut d = r.data.clone();
            d.plan_id = if r.plan_name.trim().is_empty() {
                None
            } else {
                plan_map.get(r.plan_name.trim()).copied()
            };
            if let Some(&id) = project_map.get(&name) {
                if overwrite {
                    d.id = id;
                    db::update_project(&tx, &d)?;
                    updated += 1;
                } else {
                    skipped += 1;
                }
            } else {
                let id = db::insert_project(&tx, &d)?;
                project_map.insert(name, id);
                inserted += 1;
            }
        }
    }

    // 3. 问题整改
    let mut issue_map = db::issue_key_id_map(&tx)?;
    if let Some(t) = &parsed.issues {
        failed += t.errors.len();
        for r in &t.rows {
            let key = db::issue_key(&r.data.description, &r.data.unit);
            if let Some(&id) = issue_map.get(&key) {
                if overwrite {
                    let mut d = r.data.clone();
                    d.id = id;
                    db::update_issue(&tx, &d)?;
                    updated += 1;
                } else {
                    skipped += 1;
                }
            } else {
                let id = db::insert_issue(&tx, &r.data)?;
                issue_map.insert(key, id);
                inserted += 1;
            }
        }
    }

    // 4. 法规制度
    let mut reg_map = db::regulation_title_id_map(&tx)?;
    if let Some(t) = &parsed.regulations {
        failed += t.errors.len();
        for r in &t.rows {
            let title = r.data.title.trim().to_string();
            if let Some(&id) = reg_map.get(&title) {
                if overwrite {
                    let mut d = r.data.clone();
                    d.id = id;
                    db::update_regulation(&tx, &d)?;
                    updated += 1;
                } else {
                    skipped += 1;
                }
            } else {
                let id = db::insert_regulation(&tx, &r.data)?;
                reg_map.insert(title, id);
                inserted += 1;
            }
        }
    }

    db::mark_plans_completed(&tx)?;
    tx.commit().map_err(|e| format!("写入数据库失败：{e}"))?;

    let summary = format!(
        "新增 {inserted} 条，更新 {updated} 条，跳过 {skipped} 条，忽略错误行 {failed} 行"
    );
    Ok(ImportResult {
        summary,
        inserted,
        updated,
        skipped,
        failed,
    })
}
