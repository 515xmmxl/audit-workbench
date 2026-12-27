import { invoke } from "@tauri-apps/api/core";
import type {
  AllData,
  ExportResult,
  ImportPreview,
  ImportResult,
  Issue,
  Plan,
  Project,
  Regulation,
  TableKey,
} from "./types";

export const api = {
  getAll: () => invoke<AllData>("get_all"),

  saveProject: (record: Project) => invoke<number>("save_project", { record }),
  saveIssue: (record: Issue) => invoke<number>("save_issue", { record }),
  savePlan: (record: Plan) => invoke<number>("save_plan", { record }),
  saveRegulation: (record: Regulation) => invoke<number>("save_regulation", { record }),

  deleteRecord: (table: TableKey, id: number) => invoke<void>("delete_record", { table, id }),
  closeIssue: (id: number) => invoke<void>("close_issue", { id }),
  closeProject: (id: number) => invoke<void>("close_project", { id }),

  exportExcel: (path: string) => invoke<ExportResult>("export_excel", { path }),
  exportTemplate: (path: string) => invoke<void>("export_template", { path }),
  importPreview: (path: string) => invoke<ImportPreview>("import_preview", { path }),
  importApply: (path: string, mode: "skip" | "overwrite") =>
    invoke<ImportResult>("import_apply", { path, mode }),

  openUrl: (url: string) => invoke<void>("open_url", { url }),
};
