<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { open, save, message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { ui } from "../store";
import { checkForUpdate, installUpdate, updater } from "../updater";
import { errText, timestampForFile } from "../utils";

const exporting = ref(false);

const updateLabel = computed(() => {
  switch (updater.status) {
    case "checking":
      return "检查更新中…";
    case "downloading":
      return `下载更新 ${updater.progress}%`;
    case "available":
      return `发现 v${updater.version}`;
    case "up-to-date":
      return "已是最新";
    case "error":
      return "更新失败";
    default:
      return "检查更新";
  }
});

async function onCheckUpdate() {
  if (updater.status === "available") {
    await installUpdate();
    return;
  }
  await checkForUpdate(false);
}

async function onImportExcel() {
  try {
    const selected = await open({
      multiple: false,
      title: "选择要导入的 Excel 文件",
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx", "xls"] }],
    });
    if (!selected || Array.isArray(selected)) return;
    ui.importPath = selected;
    ui.importOpen = true;
  } catch (e) {
    await message(`选择文件失败：${errText(e)}`, { title: "导入 Excel", kind: "error" });
  }
}

async function onExportExcel() {
  if (exporting.value) return;
  try {
    const target = await save({
      title: "导出为 Excel",
      defaultPath: `内审工作台_${timestampForFile()}.xlsx`,
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx"] }],
    });
    if (!target) return;
    exporting.value = true;
    const res = await api.exportExcel(target);
    await message(`${res.summary}\n\n保存位置：${res.path}`, {
      title: "导出成功",
      kind: "info",
    });
  } catch (e) {
    await message(`导出失败：${errText(e)}`, { title: "导出 Excel", kind: "error" });
  } finally {
    exporting.value = false;
  }
}

onMounted(() => {
  // 启动后静默检查一次更新（不打扰用户）
  window.setTimeout(() => {
    void checkForUpdate(true);
  }, 3000);
});
</script>

<template>
  <header class="topbar">
    <div class="brand">
      <svg aria-hidden="true" fill="none" height="30" viewBox="0 0 24 24" width="30">
        <rect fill="rgba(255,255,255,.16)" height="18" rx="4" width="18" x="3" y="3" />
        <path
          d="M8 7h8M8 12h8M8 17h4"
          stroke="#fff"
          stroke-linecap="round"
          stroke-width="1.8"
        />
      </svg>
      <div>
        <h1>内审工作台</h1>
        <span class="sub">审计项目 · 整改销号 · 法规归档</span>
      </div>
    </div>
    <div class="topbar-right">
      <button
        class="btn-link"
        title="从 Excel 批量导入（审计项目 / 问题整改 / 审计计划 / 法规制度）"
        @click="onImportExcel"
      >
        <svg fill="none" height="15" viewBox="0 0 24 24" width="15">
          <path
            d="M12 16V4m0 0l-4 4m4-4l4 4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
          />
        </svg>
        导入 Excel
      </button>
      <button
        class="btn-link"
        :disabled="exporting"
        title="导出全部数据为 Excel 工作簿（四个工作表）"
        @click="onExportExcel"
      >
        <svg fill="none" height="15" viewBox="0 0 24 24" width="15">
          <path
            d="M12 4v12m0 0l-4-4m4 4l4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
          />
        </svg>
        导出 Excel
      </button>
      <button
        class="sync"
        :class="{
          syncing: updater.status === 'checking' || updater.status === 'downloading',
          'has-update': updater.status === 'available',
          offline: updater.status === 'error',
        }"
        :title="
          updater.status === 'error'
            ? `上次检查：${updater.error}`
            : '点击检查更新（应用启动时也会自动检查）'
        "
        @click="onCheckUpdate"
      >
        <span class="dot"></span>
        <span>{{ updateLabel }}</span>
      </button>
    </div>
  </header>
</template>
