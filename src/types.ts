export interface Project {
  id: number;
  year: string;
  seq: string;
  name: string;
  reportNo: string;
  businessMode: string;
  auditType: string;
  status: string;
  audited: string;
  manager: string;
  accountant: string;
  chief: string;
  planId: number | null;
  contractAmount: number | null;
  settlementAmount: number | null;
  mgmtFeeRate: string;
  mgmtFeePayable: number | null;
  salaryPayable: number | null;
  paidTotal: number | null;
  bookProfit: number | null;
  profitLoss: number | null;
  riskDepositPayable: number | null;
  riskDepositPaid: number | null;
  handoverDate: string;
  reportDate: string;
  submitDate: string;
  decisionDate: string;
  remark: string;
}

export interface Issue {
  id: number;
  year: string;
  seqNo: number;
  description: string;
  category: string;
  unit: string;
  status: string;
  foundDate: string;
  dueDate: string;
  closeDate: string;
  remark: string;
}

export interface Plan {
  id: number;
  year: string;
  seqNo: number;
  name: string;
  level: string;
  parentId: number | null;
  auditType: string;
  auditedUnit: string;
  owner: string;
  startDate: string;
  endDate: string;
  status: string;
  remark: string;
}

export interface Regulation {
  id: number;
  year: string;
  seqNo: number;
  title: string;
  category: string;
  docNo: string;
  summary: string;
  url: string;
  updatedDate: string;
}

export interface WorkProject {
  id: number;
  year: string;
  name: string;
  status: string;
  owner: string;
  startDate: string;
  endDate: string;
  folderPath: string;
}

export interface AllData {
  projects: Project[];
  issues: Issue[];
  plans: Plan[];
  regulations: Regulation[];
  workProjects: WorkProject[];
}

export type TableKey = "projects" | "issues" | "plans" | "regulations" | "workProjects";

/** 表格列定义：key 同时用于单元格插槽名 cell-<key> */
export interface TableColumn {
  key: string;
  label: string;
  /** 基准列宽（如 "120px"），作为按比例分配的权重；不填时名称类列默认 260、其余默认 120 */
  width?: string;
  align?: "left" | "right" | "center";
  /** 锁定列不可在「列展示」中隐藏（序号、名称、操作） */
  locked?: boolean;
  defaultHidden?: boolean;
}

export interface RowError {
  row: number;
  message: string;
}

export interface ImportPreview {
  fileName: string;
  label: string;
  newCount: number;
  existingCount: number;
  errorCount: number;
  errors: RowError[];
  notes: string[];
}

export interface ImportResult {
  summary: string;
  inserted: number;
  updated: number;
  failed: number;
}

export interface ExportResult {
  path: string;
  summary: string;
}

export interface BackupInfo {
  path: string;
  createdAt: string;
  sizeBytes: number;
}

export interface BackupStatus {
  latest: BackupInfo | null;
}

/** 迁移包信息（导出/导入前预览共用） */
export interface MigrationInfo {
  path: string;
  createdAt: string;
  sizeBytes: number;
  projects: number;
  issues: number;
  plans: number;
  regulations: number;
  workProjects: number;
  schemaVersion: number;
}
