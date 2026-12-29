<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { REG_CATEGORIES } from "../options";
import { matchYear, optionValues, reload, store, ui } from "../store";
import type { Regulation, TableColumn } from "../types";
import { errText, fmtDate } from "../utils";
import RecordTable from "./RecordTable.vue";

const q = ref("");
const filter = ref("");

const columns: TableColumn[] = [
  { key: "seq", label: "序号", width: "64px", locked: true, align: "center" },
  { key: "title", label: "标题", locked: true },
  { key: "category", label: "分类", width: "110px", align: "center" },
  { key: "docNo", label: "文号", width: "180px" },
  { key: "updatedDate", label: "更新时间", width: "120px", align: "center" },
  { key: "actions", label: "操作", width: "100px", locked: true, align: "center" },
];

const rows = computed<Regulation[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.regulations
    .filter((r) => {
      if (!matchYear(r)) return false;
      if (f && (r.category || "") !== f) return false;
      if (kw) {
        const hay = `${r.title || ""} ${r.docNo || ""} ${r.summary || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => b.seqNo - a.seqNo || b.id - a.id);
});

function openAdd() {
  ui.modal = { kind: "regulations", record: null };
}
function openEdit(r: Regulation) {
  ui.modal = { kind: "regulations", record: { ...r } };
}

async function openLink(url: string) {
  try {
    await api.openUrl(url);
  } catch (e) {
    await message(`无法打开链接：${errText(e)}`, { title: "查看原文", kind: "warning" });
  }
}

async function onDelete(r: Regulation) {
  const ok = await confirm(`确定删除法规「${r.title}」吗？删除后不可恢复。`, {
    title: "删除法规",
    kind: "warning",
    okLabel: "删除",
    cancelLabel: "取消",
  });
  if (!ok) return;
  try {
    await api.deleteRecord("regulations", r.id);
    await reload();
  } catch (e) {
    await message(`删除失败：${errText(e)}`, { title: "删除法规", kind: "error" });
  }
}
</script>

<template>
  <div>
    <div class="toolbar">
      <div class="filter-group">
        <input v-model="q" class="search" placeholder="搜索标题 / 文号 / 要点" type="search" />
        <select v-model="filter">
          <option value="">全部分类</option>
          <option v-for="s in optionValues('regCategory', REG_CATEGORIES)" :key="s" :value="s">{{ s }}</option>
        </select>
      </div>
      <div class="toolbar-actions">
        <button class="btn btn-ghost" title="导入法规制度（重复覆盖、新行追加）" @click="pickImportExcel('regulations')">
          导入 Excel
        </button>
        <button class="btn btn-ghost" title="导出当前法规制度（按分类分工作表）" @click="exportExcel('regulations')">
          导出 Excel
        </button>
        <button class="btn btn-primary" @click="openAdd">
          <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
            <path d="M12 5v14M5 12h14" stroke="currentColor" stroke-linecap="round" stroke-width="2" />
          </svg>
          新增法规
        </button>
      </div>
    </div>

    <RecordTable
      :columns="columns"
      :rows="rows"
      empty-hint="点击右上角「新增法规」归档常用制度条文"
      empty-title="暂无法规"
      entity-label="法规"
      kind="regulations"
      storage-key="regulations"
    >
      <template #cell-seq="{ row }"><span class="seq-cell">{{ row.seqNo }}</span></template>
      <template #cell-title="{ row }"><span :title="row.title">{{ row.title }}</span></template>
      <template #cell-category="{ row }">
        <span class="pill pill-blue">{{ row.category || "其他" }}</span>
      </template>
      <template #cell-docNo="{ row }">{{ row.docNo || "-" }}</template>
      <template #cell-updatedDate="{ row }">{{ fmtDate(row.updatedDate) || "-" }}</template>
      <template #cell-actions="{ row }">
        <div class="row-actions">
          <button class="link-btn" type="button" @click="openEdit(row)">编辑</button>
          <button class="link-btn danger" type="button" @click="onDelete(row)">删除</button>
        </div>
      </template>
      <template #expand="{ row }">
        <section>
          <div class="detail-sec-title">制度信息</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">年度</span><span class="detail-value">{{ row.year || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">文号</span><span class="detail-value">{{ row.docNo || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">更新时间</span><span class="detail-value">{{ fmtDate(row.updatedDate) || "-" }}</span></div>
            <div class="detail-item">
              <span class="detail-label">原文链接</span>
              <span class="detail-value">
                <button v-if="row.url" class="link-btn" type="button" @click="openLink(row.url)">查看原文</button>
                <template v-else>-</template>
              </span>
            </div>
          </div>
        </section>
        <div class="detail-note"><b>要点摘要</b>{{ row.summary || "暂无摘要" }}</div>
      </template>
    </RecordTable>
  </div>
</template>
