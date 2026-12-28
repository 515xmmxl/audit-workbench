<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { ISSUE_STATUS } from "../options";
import { issueStats, matchYear, optionValues, reload, store, ui } from "../store";
import type { Issue } from "../types";
import { daysDiff, errText, fmtDate, statusClass } from "../utils";

const q = ref("");
const filter = ref("");

const rows = computed<Issue[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.issues
    .filter((r) => {
      if (!matchYear(r)) return false;
      if (f && (r.status || "") !== f) return false;
      if (kw) {
        const hay = `${r.description || ""} ${r.unit || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => {
      const da = a.status === "已销号" ? 1 : 0;
      const db = b.status === "已销号" ? 1 : 0;
      if (da !== db) return da - db;
      const x = fmtDate(a.dueDate);
      const y = fmtDate(b.dueDate);
      if (!x) return 1;
      if (!y) return -1;
      return x < y ? -1 : x > y ? 1 : 0;
    });
});

function isOverdue(r: Issue): boolean {
  if (r.status === "已销号") return false;
  const diff = r.dueDate ? daysDiff(fmtDate(r.dueDate)) : null;
  return diff !== null && diff < 0;
}

const selected = ref<number[]>([]);

function onToggleSelect(id: number, e: Event) {
  const checked = (e.target as HTMLInputElement).checked;
  if (checked) {
    if (!selected.value.includes(id)) selected.value.push(id);
  } else {
    selected.value = selected.value.filter((x) => x !== id);
  }
}

const selectedVisible = computed(() => {
  const ids = new Set(rows.value.map((r) => r.id));
  return selected.value.filter((id) => ids.has(id));
});

async function onBatchClose() {
  const ids = selectedVisible.value;
  if (!ids.length) {
    await message("请先勾选要销号的问题（卡片标题前的复选框）", {
      title: "批量销号",
      kind: "warning",
    });
    return;
  }
  try {
    await api.closeIssues(ids);
    selected.value = [];
    await reload();
    await message(`已批量销号 ${ids.length} 条问题（销号日期为今天）。`, {
      title: "批量销号",
      kind: "info",
    });
  } catch (e) {
    await message(`批量销号失败：${errText(e)}`, { title: "批量销号", kind: "error" });
  }
}

function openAdd() {
  ui.modal = { kind: "issues", record: null };
}
function openEdit(r: Issue) {
  ui.modal = { kind: "issues", record: { ...r } };
}

async function onDelete(r: Issue) {
  const ok = await confirm("确定删除这条问题记录吗？删除后不可恢复。", {
    title: "删除问题",
    kind: "warning",
    okLabel: "删除",
    cancelLabel: "取消",
  });
  if (!ok) return;
  try {
    await api.deleteRecord("issues", r.id);
    await reload();
  } catch (e) {
    await message(`删除失败：${errText(e)}`, { title: "删除问题", kind: "error" });
  }
}
</script>

<template>
  <div>
    <div class="stat-strip">
      <div class="stat-box">
        <div class="num">{{ issueStats.total }}</div>
        <div class="lbl">问题总数</div>
      </div>
      <div class="stat-box">
        <div class="num green">{{ issueStats.rate }}%</div>
        <div class="lbl">整改率</div>
      </div>
      <div class="stat-box">
        <div class="num red">{{ issueStats.overdue }}</div>
        <div class="lbl">逾期未销号</div>
      </div>
    </div>

    <div class="toolbar">
      <input v-model="q" class="search" placeholder="搜索问题描述 / 责任单位" type="search" />
      <select v-model="filter">
        <option value="">全部</option>
        <option v-for="s in optionValues('issueStatus', ISSUE_STATUS)" :key="s" :value="s">{{ s }}</option>
      </select>
      <button class="btn btn-ghost" title="将勾选的问题批量销号（销号日期为今天）" @click="onBatchClose">
        批量销号{{ selectedVisible.length ? `（${selectedVisible.length}）` : "" }}
      </button>
      <button class="btn btn-ghost" title="导入问题整改（重复覆盖、新行追加）" @click="pickImportExcel('issues')">
        导入 Excel
      </button>
      <button class="btn btn-ghost" title="导出当前问题整改（按问题分类分工作表）" @click="exportExcel('issues')">
        导出 Excel
      </button>
      <button class="btn btn-primary" @click="openAdd">
        <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
          <path d="M12 5v14M5 12h14" stroke="currentColor" stroke-linecap="round" stroke-width="2" />
        </svg>
        新增问题
      </button>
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
      数据保存在本机 SQLite 数据库，不上传云端；启动时自动备份
    </div>

    <div class="rec-list">
      <div v-if="rows.length === 0" class="empty" style="grid-column: 1 / -1">
        <div class="empty-title">暂无问题</div>
        <div class="empty-hint">点击右上角「新增问题」录入审计发现</div>
      </div>
      <div v-for="r in rows" :key="r.id" class="rec-card" :class="{ checked: selected.includes(r.id) }">
        <div class="rec-head">
          <label class="rec-check-wrap">
            <input
              :checked="selected.includes(r.id)"
              class="rec-check"
              type="checkbox"
              @change="onToggleSelect(r.id, $event)"
            />
            <span class="rec-title">{{ r.description }}</span>
          </label>
          <span class="pill" :class="statusClass(r.status)">{{ r.status }}</span>
        </div>
        <div class="rec-meta">
          <span><span class="k">分类</span> {{ r.category || "-" }}</span>
          <span><span class="k">责任单位</span> {{ r.unit || "-" }}</span>
        </div>
        <div class="rec-meta">
          <span><span class="k">发现</span> {{ fmtDate(r.foundDate) || "-" }}</span>
          <span :class="isOverdue(r) ? 'text-red' : ''">
            <span class="k">整改期限</span> {{ fmtDate(r.dueDate) || "-"
            }}{{ isOverdue(r) ? "（逾期）" : "" }}
          </span>
          <span v-if="r.status === '已销号'" class="text-green">
            <span class="k">销号</span> {{ fmtDate(r.closeDate) }}
          </span>
        </div>
        <div v-if="r.remark" class="rec-note">{{ r.remark }}</div>
        <div class="rec-actions">
          <button class="btn btn-ghost btn-sm" @click="openEdit(r)">编辑</button>
          <button class="btn btn-danger-ghost btn-sm" @click="onDelete(r)">删除</button>
        </div>
      </div>
    </div>
  </div>
</template>
