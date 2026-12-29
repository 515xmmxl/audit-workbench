<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { ISSUE_STATUS } from "../options";
import { issueStats, matchYear, optionValues, reload, store, ui } from "../store";
import type { Issue, TableColumn } from "../types";
import { daysDiff, errText, fmtDate, statusClass } from "../utils";
import RecordTable from "./RecordTable.vue";

const q = ref("");
const filter = ref("");
const tableRef = ref<InstanceType<typeof RecordTable> | null>(null);

const columns: TableColumn[] = [
  { key: "seq", label: "序号", width: "64px", locked: true, align: "center" },
  { key: "description", label: "问题描述", locked: true },
  { key: "category", label: "问题分类", width: "110px" },
  { key: "unit", label: "责任单位", width: "140px" },
  { key: "status", label: "销号状态", width: "100px", align: "center" },
  { key: "foundDate", label: "发现日期", width: "110px", align: "center" },
  { key: "dueDate", label: "整改期限", width: "150px", align: "center" },
  { key: "closeDate", label: "销号日期", width: "110px", align: "center", defaultHidden: true },
  { key: "actions", label: "操作", width: "100px", locked: true, align: "center" },
];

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
    .sort((a, b) => b.seqNo - a.seqNo || b.id - a.id);
});

function isOverdue(r: Issue): boolean {
  if (r.status === "已销号") return false;
  const diff = r.dueDate ? daysDiff(fmtDate(r.dueDate)) : null;
  return diff !== null && diff < 0;
}

/** 批量销号：所选问题一次性置为已销号，销号日期记为当天 */
async function onBatchClose(ids: number[]) {
  if (!ids.length) return;
  try {
    await api.closeIssues(ids);
    tableRef.value?.clearSelection();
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
      <div class="filter-group">
        <input v-model="q" class="search" placeholder="搜索问题描述 / 责任单位" type="search" />
        <select v-model="filter">
          <option value="">全部销号状态</option>
          <option v-for="s in optionValues('issueStatus', ISSUE_STATUS)" :key="s" :value="s">{{ s }}</option>
        </select>
      </div>
      <div class="toolbar-actions">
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
      数据保存在本机 SQLite 数据库，不上传云端；关闭软件时自动备份
    </div>

    <RecordTable
      ref="tableRef"
      :columns="columns"
      :rows="rows"
      empty-hint="点击右上角「新增问题」录入审计发现"
      empty-title="暂无问题"
      entity-label="问题"
      kind="issues"
      storage-key="issues"
    >
      <template #cell-seq="{ row }"><span class="seq-cell">{{ row.seqNo }}</span></template>
      <template #cell-description="{ row }"><span :title="row.description">{{ row.description }}</span></template>
      <template #cell-category="{ row }">{{ row.category || "-" }}</template>
      <template #cell-unit="{ row }">{{ row.unit || "-" }}</template>
      <template #cell-status="{ row }">
        <span class="pill" :class="statusClass(row.status)">{{ row.status }}</span>
      </template>
      <template #cell-foundDate="{ row }">{{ fmtDate(row.foundDate) || "-" }}</template>
      <template #cell-dueDate="{ row }">
        <span :class="isOverdue(row) ? 'text-red' : ''">
          {{ fmtDate(row.dueDate) || "-" }}{{ isOverdue(row) ? "（逾期）" : "" }}
        </span>
      </template>
      <template #cell-closeDate="{ row }">
        <span v-if="row.status === '已销号'" class="text-green">{{ fmtDate(row.closeDate) || "-" }}</span>
        <span v-else>-</span>
      </template>
      <template #cell-actions="{ row }">
        <div class="row-actions">
          <button class="link-btn" type="button" @click="openEdit(row)">编辑</button>
          <button class="link-btn danger" type="button" @click="onDelete(row)">删除</button>
        </div>
      </template>
      <template #batch-actions="{ ids }">
        <button class="btn btn-ghost btn-sm" type="button" @click="onBatchClose(ids)">批量销号</button>
      </template>
      <template #expand="{ row }">
        <section>
          <div class="detail-sec-title">问题与整改详情</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">年度</span><span class="detail-value">{{ row.year || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">问题分类</span><span class="detail-value">{{ row.category || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">责任单位</span><span class="detail-value">{{ row.unit || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">发现日期</span><span class="detail-value">{{ fmtDate(row.foundDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">整改期限</span><span class="detail-value">{{ fmtDate(row.dueDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">销号日期</span><span class="detail-value">{{ fmtDate(row.closeDate) || "-" }}</span></div>
          </div>
        </section>
        <div class="detail-note"><b>备注</b>{{ row.remark || "暂无备注" }}</div>
      </template>
    </RecordTable>
  </div>
</template>
