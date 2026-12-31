import { open, save } from "@tauri-apps/plugin-dialog";
import { message } from "./appDialog";
import { api } from "./api";
import { store, ui } from "./store";
import type { TableKey } from "./types";
import { errText, timestampForFile } from "./utils";

/** 各数据类型的显示名（与后端 Kind::label 保持一致；工作项目不支持 Excel 导入导出） */
export const KIND_LABELS: Record<TableKey, string> = {
  plans: "审计计划",
  projects: "审计项目",
  issues: "问题整改",
  regulations: "法规制度",
  workProjects: "工作项目",
};

/** 菜单内导入：选择文件后打开预览，类型由当前菜单决定 */
export async function pickImportExcel(kind: TableKey): Promise<void> {
  try {
    const selected = await open({
      multiple: false,
      title: `选择要导入的${KIND_LABELS[kind]} Excel 文件`,
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx", "xls"] }],
    });
    if (!selected || Array.isArray(selected)) return;
    ui.importKind = kind;
    ui.importPath = selected;
    ui.importOpen = true;
  } catch (e) {
    await message(`选择文件失败：${errText(e)}`, { title: "导入 Excel", kind: "error" });
  }
}

let exporting = false;

/** 菜单内导出：按状态/分类拆分为多个工作表 */
export async function exportExcel(kind: TableKey): Promise<void> {
  if (exporting) return;
  exporting = true;
  try {
    const target = await save({
      title: `导出${KIND_LABELS[kind]}`,
      defaultPath: `内审工作台_${KIND_LABELS[kind]}_${timestampForFile()}.xlsx`,
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx"] }],
    });
    if (!target) return;
    const res = await api.exportExcel(kind, target, store.currentYear || null);
    await message(`${res.summary}\n\n保存位置：${res.path}`, {
      title: "导出成功",
      kind: "info",
    });
  } catch (e) {
    await message(`导出失败：${errText(e)}`, { title: "导出 Excel", kind: "error" });
  } finally {
    exporting = false;
  }
}
