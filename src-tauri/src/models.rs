use serde::{Deserialize, Serialize};

/// 下拉选项（与前端 options.ts 保持一致）
pub const AUDIT_TYPES: [&str; 4] = ["财务收支审计", "经济责任审计", "专项审计", "竣工决算审计"];
pub const PROJECT_STATUS: [&str; 5] = ["待启动", "进行中", "现场结束", "报告阶段", "已完成"];
pub const YES_NO: [&str; 2] = ["是", "否"];
pub const ISSUE_CATEGORIES: [&str; 5] = ["财务管理", "内部控制", "工程管理", "合规风控", "其他"];
pub const ISSUE_STATUS: [&str; 3] = ["未整改", "整改中", "已销号"];
pub const REG_CATEGORIES: [&str; 5] = ["财务", "内控", "工程", "国资监管", "其他"];
pub const PLAN_LEVELS: [&str; 2] = ["集团级", "公司级"];
pub const PLAN_STATUS: [&str; 5] = ["计划中", "已立项", "进行中", "已完成", "已调整"];
/// 工作项目状态（固定三档，不走设置项配置，与前端 options.ts 保持一致）
pub const WORK_PROJECT_STATUS: [&str; 3] = ["筹备中", "进行中", "完成归档"];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub seq: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub report_no: String,
    #[serde(default)]
    pub business_mode: String,
    #[serde(default)]
    pub audit_type: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub audited: String,
    #[serde(default)]
    pub manager: String,
    #[serde(default)]
    pub accountant: String,
    #[serde(default)]
    pub chief: String,
    #[serde(default)]
    pub plan_id: Option<i64>,
    #[serde(default)]
    pub contract_amount: Option<i64>,
    #[serde(default)]
    pub settlement_amount: Option<i64>,
    #[serde(default)]
    pub mgmt_fee_rate: String,
    #[serde(default)]
    pub mgmt_fee_payable: Option<i64>,
    #[serde(default)]
    pub salary_payable: Option<i64>,
    #[serde(default)]
    pub paid_total: Option<i64>,
    #[serde(default)]
    pub book_profit: Option<i64>,
    #[serde(default)]
    pub profit_loss: Option<i64>,
    #[serde(default)]
    pub risk_deposit_payable: Option<i64>,
    #[serde(default)]
    pub risk_deposit_paid: Option<i64>,
    #[serde(default)]
    pub handover_date: String,
    #[serde(default)]
    pub report_date: String,
    #[serde(default)]
    pub submit_date: String,
    #[serde(default)]
    pub decision_date: String,
    #[serde(default)]
    pub remark: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub seq_no: i64,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub found_date: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub close_date: String,
    #[serde(default)]
    pub remark: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub seq_no: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub parent_id: Option<i64>,
    #[serde(default)]
    pub audit_type: String,
    #[serde(default)]
    pub audited_unit: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub end_date: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub remark: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Regulation {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub seq_no: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub doc_no: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub updated_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkProject {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub end_date: String,
    #[serde(default)]
    pub folder_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllData {
    pub projects: Vec<Project>,
    pub issues: Vec<Issue>,
    pub plans: Vec<Plan>,
    pub regulations: Vec<Regulation>,
    pub work_projects: Vec<WorkProject>,
}
