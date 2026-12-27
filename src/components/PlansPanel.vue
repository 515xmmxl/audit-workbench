<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { PLAN_STATUS } from "../options";
import { optionValues, planStats, reload, store, ui } from "../store";
import type { Plan } from "../types";
import { errText, fmtDate, statusClass } from "../utils";

const level = ref<"集团级" | "公司级">("集团级");
const q = ref("");
const filter = ref("");

const rows = computed<Plan[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.plans
    .filter((r) => {
      if ((r.level || "集团级") !== level.value) return false;
      if (f && (r.status || "") !== f) return false;
      if (kw) {
        const hay = `${r.name || ""} ${r.auditedUnit || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => {
      const da = a.status === "已完成" ? 1 : 0;
      const db = b.status === "已完成" ? 1 : 0;
      if (da !== db) return da - db;
      const x = fmtDate(a.endDate);
      const y = fmtDate(b.endDate);
      if (!x) return 1;
      if (!y) return -1;
      return x < y ? -1 : x > y ? 1 : 0;
    });
});

function openAdd() {
  ui.modal = { kind: "plans", record: null };
}
function openEdit(r: Plan) {
  ui.modal = { kind: "plans", record: { ...r } };
}

async function onDelete(r: Plan) {
  const ok = await confirm(`确定删除计划「${r.name}」吗？删除后不可恢复。`, {
    title: "删除计划",
    kind: "warning",
    okLabel: "删除",
    cancelLabel: "取消",
  });
  if (!ok) return;
  try {
    await api.deleteRecord("plans", r.id);
    await reload();
  } catch (e) {
    await message(`删除失败：${errText(e)}`, { title: "删除计划", kind: "error" });
  }
}
</script>

<template>
  <div>
    <div class="stat-strip">
      <div class="stat-box">
        <div class="num blue">{{ planStats.total }}</div>
        <div class="lbl">计划总数</div>
      </div>
      <div class="stat-box">
        <div class="num">{{ planStats.group }}</div>
        <div class="lbl">集团级计划</div>
      </div>
      <div class="stat-box">
        <div class="num amber">{{ planStats.company }}</div>
        <div class="lbl">公司级计划</div>
      </div>
    </div>

    <div class="plan-tabs">
      <button class="plan-tab" :class="{ active: level === '集团级' }" @click="level = '集团级'">
        集团级计划
      </button>
      <button class="plan-tab" :class="{ active: level === '公司级' }" @click="level = '公司级'">
        公司级计划
      </button>
    </div>

    <div class="toolbar">
      <input v-model="q" class="search" placeholder="搜索计划名称 / 被审计单位" type="search" />
      <select v-model="filter">
        <option value="">全部</option>
        <option v-for="s in optionValues('planStatus', PLAN_STATUS)" :key="s" :value="s">{{ s }}</option>
      </select>
      <button class="btn btn-ghost" title="导入审计计划（重复覆盖、新行追加）" @click="pickImportExcel('plans')">
        导入 Excel
      </button>
      <button class="btn btn-ghost" title="导出当前审计计划（按审计类型分工作表）" @click="exportExcel('plans')">
        导出 Excel
      </button>
      <button class="btn btn-primary" @click="openAdd">
        <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
          <path d="M12 5v14M5 12h14" stroke="currentColor" stroke-linecap="round" stroke-width="2" />
        </svg>
        新增计划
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
        <div class="empty-title">{{ level }}暂无计划</div>
        <div class="empty-hint">点击右上角「新增计划」登记</div>
      </div>
      <div v-for="r in rows" :key="r.id" class="rec-card">
        <div class="rec-head">
          <span class="rec-title">{{ r.name }}</span>
          <span class="pill" :class="statusClass(r.status)">{{ r.status }}</span>
        </div>
        <div class="rec-meta">
          <span><span class="k">类型</span> {{ r.auditType || "-" }}</span>
          <span><span class="k">被审计单位</span> {{ r.auditedUnit || "-" }}</span>
          <span><span class="k">计划开始</span> {{ fmtDate(r.startDate) || "-" }}</span>
          <span><span class="k">计划结束</span> {{ fmtDate(r.endDate) || "-" }}</span>
          <span><span class="k">责任人</span> {{ r.owner || "-" }}</span>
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
