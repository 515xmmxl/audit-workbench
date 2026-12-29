use crate::models::*;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook, Worksheet};
use std::collections::{HashMap, HashSet};

const PROJECT_HEADERS: [&str; 27] = [
    "序号",
    "年度",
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

const PROJECT_WIDTHS: [f64; 27] = [
    6.0, 8.0, 34.0, 22.0, 12.0, 16.0, 10.0, 12.0, 10.0, 10.0, 10.0, 26.0, 14.0, 14.0, 14.0, 14.0, 14.0,
    20.0, 14.0, 14.0, 14.0, 14.0, 12.0, 12.0, 12.0, 12.0, 26.0,
];

const ISSUE_HEADERS: [&str; 10] = [
    "序号",
    "年度",
    "问题描述",
    "问题分类",
    "责任单位",
    "销号状态",
    "发现日期",
    "整改期限",
    "销号日期",
    "备注",
];
const ISSUE_WIDTHS: [f64; 10] = [8.0, 8.0, 44.0, 12.0, 22.0, 10.0, 12.0, 12.0, 12.0, 26.0];

const PLAN_HEADERS: [&str; 12] = [
    "序号",
    "年度",
    "计划名称",
    "计划级别",
    "所属公司级计划",
    "审计类型",
    "被审计单位",
    "责任人",
    "计划开始",
    "计划完成",
    "计划状态",
    "备注",
];
const PLAN_WIDTHS: [f64; 12] = [8.0, 8.0, 36.0, 10.0, 28.0, 16.0, 22.0, 10.0, 12.0, 12.0, 10.0, 26.0];

const REG_HEADERS: [&str; 8] = [
    "序号",
    "年度",
    "标题",
    "分类",
    "文号",
    "要点摘要",
    "原文链接",
    "更新时间",
];
const REG_WIDTHS: [f64; 8] = [8.0, 8.0, 36.0, 12.0, 24.0, 44.0, 36.0, 12.0];

/// 状态/分类为空或不在可选值内时归入的工作表名
const UNCLASSIFIED: &str = "未分类";

/// 单表数据类型：与前端 TableKey 一一对应
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Projects,
    Issues,
    Plans,
    Regulations,
}

impl Kind {
    pub fn from_key(key: &str) -> Result<Kind, String> {
        match key {
            "projects" => Ok(Kind::Projects),
            "issues" => Ok(Kind::Issues),
            "plans" => Ok(Kind::Plans),
            "regulations" => Ok(Kind::Regulations),
            _ => Err(format!("未知的数据类型：{key}")),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Projects => "审计项目",
            Kind::Issues => "问题整改",
            Kind::Plans => "审计计划",
            Kind::Regulations => "法规制度",
        }
    }

    pub fn headers(self) -> &'static [&'static str] {
        match self {
            Kind::Projects => &PROJECT_HEADERS[..],
            Kind::Issues => &ISSUE_HEADERS[..],
            Kind::Plans => &PLAN_HEADERS[..],
            Kind::Regulations => &REG_HEADERS[..],
        }
    }

    pub fn widths(self) -> &'static [f64] {
        match self {
            Kind::Projects => &PROJECT_WIDTHS[..],
            Kind::Issues => &ISSUE_WIDTHS[..],
            Kind::Plans => &PLAN_WIDTHS[..],
            Kind::Regulations => &REG_WIDTHS[..],
        }
    }

    /// 导入时用于判断工作表是否属于本类型
    pub fn required_column(self) -> &'static str {
        match self {
            Kind::Projects => "项目名称",
            Kind::Issues => "问题描述",
            Kind::Plans => "计划名称",
            Kind::Regulations => "标题",
        }
    }

    /// 导出分组依据对应的选项分组键（计划/项目按审计类型，问题按问题分类，法规按分类）
    pub fn group_key(self) -> &'static str {
        match self {
            Kind::Projects => "auditType",
            Kind::Issues => "issueCategory",
            Kind::Plans => "auditType",
            Kind::Regulations => "regCategory",
        }
    }
}

pub struct ExportSummary {
    pub label: &'static str,
    pub count: usize,
    pub sheets: usize,
}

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

