export interface Project {
  id: number;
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
  name: string;
  level: string;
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
  title: string;
  category: string;
  docNo: string;
  summary: string;
  url: string;
  updatedDate: string;
}

export interface AllData {
  projects: Project[];
  issues: Issue[];
  plans: Plan[];
  regulations: Regulation[];
}

export type TableKey = "projects" | "issues" | "plans" | "regulations";

export interface RowError {
  row: number;
  message: string;
}

export interface SheetPreview {
  sheetName: string;
  newCount: number;
  existingCount: number;
  errorCount: number;
  errors: RowError[];
  notes: string[];
}

export interface ImportPreview {
  fileName: string;
  sheets: SheetPreview[];
  totalNew: number;
  totalExisting: number;
  totalErrors: number;
}

export interface ImportResult {
  summary: string;
  inserted: number;
  updated: number;
  skipped: number;
  failed: number;
}

export interface ExportResult {
  path: string;
  summary: string;
}
