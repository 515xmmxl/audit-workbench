<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { AUDIT_TYPES, PLAN_STATUS } from "../options";
import { matchYear, optionValues, planNameOf, planStats, reload, store, ui } from "../store";
import type { Plan, TableColumn } from "../types";
import { errText, fmtDate, statusClass } from "../utils";
import RecordTable from "./RecordTable.vue";

const level = ref<"集团级" | "公司级">("集团级");
const syncing = ref<number | null>(null);
const q = ref("");
const typeFilter = ref("");
const filter = ref("");

const columns: TableColumn[] = [
  { key: "seq", label: "序号", width: "64px", locked: true, align: "center" },
  { key: "name", label: "计划名称", locked: true },
  { key: "auditType", label: "审计类型", width: "110px" },
  { key: "auditedUnit", label: "被审计单位", width: "130px" },
  { key: "owner", label: "责任人", width: "80px" },
  { key: "startDate", label: "计划开始", width: "110px", align: "center" },
  { key: "endDate", label: "计划完成", width: "110px", align: "center" },
  { key: "status", label: "状态", width: "90px", align: "center" },
  { key: "actions", label: "操作", width: "100px", locked: true, align: "center" },
];

const rows = computed<Plan[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.plans
    .filter((r) => {
      if (!matchYear(r)) return false;
      if ((r.level || "集团级") !== level.value) return false;
      if (f && (r.status || "") !== f) return false;
      if (typeFilter.value && (r.auditType || "") !== typeFilter.value) return false;
      if (kw) {
        const hay = `${r.name || ""} ${r.auditedUnit || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => b.seqNo - a.seqNo || b.id - a.id);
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

/** 去掉计划名称末尾已有的「（集团级）/（公司级）」后缀，避免反复同步时名称不断叠加 */
function basePlanName(name: string): string {
  const base = name.replace(/(?:（(?:集团级|公司级)）)+$/, "").trim();
  return base || name.trim();
}

/** 同步为另一级别计划：集团级→公司级（不关联），公司级→集团级并关联原公司级计划；已存在同名目标计划时不重复创建 */
async function syncPlan(r: Plan) {
  if (syncing.value !== null) return;
  const toCompany = (r.level || "集团级") === "集团级";
  const targetLevel = toCompany ? "公司级" : "集团级";
  const baseName = basePlanName(r.name);
  const targetName = `${baseName}（${targetLevel}）`;
  const exists = store.plans.some(
    (p) =>
      p.id !== r.id &&
      (p.level || "") === targetLevel &&
      (p.year || "") === (r.year || "") &&
      basePlanName(p.name) === baseName,
  );
  if (exists) {
    await message(`已存在同名${targetLevel}计划「${targetName}」，无需重复同步。`, {
      title: "同步计划",
      kind: "info",
    });
    return;
  }
  syncing.value = r.id;
  const next: Plan = {
    id: 0,
    year: r.year,
    seqNo: 0,
    name: targetName,
    level: targetLevel,
    parentId: toCompany ? null : r.id,
    auditType: r.auditType,
    auditedUnit: r.auditedUnit,
    owner: r.owner,
    startDate: r.startDate,
    endDate: r.endDate,
    status: "计划中",
    remark: r.remark,
  };
  try {
    await api.savePlan(next);
    await reload();
    await message(`已同步为${targetLevel}计划：${next.name}`, {
      title: "同步计划",
      kind: "success",
    });
  } catch (e) {
    await message(`同步失败：${errText(e)}`, { title: "同步计划", kind: "error" });
  } finally {
    syncing.value = null;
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
      <div class="filter-group">
        <input v-model="q" class="search" placeholder="搜索计划名称 / 被审计单位" type="search" />
        <select v-model="typeFilter">
          <option value="">全部类型</option>
          <option v-for="t in optionValues('auditType', AUDIT_TYPES)" :key="t" :value="t">{{ t }}</option>
        </select>
        <select v-model="filter">
          <option value="">全部状态</option>
          <option v-for="s in optionValues('planStatus', PLAN_STATUS)" :key="s" :value="s">{{ s }}</option>
        </select>
      </div>
      <div class="toolbar-actions">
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
      :columns="columns"
      :rows="rows"
      empty-hint="点击右上角「新增计划」登记"
      empty-title="暂无计划"
      entity-label="计划"
      kind="plans"
      storage-key="plans"
    >
      <template #cell-seq="{ row }"><span class="seq-cell">{{ row.seqNo }}</span></template>
      <template #cell-name="{ row }"><span :title="row.name">{{ row.name }}</span></template>
      <template #cell-auditType="{ row }">{{ row.auditType || "-" }}</template>
      <template #cell-auditedUnit="{ row }">{{ row.auditedUnit || "-" }}</template>
      <template #cell-owner="{ row }">{{ row.owner || "-" }}</template>
      <template #cell-startDate="{ row }">{{ fmtDate(row.startDate) || "-" }}</template>
      <template #cell-endDate="{ row }">{{ fmtDate(row.endDate) || "-" }}</template>
      <template #cell-status="{ row }">
        <span class="pill" :class="statusClass(row.status)">{{ row.status }}</span>
      </template>
      <template #cell-actions="{ row }">
        <div class="row-actions">
          <button class="link-btn" type="button" @click="openEdit(row)">编辑</button>
          <button class="link-btn danger" type="button" @click="onDelete(row)">删除</button>
        </div>
      </template>
      <template #expand="{ row }">
        <section>
          <div class="detail-sec-title">计划详情</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">年度</span><span class="detail-value">{{ row.year || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">计划级别</span><span class="detail-value">{{ row.level || "集团级" }}</span></div>
            <div class="detail-item"><span class="detail-label">所属公司级计划</span><span class="detail-value">{{ planNameOf(row.parentId) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">被审计单位</span><span class="detail-value">{{ row.auditedUnit || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">责任人</span><span class="detail-value">{{ row.owner || "-" }}</span></div>
            <div class="detail-item">
              <span class="detail-label">级别同步</span>
              <span class="detail-value">
                <button class="link-btn" :disabled="syncing === row.id" type="button" @click="syncPlan(row)">
                  {{ (row.level || "集团级") === "集团级" ? "同步为公司级计划" : "同步为集团级计划" }}
                </button>
              </span>
            </div>
          </div>
        </section>
        <div class="detail-note"><b>备注</b>{{ row.remark || "暂无备注" }}</div>
      </template>
    </RecordTable>
  </div>
</template>