/// 记录的状态/分类 → 所属工作表名；空值或不在选项内归入「未分类」
fn group_of<'a>(values: &'a [String], value: &str) -> &'a str {
    let v = value.trim();
    if v.is_empty() {
        return UNCLASSIFIED;
    }
    values
        .iter()
        .find(|x| x.as_str() == v)
        .map(|x| x.as_str())
        .unwrap_or(UNCLASSIFIED)
}

/// 生成合法且不重复的工作表名（Excel 限制 31 字符，且不能包含 : \ / ? * [ ]）
fn sheet_name_for(raw: &str, used: &mut HashSet<String>) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, ':' | '\\' | '/' | '?' | '*' | '[' | ']'))
        .collect();
    let mut base = cleaned.trim().to_string();
    if base.is_empty() {
        base = "未命名".to_string();
    }
    if base.chars().count() > 31 {
        base = base.chars().take(31).collect();
    }
    let mut name = base.clone();
    let mut index = 2;
    while used.contains(&name) {
        let suffix = format!("({index})");
        let keep = 31usize.saturating_sub(suffix.chars().count());
        let stem: String = base.chars().take(keep).collect();
        name = format!("{stem}{suffix}");
        index += 1;
    }
    used.insert(name.clone());
    name
}

fn write_project_row(
    sheet: &mut Worksheet,
    r: u32,
    p: &Project,
    plan_names: &HashMap<i64, String>,
    amt: &Format,
) -> Result<(), String> {
    sheet.write_string(r, 0, p.seq.as_str()).map_err(xe)?;
    sheet.write_string(r, 1, p.year.as_str()).map_err(xe)?;
    sheet.write_string(r, 2, p.name.as_str()).map_err(xe)?;
    sheet.write_string(r, 3, p.report_no.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 4, p.business_mode.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 5, p.audit_type.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 6, p.status.as_str()).map_err(xe)?;
    sheet.write_string(r, 7, p.audited.as_str()).map_err(xe)?;
    sheet.write_string(r, 8, p.manager.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 9, p.accountant.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 10, p.chief.as_str()).map_err(xe)?;
    let plan_name = p
        .plan_id
        .and_then(|id| plan_names.get(&id))
        .map(|s| s.as_str())
        .unwrap_or("");
    sheet.write_string(r, 11, plan_name).map_err(xe)?;
    write_amount(sheet, r, 12, p.contract_amount, amt)?;
    write_amount(sheet, r, 13, p.settlement_amount, amt)?;
    sheet
        .write_string(r, 14, p.mgmt_fee_rate.as_str())
        .map_err(xe)?;
    write_amount(sheet, r, 15, p.mgmt_fee_payable, amt)?;
    write_amount(sheet, r, 16, p.salary_payable, amt)?;
    write_amount(sheet, r, 17, p.paid_total, amt)?;
    write_amount(sheet, r, 18, p.book_profit, amt)?;
    write_amount(sheet, r, 19, p.profit_loss, amt)?;
    write_amount(sheet, r, 20, p.risk_deposit_payable, amt)?;
    write_amount(sheet, r, 21, p.risk_deposit_paid, amt)?;
    sheet
        .write_string(r, 22, p.handover_date.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 23, p.report_date.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 24, p.submit_date.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 25, p.decision_date.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 26, p.remark.as_str()).map_err(xe)?;
    Ok(())
}

fn write_issue_row(sheet: &mut Worksheet, r: u32, it: &Issue) -> Result<(), String> {
    sheet.write_number(r, 0, it.seq_no as f64).map_err(xe)?;
    sheet.write_string(r, 1, it.year.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 2, it.description.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 3, it.category.as_str()).map_err(xe)?;
    sheet.write_string(r, 4, it.unit.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 5, it.status.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 6, it.found_date.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 7, it.due_date.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 8, it.close_date.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 9, it.remark.as_str()).map_err(xe)?;
    Ok(())
}

