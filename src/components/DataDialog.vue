<script setup lang="ts">
import { ref, watch } from "vue";
import { open, save } from "@tauri-apps/plugin-dialog";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { reload, ui } from "../store";
import type { BackupInfo } from "../types";
import { errText, timestampForFile } from "../utils";

const busy = ref<"" | "backup" | "restore" | "export" | "import">("");
const latest = ref<BackupInfo | null>(null);

async function refreshLatest() {
  try {
    latest.value = (await api.getBackupStatus()).latest;
  } catch {
    latest.value = null;
  }
}

watch(
  () => ui.dataOpen,
  (open) => {
    if (open) void refreshLatest();
  },
  { immediate: true },
);

function close() {
  if (busy.value) return;
  ui.dataOpen = false;
}

async function onBackupNow() {
  if (busy.value) return;
  busy.value = "backup";
  try {
    const info = await api.backupNow();
    latest.value = info;
    await message(`已生成备份：${info.createdAt}\n\n保存位置：${info.path}`, {
      title: "备份完成",
      kind: "info",
    });
  } catch (e) {
    await message(`备份失败：${errText(e)}`, { title: "备份", kind: "error" });
  } finally {
    busy.value = "";
  }
}

async function onRestore() {
  const info = latest.value;
  if (busy.value || !info) return;
  const ok = await confirm(
    `将恢复到备份：${info.createdAt}\n\n恢复会覆盖当前全部业务数据，该时间之后的修改将丢失（恢复前会自动备份当前数据）。\n\n确定恢复吗？`,
    { title: "恢复数据", kind: "warning", okLabel: "恢复", cancelLabel: "取消" },
  );
  if (!ok) return;
  busy.value = "restore";
  try {
    const restored = await api.restoreLatest();
    await reload();
    await message(`已恢复到 ${restored.createdAt} 的备份。\n\n恢复前的数据已自动备份。`, {
      title: "恢复完成",
      kind: "info",
    });
  } catch (e) {
    await message(`恢复失败：${errText(e)}`, { title: "恢复数据", kind: "error" });
  } finally {
    busy.value = "";
  }
}

async function onExportMigration() {
  if (busy.value) return;
  busy.value = "export";
  try {
    const target = await save({
      title: "导出迁移包",
      defaultPath: `内审工作台_迁移_${timestampForFile()}.awdb`,
      filters: [{ name: "内审工作台迁移包", extensions: ["awdb"] }],
    });
    if (!target) return;
    const info = await api.exportMigration(target);
    await message(
      `迁移包已导出：${info.path}\n\n项目 ${info.projects} 个、问题 ${info.issues} 个、计划 ${info.plans} 个、法规 ${info.regulations} 条、工作项目 ${info.workProjects} 个。\n\n请将文件拷贝到新电脑，在新电脑上使用「导入迁移包」。`,
      { title: "导出迁移包", kind: "info" },
    );
  } catch (e) {
    await message(`导出迁移包失败：${errText(e)}`, { title: "导出迁移包", kind: "error" });
  } finally {
    busy.value = "";
  }
}

async function onImportMigration() {
  if (busy.value) return;
  busy.value = "import";
  try {
    const selected = await open({
      multiple: false,
      title: "选择迁移包",
      filters: [{ name: "内审工作台迁移包", extensions: ["awdb", "db"] }],
    });
    if (!selected || Array.isArray(selected)) return;
    const info = await api.peekMigration(selected);
    const ok = await confirm(
      `迁移包时间：${info.createdAt}\n数据量：项目 ${info.projects} 个、问题 ${info.issues} 个、计划 ${info.plans} 个、法规 ${info.regulations} 条、工作项目 ${info.workProjects} 个\n\n导入会覆盖本机全部数据（导入前会自动备份当前数据）。\n\n确定导入吗？`,
      { title: "导入迁移包", kind: "warning", okLabel: "导入", cancelLabel: "取消" },
    );
    if (!ok) return;
    const imported = await api.importMigration(selected);
    await reload();
    await message(
      `已导入 ${imported.createdAt} 的迁移包：项目 ${imported.projects} 个、问题 ${imported.issues} 个、计划 ${imported.plans} 个、法规 ${imported.regulations} 条、工作项目 ${imported.workProjects} 个。\n\n导入前的数据已自动备份。`,
      { title: "导入完成", kind: "info" },
    );
  } catch (e) {
    await message(`导入迁移包失败：${errText(e)}`, { title: "导入迁移包", kind: "error" });
  } finally {
    busy.value = "";
  }
}
</script>

<template>
  <div class="modal-overlay" :class="{ open: ui.dataOpen }" @click.self="close">
    <div class="modal-card wide">
      <div class="modal-head">
        <h3>数据管理</h3>
        <button class="modal-close" type="button" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="data-section">
          <h4>本机快照</h4>
          <div class="data-desc">
            每次关闭软件时自动备份，保留最近 5 份，用于误删、误改后的回滚。<br />
            最近备份：<b>{{ latest ? latest.createdAt : "暂无" }}</b>
          </div>
          <div class="data-actions">
            <button
              class="btn btn-ghost"
              :disabled="busy !== ''"
              type="button"
              @click="onBackupNow"
            >
              {{ busy === "backup" ? "备份中…" : "立即备份一次" }}
            </button>
            <button
              class="btn btn-ghost"
              :disabled="!latest || busy !== ''"
              type="button"
              @click="onRestore"
            >
              {{ busy === "restore" ? "恢复中…" : "恢复到最近一次备份" }}
            </button>
          </div>
        </div>

        <div class="data-section">
          <h4>换机迁移</h4>
          <div class="data-desc">
            导出为单个 .awdb 迁移包（含全部业务数据与设置），拷贝到新电脑后导入即可；导入会覆盖本机数据，导入前自动备份。
          </div>
          <div class="data-actions">
            <button class="btn btn-ghost" :disabled="busy !== ''" type="button" @click="onExportMigration">
              {{ busy === "export" ? "导出中…" : "导出迁移包" }}
            </button>
            <button class="btn btn-primary" :disabled="busy !== ''" type="button" @click="onImportMigration">
              {{ busy === "import" ? "导入中…" : "导入迁移包" }}
            </button>
          </div>
        </div>

        <div class="form-actions">
          <button class="btn btn-ghost" type="button" @click="close">关闭</button>
        </div>
      </div>
    </div>
  </div>
</template>
