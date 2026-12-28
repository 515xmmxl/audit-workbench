<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { REG_CATEGORIES } from "../options";
import { matchYear, optionValues, reload, store, ui } from "../store";
import type { Regulation } from "../types";
import { errText, fmtDate } from "../utils";

const q = ref("");
const filter = ref("");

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
    .sort((a, b) => {
      const x = fmtDate(a.updatedDate);
      const y = fmtDate(b.updatedDate);
      if (!x) return 1;
      if (!y) return -1;
      return x < y ? 1 : x > y ? -1 : 0;
    });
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
      <input v-model="q" class="search" placeholder="搜索标题 / 文号 / 要点" type="search" />
      <select v-model="filter">
        <option value="">全部</option>
        <option v-for="s in optionValues('regCategory', REG_CATEGORIES)" :key="s" :value="s">{{ s }}</option>
      </select>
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

    <div class="rec-list">
      <div v-if="rows.length === 0" class="empty" style="grid-column: 1 / -1">
        <div class="empty-title">暂无法规</div>
        <div class="empty-hint">点击右上角「新增法规」归档常用制度条文</div>
      </div>
      <div v-for="r in rows" :key="r.id" class="rec-card">
        <div class="rec-head">
          <span class="rec-title">{{ r.title }}</span>
          <span class="pill pill-blue">{{ r.category || "其他" }}</span>
        </div>
        <div class="rec-meta">
          <span><span class="k">文号</span> {{ r.docNo || "-" }}</span>
          <span><span class="k">更新</span> {{ fmtDate(r.updatedDate) || "-" }}</span>
        </div>
        <div v-if="r.summary" class="rec-note">{{ r.summary }}</div>
        <div class="rec-actions">
          <button v-if="r.url" class="btn btn-ghost btn-sm" @click="openLink(r.url)">
            查看原文
          </button>
          <button class="btn btn-ghost btn-sm" @click="openEdit(r)">编辑</button>
          <button class="btn btn-danger-ghost btn-sm" @click="onDelete(r)">删除</button>
        </div>
      </div>
    </div>
  </div>
</template>
