<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { message } from "../appDialog";
import { reload, ui } from "../store";
import { errText } from "../utils";
import { checkForUpdate, requestInstall, updater } from "../updater";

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
    // 静默检查只提示状态，用户点击胶囊时再弹窗确认安装
    await requestInstall();
    return;
  }
  await checkForUpdate(false);
}

const refreshing = ref(false);
const refreshed = ref(false);
let refreshTimer = 0;

async function onRefresh() {
  if (refreshing.value) return;
  refreshing.value = true;
  refreshed.value = false;
  window.clearTimeout(refreshTimer);
  try {
    await reload();
    refreshed.value = true;
    refreshTimer = window.setTimeout(() => {
      refreshed.value = false;
    }, 1500);
  } catch (e) {
    await message(`刷新失败：${errText(e)}`, { title: "刷新数据", kind: "error" });
  } finally {
    refreshing.value = false;
  }
}

function openData() {
  ui.dataOpen = true;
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
        :disabled="refreshing"
        :title="'从本地数据库重新读取全部数据（外部修改数据库后可用）'"
        @click="onRefresh"
      >
        <svg
          :class="{ spinning: refreshing }"
          fill="none"
          height="16"
          viewBox="0 0 24 24"
          width="16"
        >
          <path
            d="M20 11a8 8 0 1 0-2.34 5.66M20 5v6h-6"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="1.8"
          />
        </svg>
        {{ refreshing ? "刷新中…" : refreshed ? "已刷新" : "刷新" }}
      </button>
      <button class="btn-link" title="数据管理：本机快照恢复、换机迁移" @click="openData">
        <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
          <ellipse cx="12" cy="5" rx="8" ry="3" stroke="currentColor" stroke-width="1.8" />
          <path
            d="M4 5v6c0 1.66 3.58 3 8 3s8-1.34 8-3V5M4 11v6c0 1.66 3.58 3 8 3s8-1.34 8-3v-6"
            stroke="currentColor"
            stroke-width="1.8"
          />
        </svg>
        数据
      </button>
      <button class="btn-link" title="设置（下拉选项配置）" @click="ui.settingsOpen = true">
        <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
          <circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="1.8" />
          <path
            d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.7 1.7 0 0 0-1.87-.34 1.7 1.7 0 0 0-1 1.55V21a2 2 0 1 1-4 0v-.09a1.7 1.7 0 0 0-1.11-1.55 1.7 1.7 0 0 0-1.87.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.7 1.7 0 0 0 .34-1.87 1.7 1.7 0 0 0-1.55-1H3a2 2 0 1 1 0-4h.09a1.7 1.7 0 0 0 1.55-1.11 1.7 1.7 0 0 0-.34-1.87l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.7 1.7 0 0 0 1.87.34H9a1.7 1.7 0 0 0 1-1.55V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 1 1.55 1.7 1.7 0 0 0 1.87-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.7 1.7 0 0 0-.34 1.87V9a1.7 1.7 0 0 0 1.55 1H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.51 1z"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="1.6"
          />
        </svg>
        设置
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
