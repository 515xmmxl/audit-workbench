/** 下拉选项（与 src-tauri/src/models.rs 中的常量保持一致） */
export const AUDIT_TYPES = ["财务收支审计", "经济责任审计", "专项审计", "竣工决算审计"];
export const PROJECT_STATUS = ["待启动", "进行中", "现场结束", "报告阶段", "已完成"];
export const YES_NO = ["是", "否"];
export const ISSUE_CATEGORIES = ["财务管理", "内部控制", "工程管理", "合规风控", "其他"];
export const ISSUE_STATUS = ["未整改", "整改中", "已销号"];
export const REG_CATEGORIES = ["财务", "内控", "工程", "国资监管", "其他"];
export const PLAN_LEVELS = ["集团级", "公司级"];
export const PLAN_STATUS = ["计划中", "已立项", "进行中", "已完成", "已调整"];
/** 工作项目状态：固定三档，不走设置项配置（与后端 WORK_PROJECT_STATUS 保持一致） */
export const WORK_PROJECT_STATUS = ["筹备中", "进行中", "完成归档"];

export interface OptionGroupDef {
  key: string;
  label: string;
  defaults: string[];
}

/** 可在「设置」中编辑的下拉选项分组（与后端 options::GROUPS 保持一致） */
export const OPTION_GROUPS: OptionGroupDef[] = [
  { key: "auditType", label: "审计类型", defaults: AUDIT_TYPES },
  { key: "projectStatus", label: "项目进度状态", defaults: PROJECT_STATUS },
  { key: "issueCategory", label: "问题分类", defaults: ISSUE_CATEGORIES },
  { key: "issueStatus", label: "销号状态", defaults: ISSUE_STATUS },
  { key: "planLevel", label: "计划级别", defaults: PLAN_LEVELS },
  { key: "planStatus", label: "计划状态", defaults: PLAN_STATUS },
  { key: "regCategory", label: "法规分类", defaults: REG_CATEGORIES },
];
