<script setup lang="ts">
import { onMounted, ref, watchEffect } from "vue";
import { message } from "./appDialog";
import TopBar from "./components/TopBar.vue";
import OverviewPanel from "./components/OverviewPanel.vue";
import ProjectsPanel from "./components/ProjectsPanel.vue";
import IssuesPanel from "./components/IssuesPanel.vue";
import PlansPanel from "./components/PlansPanel.vue";
import RegulationsPanel from "./components/RegulationsPanel.vue";
import WorkProjectsPanel from "./components/WorkProjectsPanel.vue";
import RecordModal from "./components/RecordModal.vue";
import ImportDialog from "./components/ImportDialog.vue";
import DataDialog from "./components/DataDialog.vue";
import OptionsDialog from "./components/OptionsDialog.vue";
import AppDialog from "./components/AppDialog.vue";
import UpdateDialog from "./components/UpdateDialog.vue";
import { reload, store, years } from "./store";
import { errText } from "./utils";

const tabs = [
  { key: "overview", label: "总览" },
  { key: "plans", label: "审计计划" },
  { key: "workProjects", label: "工作项目" },
  { key: "projects", label: "审计项目" },
  { key: "issues", label: "问题整改" },
  { key: "regulations", label: "法规制度" },
] as const;

// 侧边栏收起状态记忆在本机，收起后仅保留图标为表格让出横向空间
const sidebarCollapsed = ref(localStorage.getItem("aw.sidebarCollapsed") === "1");

function toggleSidebar(): void {
  sidebarCollapsed.value = !sidebarCollapsed.value;
  localStorage.setItem("aw.sidebarCollapsed", sidebarCollapsed.value ? "1" : "0");
}

function onYearChange(e: Event) {
  store.currentYear = (e.target as HTMLSelectElement).value;
}

// 当前年度已不在数据中时回落到「全部年度」
watchEffect(() => {
  if (store.currentYear && !years.value.includes(store.currentYear)) {
    store.currentYear = "";
  }
});

onMounted(async () => {
  try {
    await reload();
  } catch (e) {
    store.loadError = errText(e);
    await message(`读取本地数据库失败：${errText(e)}`, { title: "启动失败", kind: "error" });
  }
});
</script>

<template>
  <TopBar />
  <div class="wrap">
    <div class="layout">
      <aside class="sidebar" :class="{ collapsed: sidebarCollapsed }">
        <nav class="side-nav">
          <button
            v-for="t in tabs"
            :key="t.key"
            class="side-link"
            :class="{ active: store.activeTab === t.key }"
            :title="sidebarCollapsed ? t.label : undefined"
            @click="store.activeTab = t.key"
          >
            <svg v-if="t.key === 'overview'" fill="none" height="18" viewBox="0 0 24 24" width="18">
              <rect height="7" rx="1.5" stroke="currentColor" stroke-width="1.8" width="7" x="3" y="3" />
              <rect height="7" rx="1.5" stroke="currentColor" stroke-width="1.8" width="7" x="14" y="3" />
              <rect height="7" rx="1.5" stroke="currentColor" stroke-width="1.8" width="7" x="3" y="14" />
              <rect height="7" rx="1.5" stroke="currentColor" stroke-width="1.8" width="7" x="14" y="14" />
            </svg>
            <svg v-else-if="t.key === 'plans'" fill="none" height="18" viewBox="0 0 24 24" width="18">
              <rect height="16" rx="2" stroke="currentColor" stroke-width="1.8" width="18" x="3" y="5" />
              <path d="M3 9h18M8 3v4M16 3v4" stroke="currentColor" stroke-linecap="round" stroke-width="1.8" />
            </svg>
            <svg v-else-if="t.key === 'projects'" fill="none" height="18" viewBox="0 0 24 24" width="18">
              <path
                d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z"
                stroke="currentColor"
                stroke-linejoin="round"
                stroke-width="1.8"
              />
            </svg>
            <svg v-else-if="t.key === 'issues'" fill="none" height="18" viewBox="0 0 24 24" width="18">
              <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.8" />
              <path
                d="M8.5 12.5l2.5 2.5 4.5-5"
                stroke="currentColor"
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="1.8"
              />
            </svg>
            <svg v-else-if="t.key === 'regulations'" fill="none" height="18" viewBox="0 0 24 24" width="18">
              <path
                d="M4 5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5z"
                stroke="currentColor"
                stroke-width="1.8"
              />
              <path d="M8 8h8M8 12h8M8 16h5" stroke="currentColor" stroke-linecap="round" stroke-width="1.8" />
            </svg>
            <svg v-else fill="none" height="18" viewBox="0 0 24 24" width="18">
              <rect height="13" rx="2" stroke="currentColor" stroke-width="1.8" width="18" x="3" y="7" />
              <path
                d="M9 7V5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2M3 12h18"
                stroke="currentColor"
                stroke-linejoin="round"
                stroke-width="1.8"
              />
            </svg>
            <span class="side-label">{{ t.label }}</span>
          </button>
          <button
            class="side-toggle"
            :title="sidebarCollapsed ? '展开导航栏' : '收起导航栏'"
            type="button"
            @click="toggleSidebar"
          >
            <svg :style="{ transform: sidebarCollapsed ? 'rotate(180deg)' : 'none' }" fill="none" height="14" viewBox="0 0 24 24" width="14">
              <path d="M14 6l-6 6 6 6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" />
            </svg>
            <span class="side-label">收起导航</span>
          </button>
        </nav>
      </aside>
      <main class="content">
        <div class="year-bar">
          <span class="year-label">当前年度</span>
          <select :value="store.currentYear" @change="onYearChange">
            <option value="">全部年度</option>
            <option v-for="y in years" :key="y" :value="y">{{ y }}年</option>
          </select>
          <span class="year-tip">切换后，各模块与总览只显示该年度的数据</span>
        </div>
        <OverviewPanel v-show="store.activeTab === 'overview'" />
        <PlansPanel v-show="store.activeTab === 'plans'" />
        <ProjectsPanel v-show="store.activeTab === 'projects'" />
        <IssuesPanel v-show="store.activeTab === 'issues'" />
        <RegulationsPanel v-show="store.activeTab === 'regulations'" />
        <WorkProjectsPanel v-show="store.activeTab === 'workProjects'" />
      </main>
    </div>
  </div>
  <RecordModal />
  <ImportDialog />
  <DataDialog />
  <OptionsDialog />
  <AppDialog />
  <UpdateDialog />
</template>
