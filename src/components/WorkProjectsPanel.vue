<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { WORK_PROJECT_STATUS } from "../options";
import { matchYear, reload, store, ui } from "../store";
import type { TableColumn, WorkProject } from "../types";
import { errText, fmtDate, statusClass } from "../utils";
import RecordTable from "./RecordTable.vue";

const q = ref("");
const filter = ref("");

const columns: TableColumn[] = [
  { key: "name", label: "项目名称", locked: true },
  { key: "status", label: "状态", width: "120px", align: "center" },
  { key: "owner", label: "负责人", width: "100px" },
  { key: "startDate", label: "开始日期", width: "120px", align: "center" },
  { key: "endDate", label: "结束日期", width: "120px", align: "center" },
  { key: "folderPath", label: "文件夹路径", width: "220px" },
  { key: "actions", label: "操作", width: "170px", locked: true, align: "center" },
];

const rows = computed<WorkProject[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.workProjects
    .filter((r) => {
      if (!matchYear(r)) return false;
      if (f && (r.status || "") !== f) return false;
      if (kw) {
        const hay = `${r.name || ""} ${r.owner || ""} ${r.folderPath || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => b.id - a.id);
});

const stats = computed(() => {
  let total = 0;
  const sc: Record<string, number> = {};
  for (const r of store.workProjects) {
    if (!matchYear(r)) continue;
    total++;
    const s = r.status || "未分类";
    sc[s] = (sc[s] || 0) + 1;
  }
  return { total, sc };
});

/* ---------------- 状态切换弹出菜单 ---------------- */
const STATUS_MENU_WIDTH = 132;
const STATUS_MENU_HEIGHT = 128;
const statusMenu = ref<{ id: number; left: number; top: number } | null>(null);
const changingId = ref<number | null>(null);

const menuRow = computed<WorkProject | null>(() => {
  if (!statusMenu.value) return null;
  return store.workProjects.find((r) => r.id === statusMenu.value?.id) ?? null;
});

function toggleStatusMenu(row: WorkProject, e: MouseEvent): void {
  if (statusMenu.value?.id === row.id) {
    statusMenu.value = null;
    return;
  }
  const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
  let top = rect.bottom + 6;
  if (top + STATUS_MENU_HEIGHT > window.innerHeight) {
    top = Math.max(8, rect.top - STATUS_MENU_HEIGHT - 6);
  }
  const left = Math.max(
    8,
    Math.min(rect.right - STATUS_MENU_WIDTH, window.innerWidth - STATUS_MENU_WIDTH - 8),
  );
  statusMenu.value = { id: row.id, left, top };
}

function closeStatusMenu(): void {
  statusMenu.value = null;
}

function onDocClick(e: MouseEvent): void {
  if (!statusMenu.value) return;
  const target = e.target as HTMLElement;
  if (!target.closest(".wp-status-list")) closeStatusMenu();
}

function onViewportChange(): void {
  if (statusMenu.value) closeStatusMenu();
}

onMounted(() => {
  document.addEventListener("click", onDocClick);
  window.addEventListener("scroll", onViewportChange, true);
  window.addEventListener("resize", onViewportChange);
});

onBeforeUnmount(() => {
  document.removeEventListener("click", onDocClick);
  window.removeEventListener("scroll", onViewportChange, true);
  window.removeEventListener("resize", onViewportChange);
});

async function changeStatus(r: WorkProject, status: string): Promise<void> {
  closeStatusMenu();
  if (status === r.status || changingId.value !== null) return;
  changingId.value = r.id;
  try {
    await api.setWorkProjectStatus(r.id, status);
    await reload();
  } catch (e) {
    await message(`状态切换失败：${errText(e)}`, { title: "切换状态", kind: "error" });
  } finally {
    changingId.value = null;
  }
}

function onPickStatus(status: string): void {
  const row = menuRow.value;
  if (!row) return;
  void changeStatus(row, status);
}

/* ---------------- 新增 / 编辑 / 打开 / 删除 ---------------- */
function openAdd() {
  ui.modal = { kind: "workProjects", record: null };
}

function openEdit(r: WorkProject) {
  ui.modal = { kind: "workProjects", record: { ...r } };
}

async function openFolder(r: WorkProject) {
  const path = (r.folderPath || "").trim();
  if (!path) {
    await message("该项目未设置文件夹路径，请先编辑项目选择文件夹。", {
      title: "打开文件夹",
      kind: "warning",
    });
    return;
  }
  try {
    await api.openFolder(path);
  } catch (e) {
    await message(`无法打开文件夹：${errText(e)}`, { title: "打开文件夹", kind: "warning" });
  }
}

async function onDelete(r: WorkProject) {
  const ok = await confirm(
    `确定删除工作项目「${r.name}」吗？仅删除项目记录，不会删除对应文件夹及其中文件。`,
    {
      title: "删除工作项目",
      kind: "warning",
      okLabel: "删除",
      cancelLabel: "取消",
    },
  );
  if (!ok) return;
  try {
    await api.deleteRecord("workProjects", r.id);
    await reload();
  } catch (e) {
    await message(`删除失败：${errText(e)}`, { title: "删除工作项目", kind: "error" });
  }
}
</script>

<template>
  <div>
    <div class="stat-strip">
      <div class="stat-box">
        <div class="num blue">{{ stats.total }}</div>
        <div class="lbl">工作项目总数</div>
      </div>
      <div class="stat-box">
        <div class="num">{{ stats.sc["筹备中"] || 0 }}</div>
        <div class="lbl">筹备中</div>
      </div>
      <div class="stat-box">
        <div class="num amber">{{ stats.sc["进行中"] || 0 }}</div>
        <div class="lbl">进行中</div>
      </div>
      <div class="stat-box">
        <div class="num green">{{ stats.sc["完成归档"] || 0 }}</div>
        <div class="lbl">完成归档</div>
      </div>
    </div>

    <div class="toolbar">
      <div class="filter-group">
        <input v-model="q" class="search" placeholder="搜索项目名称 / 负责人 / 文件夹路径" type="search" />
        <select v-model="filter">
          <option value="">全部状态</option>
          <option v-for="s in WORK_PROJECT_STATUS" :key="s" :value="s">{{ s }}</option>
        </select>
      </div>
      <div class="toolbar-actions">
        <button class="btn btn-primary" @click="openAdd">
          <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
            <path d="M12 5v14M5 12h14" stroke="currentColor" stroke-linecap="round" stroke-width="2" />
          </svg>
          新增项目
        </button>
      </div>
    </div>

    <div class="local-hint">
      <svg fill="none" height="14" viewBox="0 0 24 24" width="14">
        <path
          d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z"
          stroke="currentColor"
          stroke-linejoin="round"
          stroke-width="1.8"
        />
        <path
          d="M9 12l2 2 4-4"
          stroke="currentColor"
          stroke-linecap="round"
          stroke-linejoin="round"
          stroke-width="1.8"
        />
      </svg>
      数据保存在本机 SQLite 数据库，不上传云端；仅打开本机文件夹，不读取、不修改文件夹内容
    </div>

    <RecordTable
      :columns="columns"
      :rows="rows"
      empty-hint="点击右上角「新增项目」登记日常工作项目"
      empty-title="暂无工作项目"
      entity-label="工作项目"
      kind="workProjects"
      storage-key="workProjects"
    >
      <template #cell-name="{ row }">
        <button
          class="link-btn wp-name"
          :title="row.folderPath ? `打开文件夹：${row.folderPath}` : '未设置文件夹路径'"
          type="button"
          @click.stop="openFolder(row)"
        >
          {{ row.name }}
        </button>
      </template>
      <template #cell-status="{ row }">
        <button
          :class="['pill', statusClass(row.status), 'wp-status-btn']"
          :disabled="changingId === row.id"
          title="点击切换状态"
          type="button"
          @click.stop="toggleStatusMenu(row, $event)"
        >
          {{ row.status || "未设置" }}
          <svg fill="none" height="10" viewBox="0 0 24 24" width="10">
            <path
              d="M6 9l6 6 6-6"
              stroke="currentColor"
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2.4"
            />
          </svg>
        </button>
      </template>
      <template #cell-owner="{ row }">{{ row.owner || "-" }}</template>
      <template #cell-startDate="{ row }">{{ fmtDate(row.startDate) || "-" }}</template>
      <template #cell-endDate="{ row }">{{ fmtDate(row.endDate) || "-" }}</template>
      <template #cell-folderPath="{ row }">{{ row.folderPath || "-" }}</template>
      <template #cell-actions="{ row }">
        <div class="row-actions">
          <button class="link-btn" type="button" @click="openFolder(row)">打开文件夹</button>
          <button class="link-btn" type="button" @click="openEdit(row)">编辑</button>
          <button class="link-btn danger" type="button" @click="onDelete(row)">删除</button>
        </div>
      </template>
      <template #expand="{ row }">
        <section>
          <div class="detail-sec-title">项目详情</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">年度</span><span class="detail-value">{{ row.year || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">状态</span><span class="detail-value">{{ row.status || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">负责人</span><span class="detail-value">{{ row.owner || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">开始日期</span><span class="detail-value">{{ fmtDate(row.startDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">结束日期</span><span class="detail-value">{{ fmtDate(row.endDate) || "-" }}</span></div>
            <div class="detail-item">
              <span class="detail-label">文件夹路径</span>
              <span class="detail-value">{{ row.folderPath || "-" }}</span>
            </div>
          </div>
        </section>
      </template>
    </RecordTable>

    <Teleport to="body">
      <div
        v-if="statusMenu"
        class="wp-status-list"
        :style="{ left: statusMenu.left + 'px', top: statusMenu.top + 'px' }"
        @click.stop
      >
        <button
          v-for="s in WORK_PROJECT_STATUS"
          :key="s"
          :class="['wp-status-option', { active: menuRow?.status === s }]"
          type="button"
          @click="onPickStatus(s)"
        >
          <span :class="['pill', statusClass(s)]">{{ s }}</span>
        </button>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.wp-name{font-size:13.5px;font-weight:600;color:var(--text);max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:inline-block;vertical-align:bottom;text-align:left}
.wp-name:hover{color:var(--primary-light)}
.wp-status-btn{display:inline-flex;align-items:center;gap:4px;border:none;font-family:inherit;line-height:1.5;cursor:pointer}
.wp-status-btn svg{opacity:.65;flex:none}
.wp-status-btn:disabled{opacity:.6;cursor:default}
.wp-status-list{position:fixed;z-index:120;width:132px;background:#fff;border:1px solid var(--line);border-radius:10px;box-shadow:0 14px 34px rgba(15,23,42,.16);padding:6px;display:flex;flex-direction:column;gap:2px}
.wp-status-option{display:flex;align-items:center;justify-content:center;width:100%;padding:5px 8px;border:none;border-radius:7px;background:none;font-family:inherit;cursor:pointer}
.wp-status-option:hover{background:#f2f5f9}
.wp-status-option.active{background:#eef2f7}
.wp-status-option .pill{width:100%;text-align:center}
</style>
