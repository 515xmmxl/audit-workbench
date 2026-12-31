import { invoke } from "@tauri-apps/api/core";
import type {
  AllData,
  BackupInfo,
  BackupStatus,
  ExportResult,
  ImportPreview,
  ImportResult,
  Issue,
  MigrationInfo,
  Plan,
  Project,
  Regulation,
  TableKey,
  WorkProject,
} from "./types";

export const api = {
  getAll: () => invoke<AllData>("get_all"),

  saveProject: (record: Project) => invoke<number>("save_project", { record }),
  saveIssue: (record: Issue) => invoke<number>("save_issue", { record }),
  savePlan: (record: Plan) => invoke<number>("save_plan", { record }),
  saveRegulation: (record: Regulation) => invoke<number>("save_regulation", { record }),
  saveWorkProject: (record: WorkProject) => invoke<number>("save_work_project", { record }),
  setWorkProjectStatus: (id: number, status: string) =>
    invoke<void>("set_work_project_status", { id, status }),

  deleteRecord: (table: TableKey, id: number) => invoke<void>("delete_record", { table, id }),
  deleteRecords: (table: TableKey, ids: number[]) =>
    invoke<void>("delete_records", { table, ids }),
  closeIssue: (id: number) => invoke<void>("close_issue", { id }),
  closeIssues: (ids: number[]) => invoke<void>("close_issues", { ids }),
  closeProject: (id: number) => invoke<void>("close_project", { id }),

  exportExcel: (kind: TableKey, path: string, year: string | null = null) =>
    invoke<ExportResult>("export_excel", { kind, path, year }),
  exportTemplate: (kind: TableKey, path: string) =>
    invoke<void>("export_template", { kind, path }),
  importPreview: (kind: TableKey, path: string) =>
    invoke<ImportPreview>("import_preview", { kind, path }),
  importApply: (kind: TableKey, path: string) =>
    invoke<ImportResult>("import_apply", { kind, path }),

  getOptions: () => invoke<Record<string, string[]>>("get_options"),
  saveOptions: (group: string, values: string[]) =>
    invoke<string[]>("save_options", { group, values }),
  resetOptions: (group: string) => invoke<string[]>("reset_options", { group }),

  getBackupStatus: () => invoke<BackupStatus>("get_backup_status"),
  restoreLatest: () => invoke<BackupInfo>("restore_latest"),
  backupNow: () => invoke<BackupInfo>("backup_now"),

  peekMigration: (path: string) => invoke<MigrationInfo>("peek_migration", { path }),
  exportMigration: (path: string) => invoke<MigrationInfo>("export_migration", { path }),
  importMigration: (path: string) => invoke<MigrationInfo>("import_migration", { path }),

  openUrl: (url: string) => invoke<void>("open_url", { url }),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
};