fn write_plan_row(
    sheet: &mut Worksheet,
    r: u32,
    pl: &Plan,
    plan_names: &HashMap<i64, String>,
) -> Result<(), String> {
    let parent_name = pl
        .parent_id
        .and_then(|id| plan_names.get(&id))
        .map(|s| s.as_str())
        .unwrap_or("");
    sheet.write_number(r, 0, pl.seq_no as f64).map_err(xe)?;
    sheet.write_string(r, 1, pl.year.as_str()).map_err(xe)?;
    sheet.write_string(r, 2, pl.name.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 3, pl.level.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 4, parent_name).map_err(xe)?;
    sheet
        .write_string(r, 5, pl.audit_type.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 6, pl.audited_unit.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 7, pl.owner.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 8, pl.start_date.as_str())
        .map_err(xe)?;
    sheet
        .write_string(r, 9, pl.end_date.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 10, pl.status.as_str()).map_err(xe)?;
    sheet.write_string(r, 11, pl.remark.as_str()).map_err(xe)?;
    Ok(())
}

fn write_regulation_row(sheet: &mut Worksheet, r: u32, rg: &Regulation) -> Result<(), String> {
    sheet.write_number(r, 0, rg.seq_no as f64).map_err(xe)?;
    sheet.write_string(r, 1, rg.year.as_str()).map_err(xe)?;
    sheet.write_string(r, 2, rg.title.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 3, rg.category.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 4, rg.doc_no.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 5, rg.summary.as_str())
        .map_err(xe)?;
    sheet.write_string(r, 6, rg.url.as_str()).map_err(xe)?;
    sheet
        .write_string(r, 7, rg.updated_date.as_str())
        .map_err(xe)?;
    Ok(())
}

/// 导出某一类型的数据：按配置的状态/分类拆分为多个工作表（含「未分类」），sheet 名即类型名；
/// year 非空时只导出该年度的记录
pub fn export_workbook(
    kind: Kind,
    data: &AllData,
    path: &str,
    groups: &[String],
    year: Option<&str>,
) -> Result<ExportSummary, String> {
    let mut wb = Workbook::new();
    let amt = amount_format();
    let mut count = 0usize;
    let mut sheets = 0usize;
    let mut used = HashSet::new();
    let plan_names: HashMap<i64, String> = data
        .plans
        .iter()
        .map(|p| (p.id, p.name.clone()))
        .collect();
    let match_year = |y: &str| year.map(|f| y == f).unwrap_or(true);

    for group in groups
        .iter()
        .map(|s| s.as_str())
        .chain(std::iter::once(UNCLASSIFIED))
    {
        let sheet = setup_sheet(
            &mut wb,
            &sheet_name_for(group, &mut used),
            kind.headers(),
            kind.widths(),
        )?;
        sheets += 1;
        let mut r = 1u32;
        // 按序号升序导出，便于在表格里对照与回填
        match kind {
            Kind::Projects => {
                let mut items: Vec<&Project> = data
                    .projects
                    .iter()
                    .filter(|p| match_year(&p.year) && group_of(groups, &p.audit_type) == group)
                    .collect();
                items.sort_by_key(|p| p.seq.trim().parse::<i64>().unwrap_or(0));
                for p in items {
                    write_project_row(sheet, r, p, &plan_names, &amt)?;
                    r += 1;
                    count += 1;
                }
            }
            Kind::Issues => {
                let mut items: Vec<&Issue> = data
                    .issues
                    .iter()
                    .filter(|it| match_year(&it.year) && group_of(groups, &it.category) == group)
                    .collect();
                items.sort_by_key(|it| it.seq_no);
                for it in items {
                    write_issue_row(sheet, r, it)?;
                    r += 1;
                    count += 1;
                }
            }
            Kind::Plans => {
                let mut items: Vec<&Plan> = data
                    .plans
                    .iter()
                    .filter(|pl| match_year(&pl.year) && group_of(groups, &pl.audit_type) == group)
                    .collect();
                items.sort_by_key(|pl| pl.seq_no);
                for pl in items {
                    write_plan_row(sheet, r, pl, &plan_names)?;
                    r += 1;
                    count += 1;
                }
            }
            Kind::Regulations => {
                let mut items: Vec<&Regulation> = data
                    .regulations
                    .iter()
                    .filter(|rg| match_year(&rg.year) && group_of(groups, &rg.category) == group)
                    .collect();
                items.sort_by_key(|rg| rg.seq_no);
                for rg in items {
                    write_regulation_row(sheet, r, rg)?;
                    r += 1;
                    count += 1;
                }
            }
        }
    }

    wb.save(path).map_err(xe)?;
    Ok(ExportSummary {
        label: kind.label(),
        count,
        sheets,
    })
}

