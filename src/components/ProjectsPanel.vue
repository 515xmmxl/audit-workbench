<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { AUDIT_TYPES, PROJECT_STATUS } from "../options";
import { matchYear, optionValues, planNameOf, projectStats, reload, store, ui } from "../store";
import type { Project } from "../types";
import { daysDiff, errText, fmtDate, fmtMoney, statusClass } from "../utils";

const q = ref("");
const typeFilter = ref("");
const filter = ref("");

const rows = computed<Project[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  const list = store.projects.filter((r) => {
    if (!matchYear(r)) return false;
    if (f && (r.status || "") !== f) return false;
    if (typeFilter.value && (r.auditType || "") !== typeFilter.value) return false;
    if (kw) {
      const hay = `${r.name || ""} ${r.reportNo || ""}`.toLowerCase();
      if (!hay.includes(kw)) return false;
    }
    return true;
  });
  return list.sort((a, b) => {
    const da = a.status === "已完成" ? 1 : 0;
    const db = b.status === "已完成" ? 1 : 0;
    if (da !== db) return da - db;
    const x = fmtDate(a.submitDate);
    const y = fmtDate(b.submitDate);
    if (!x) return 1;
    if (!y) return -1;
    return x < y ? -1 : x > y ? 1 : 0;
  });
});

function isOverdue(r: Project): boolean {
  if (r.status === "已完成") return false;
  const diff = r.submitDate ? daysDiff(fmtDate(r.submitDate)) : null;
  return diff !== null && diff < 0;
}

function openAdd() {
  ui.modal = { kind: "projects", record: null };
}

function openEdit(r: Project) {
  ui.modal = { kind: "projects", record: { ...r } };
}

async function onDelete(r: Project) {
  const ok = await confirm(`确定删除项目「${r.name}」吗？删除后不可恢复。`, {
    title: "删除项目",
    kind: "warning",
    okLabel: "删除",
    cancelLabel: "取消",
  });
  if (!ok) return;
  try {
    await api.deleteRecord("projects", r.id);
    await reload();
  } catch (e) {
    await message(`删除失败：${errText(e)}`, { title: "删除项目", kind: "error" });
  }
}
</script>

<template>
  <div>
    <div class="stat-strip">
      <div class="stat-box">
        <div class="num blue">{{ projectStats.total }}</div>
        <div class="lbl">项目总数</div>
      </div>
      <div class="stat-box">
        <div class="num amber">{{ projectStats.sc["进行中"] || 0 }}</div>
        <div class="lbl">进行中</div>
      </div>
      <div class="stat-box">
        <div class="num green">{{ projectStats.sc["已完成"] || 0 }}</div>
        <div class="lbl">已完成</div>
      </div>
    </div>

    <div class="toolbar">
      <input v-model="q" class="search" placeholder="搜索项目名称 / 报告号" type="search" />
      <select v-model="typeFilter">
        <option value="">全部类型</option>
        <option v-for="t in optionValues('auditType', AUDIT_TYPES)" :key="t" :value="t">{{ t }}</option>
      </select>
      <select v-model="filter">
        <option value="">全部</option>
        <option v-for="s in optionValues('projectStatus', PROJECT_STATUS)" :key="s" :value="s">{{ s }}</option>
      </select>
      <button class="btn btn-ghost" title="导入审计项目（重复覆盖、新行追加）" @click="pickImportExcel('projects')">
        导入 Excel
      </button>
      <button class="btn btn-ghost" title="导出当前审计项目（按审计类型分工作表）" @click="exportExcel('projects')">
        导出 Excel
      </button>
      <button class="btn btn-primary" @click="openAdd">
        <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
          <path d="M12 5v14M5 12h14" stroke="currentColor" stroke-linecap="round" stroke-width="2" />
        </svg>
        新增项目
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
        <div class="empty-title">暂无项目</div>
        <div class="empty-hint">点击右上角「新增项目」开始登记</div>
      </div>
      <div v-for="r in rows" :key="r.id" class="rec-card">
        <div class="rec-head">
          <span class="rec-title">{{ (r.seq ? r.seq + " · " : "") + r.name }}</span>
          <span class="pill" :class="statusClass(r.status)">{{ r.status }}</span>
        </div>
        <div v-if="r.auditType || r.reportNo || r.manager || r.chief || planNameOf(r.planId)" class="rec-meta">
          <span v-if="r.auditType"><span class="k">类型</span> {{ r.auditType }}</span>
          <span v-if="r.reportNo"><span class="k">报告号</span> {{ r.reportNo }}</span>
          <span v-if="r.manager"><span class="k">项目经理</span> {{ r.manager }}</span>
          <span v-if="r.chief"><span class="k">主审</span> {{ r.chief }}</span>
          <span v-if="planNameOf(r.planId)"><span class="k">所属计划</span> {{ planNameOf(r.planId) }}</span>
        </div>
        <div v-if="r.businessMode || r.audited" class="rec-meta">
          <span v-if="r.businessMode"><span class="k">经营方式</span> {{ r.businessMode }}</span>
          <span v-if="r.audited"><span class="k">审计</span> {{ r.audited }}</span>
        </div>
        <div
          v-if="
            r.contractAmount !== null ||
            r.settlementAmount !== null ||
            r.bookProfit !== null ||
            r.profitLoss !== null
          "
          class="rec-meta"
        >
          <span v-if="r.contractAmount !== null">
            <span class="k">合同</span> {{ fmtMoney(r.contractAmount) }}
          </span>
          <span v-if="r.settlementAmount !== null">
            <span class="k">含税结算</span> {{ fmtMoney(r.settlementAmount) }}
          </span>
          <span v-if="r.bookProfit !== null">
            <span class="k">账面利润</span> {{ fmtMoney(r.bookProfit) }}
          </span>
          <span v-if="r.profitLoss !== null">
            <span class="k">盈亏</span> {{ fmtMoney(r.profitLoss) }}
          </span>
        </div>
        <div class="rec-meta">
          <span :class="isOverdue(r) ? 'text-red' : ''">
            <span class="k">上报</span>
            {{ fmtDate(r.submitDate) || "-" }}{{ isOverdue(r) ? "（逾期）" : "" }}
          </span>
          <span v-if="r.decisionDate">
            <span class="k">审计决定</span> {{ fmtDate(r.decisionDate) }}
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