fn option_text(options: &HashMap<String, Vec<String>>, key: &str) -> String {
    options
        .get(key)
        .map(|v| v.join(" / "))
        .unwrap_or_default()
}

fn enum_lines(kind: Kind, options: &HashMap<String, Vec<String>>) -> Vec<String> {
    match kind {
        Kind::Projects => vec![
            format!("   · 审计类型：{}", option_text(options, "auditType")),
            format!("   · 进度状态：{}", option_text(options, "projectStatus")),
            format!("   · 是否经过审计：{}", YES_NO.join(" / ")),
        ],
        Kind::Issues => vec![
            format!("   · 问题分类：{}", option_text(options, "issueCategory")),
            format!("   · 销号状态：{}", option_text(options, "issueStatus")),
        ],
        Kind::Plans => vec![
            format!("   · 审计类型：{}", option_text(options, "auditType")),
            format!("   · 计划状态：{}", option_text(options, "planStatus")),
        ],
        Kind::Regulations => vec![format!("   · 分类：{}", option_text(options, "regCategory"))],
    }
}

fn template_lines(kind: Kind, options: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut lines = vec![
        "内审工作台 · Excel 导入模板填写说明".to_string(),
        String::new(),
        format!(
            "1. 本模板用于导入「{}」数据：第 1 行为表头，请勿修改列名，从第 2 行开始填写。",
            kind.label()
        ),
        "2. 日期格式统一为 YYYY-MM-DD（如 2026-03-31），也兼容 YYYY/M/D、YYYY.M.D；Excel 日期单元格可直接识别。".to_string(),
        "3. 金额单位为元，可填写数字或带千分位/¥ 符号的文本（如 1,234.50），系统自动换算为分保存；盈亏可填负数。".to_string(),
        format!("4. 必填项：{}。", kind.required_column()),
        "5. 「序号」由系统自动生成（导出时用于对照），导入时忽略该列，无需手工填写。".to_string(),
        "6. 导入规则：按去重键匹配已有记录则整行覆盖（表格中留空的单元格也会覆盖原值），未匹配则新增（新记录自动接号）。".to_string(),
        "7. 一个工作簿可包含多个工作表，仅解析含表头（必填列）的工作表；当工作表名恰为某个可选值（如「财务收支审计」「财务管理」）时，留空的审计类型/分类列会按表名自动填充。".to_string(),
        "8. 下拉字段可留空，填写其他值该行会被标记为错误：".to_string(),
    ];
    lines.extend(enum_lines(kind, options));
    lines.push(
        "9. 「年度」填写 4 位年份（如 2026），留空时按日期字段自动推断。"
            .to_string(),
    );
    if kind == Kind::Projects {
        lines.push(
            "10. 「所属计划」填写计划名称，需与系统内已有计划一致才能自动关联（集团级与公司级同名时优先关联公司级），未匹配则留空。"
                .to_string(),
        );
    } else if kind == Kind::Plans {
        lines.push(
            "10. 按「计划级别」列填写级别导入（留空默认公司级）；集团级计划可填「所属公司级计划」（按公司级计划名称匹配，未匹配则留空）。"
                .to_string(),
        );
    }
    lines
}

/// 生成某一类型的导入模板（数据表 + 填写说明，可选值来自当前配置）
pub fn export_template(
    kind: Kind,
    options: &HashMap<String, Vec<String>>,
    path: &str,
) -> Result<(), String> {
    let mut wb = Workbook::new();
    setup_sheet(&mut wb, kind.label(), kind.headers(), kind.widths())?;

    let sheet = wb.add_worksheet();
    sheet.set_name("填写说明").map_err(xe)?;
    sheet.set_column_width(0, 120).map_err(xe)?;
    let title_fmt = Format::new().set_bold().set_font_color(Color::RGB(0x1F4E79));
    for (i, line) in template_lines(kind, options).iter().enumerate() {
        if i == 0 {
            sheet
                .write_string_with_format(i as u32, 0, line.as_str(), &title_fmt)
                .map_err(xe)?;
        } else {
            sheet.write_string(i as u32, 0, line.as_str()).map_err(xe)?;
        }
    }
    wb.save(path).map_err(xe)?;
    Ok(())
}
