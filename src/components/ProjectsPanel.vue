<script setup lang="ts">
import { computed, ref } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { exportExcel, pickImportExcel } from "../excelActions";
import { AUDIT_TYPES, PROJECT_STATUS } from "../options";
import { matchYear, optionValues, planNameOf, projectStats, reload, store, ui } from "../store";
import type { Project, TableColumn } from "../types";
import { daysDiff, errText, fmtDate, fmtMoney, statusClass } from "../utils";
import RecordTable from "./RecordTable.vue";

const q = ref("");
const typeFilter = ref("");
const filter = ref("");

const columns: TableColumn[] = [
  { key: "seq", label: "序号", width: "64px", locked: true, align: "center" },
  { key: "name", label: "项目名称", locked: true },
  { key: "auditType", label: "审计类型", width: "110px" },
  { key: "status", label: "进度状态", width: "100px", align: "center" },
  { key: "manager", label: "项目经理", width: "90px" },
  { key: "chief", label: "主审", width: "80px" },
  { key: "plan", label: "所属计划", width: "160px" },
  { key: "submitDate", label: "上报日期", width: "160px", align: "center" },
  { key: "year", label: "年度", width: "90px", align: "center", defaultHidden: true },
  { key: "reportNo", label: "报告号", width: "180px", defaultHidden: true },
  { key: "businessMode", label: "经营方式", width: "120px", defaultHidden: true },
  { key: "audited", label: "是否经过审计", width: "120px", align: "center", defaultHidden: true },
  { key: "accountant", label: "主管会计", width: "110px", defaultHidden: true },
  { key: "contractAmount", label: "合同金额", width: "130px", align: "right", defaultHidden: true },
  { key: "settlementAmount", label: "含税结算金额", width: "140px", align: "right", defaultHidden: true },
  { key: "mgmtFeeRate", label: "管理费上缴比例", width: "140px", align: "right", defaultHidden: true },
  { key: "mgmtFeePayable", label: "应上缴管理费", width: "130px", align: "right", defaultHidden: true },
  { key: "salaryPayable", label: "应上缴人员工资", width: "140px", align: "right", defaultHidden: true },
  { key: "paidTotal", label: "实际上缴合计", width: "140px", align: "right", defaultHidden: true },
  { key: "bookProfit", label: "账面利润", width: "130px", align: "right", defaultHidden: true },
  { key: "profitLoss", label: "盈亏", width: "130px", align: "right", defaultHidden: true },
  { key: "riskDepositPayable", label: "应缴风险抵押金", width: "140px", align: "right", defaultHidden: true },
  { key: "riskDepositPaid", label: "实缴风险抵押金", width: "140px", align: "right", defaultHidden: true },
  { key: "handoverDate", label: "资料交接日期", width: "130px", align: "center", defaultHidden: true },
  { key: "reportDate", label: "报告日期", width: "130px", align: "center", defaultHidden: true },
  { key: "decisionDate", label: "审计决定日期", width: "130px", align: "center", defaultHidden: true },
  { key: "actions", label: "操作", width: "100px", locked: true, align: "center" },
];

/** 项目序号是文本，按数值排序；非数字序号排在最后 */
function seqValue(seq: string): number {
  const n = Number.parseInt(seq || "", 10);
  return Number.isFinite(n) ? n : 0;
}

const rows = computed<Project[]>(() => {
  const kw = q.value.trim().toLowerCase();
  const f = filter.value;
  return store.projects
    .filter((r) => {
      if (!matchYear(r)) return false;
      if (f && (r.status || "") !== f) return false;
      if (typeFilter.value && (r.auditType || "") !== typeFilter.value) return false;
      if (kw) {
        const hay = `${r.name || ""} ${r.reportNo || ""}`.toLowerCase();
        if (!hay.includes(kw)) return false;
      }
      return true;
    })
    .sort((a, b) => seqValue(b.seq) - seqValue(a.seq) || b.id - a.id);
});

/** 合同金额汇总：按当前年度全部审计项目统计，不随搜索词与分页变化 */
const contractSummary = computed(() => {
  const list = store.projects.filter((r) => matchYear(r));
  return {
    contract: list.reduce((sum, r) => sum + (r.contractAmount || 0), 0),
    settlement: list.reduce((sum, r) => sum + (r.settlementAmount || 0), 0),
    paid: list.reduce((sum, r) => sum + (r.paidTotal || 0), 0),
  };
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
      <div class="filter-group">
        <input v-model="q" class="search" placeholder="搜索项目名称 / 报告号" type="search" />
        <select v-model="typeFilter">
          <option value="">全部类型</option>
          <option v-for="t in optionValues('auditType', AUDIT_TYPES)" :key="t" :value="t">{{ t }}</option>
        </select>
        <select v-model="filter">
          <option value="">全部状态</option>
          <option v-for="s in optionValues('projectStatus', PROJECT_STATUS)" :key="s" :value="s">{{ s }}</option>
        </select>
      </div>
      <div class="toolbar-actions">
        <div
          class="money-summary"
          :title="`当前年度全部审计项目汇总（不受搜索与分页影响）\n实际上缴合计：${fmtMoney(contractSummary.paid)}`"
        >
          <span class="ms-item">总合同金额 <strong class="ms-red">{{ fmtMoney(contractSummary.contract) }}</strong></span>
          <span class="ms-divider"></span>
          <span class="ms-item">总结算金额 <strong class="ms-blue">{{ fmtMoney(contractSummary.settlement) }}</strong></span>
        </div>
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
      empty-hint="点击右上角「新增项目」开始登记"
      empty-title="暂无项目"
      entity-label="项目"
      kind="projects"
      storage-key="projects"
    >
      <template #cell-seq="{ row }"><span class="seq-cell">{{ row.seq || "-" }}</span></template>
      <template #cell-name="{ row }"><span :title="row.name">{{ row.name }}</span></template>
      <template #cell-auditType="{ row }">{{ row.auditType || "-" }}</template>
      <template #cell-status="{ row }">
        <span class="pill" :class="statusClass(row.status)">{{ row.status }}</span>
      </template>
      <template #cell-manager="{ row }">{{ row.manager || "-" }}</template>
      <template #cell-chief="{ row }">{{ row.chief || "-" }}</template>
      <template #cell-plan="{ row }">{{ planNameOf(row.planId) || "-" }}</template>
      <template #cell-submitDate="{ row }">
        <span :class="isOverdue(row) ? 'text-red' : ''">
          {{ fmtDate(row.submitDate) || "-" }}{{ isOverdue(row) ? "（逾期）" : "" }}
        </span>
      </template>
      <template #cell-year="{ row }">{{ row.year || "-" }}</template>
      <template #cell-reportNo="{ row }">{{ row.reportNo || "-" }}</template>
      <template #cell-businessMode="{ row }">{{ row.businessMode || "-" }}</template>
      <template #cell-audited="{ row }">{{ row.audited || "-" }}</template>
      <template #cell-accountant="{ row }">{{ row.accountant || "-" }}</template>
      <template #cell-contractAmount="{ row }">{{ fmtMoney(row.contractAmount) || "-" }}</template>
      <template #cell-settlementAmount="{ row }">{{ fmtMoney(row.settlementAmount) || "-" }}</template>
      <template #cell-mgmtFeeRate="{ row }">{{ row.mgmtFeeRate || "-" }}</template>
      <template #cell-mgmtFeePayable="{ row }">{{ fmtMoney(row.mgmtFeePayable) || "-" }}</template>
      <template #cell-salaryPayable="{ row }">{{ fmtMoney(row.salaryPayable) || "-" }}</template>
      <template #cell-paidTotal="{ row }">{{ fmtMoney(row.paidTotal) || "-" }}</template>
      <template #cell-bookProfit="{ row }">{{ fmtMoney(row.bookProfit) || "-" }}</template>
      <template #cell-profitLoss="{ row }">{{ fmtMoney(row.profitLoss) || "-" }}</template>
      <template #cell-riskDepositPayable="{ row }">{{ fmtMoney(row.riskDepositPayable) || "-" }}</template>
      <template #cell-riskDepositPaid="{ row }">{{ fmtMoney(row.riskDepositPaid) || "-" }}</template>
      <template #cell-handoverDate="{ row }">{{ fmtDate(row.handoverDate) || "-" }}</template>
      <template #cell-reportDate="{ row }">{{ fmtDate(row.reportDate) || "-" }}</template>
      <template #cell-decisionDate="{ row }">{{ fmtDate(row.decisionDate) || "-" }}</template>
      <template #cell-actions="{ row }">
        <div class="row-actions">
          <button class="link-btn" type="button" @click="openEdit(row)">编辑</button>
          <button class="link-btn danger" type="button" @click="onDelete(row)">删除</button>
        </div>
      </template>
      <template #expand="{ row }">
        <section>
          <div class="detail-sec-title">基本与关联</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">年度</span><span class="detail-value">{{ row.year || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">报告号</span><span class="detail-value">{{ row.reportNo || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">经营方式</span><span class="detail-value">{{ row.businessMode || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">是否经过审计</span><span class="detail-value">{{ row.audited || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">主管会计</span><span class="detail-value">{{ row.accountant || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">所属计划</span><span class="detail-value">{{ planNameOf(row.planId) || "-" }}</span></div>
          </div>
        </section>
        <section>
          <div class="detail-sec-title">金额与费用</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">合同金额</span><span class="detail-value">{{ fmtMoney(row.contractAmount) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">含税结算金额</span><span class="detail-value">{{ fmtMoney(row.settlementAmount) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">管理费上缴比例</span><span class="detail-value">{{ row.mgmtFeeRate || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">应上缴管理费</span><span class="detail-value">{{ fmtMoney(row.mgmtFeePayable) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">应上缴人员工资</span><span class="detail-value">{{ fmtMoney(row.salaryPayable) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">实际上缴合计</span><span class="detail-value">{{ fmtMoney(row.paidTotal) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">账面利润</span><span class="detail-value">{{ fmtMoney(row.bookProfit) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">盈亏</span><span class="detail-value">{{ fmtMoney(row.profitLoss) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">应缴风险抵押金</span><span class="detail-value">{{ fmtMoney(row.riskDepositPayable) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">实缴风险抵押金</span><span class="detail-value">{{ fmtMoney(row.riskDepositPaid) || "-" }}</span></div>
          </div>
        </section>
        <section>
          <div class="detail-sec-title">关键日期</div>
          <div class="detail-grid">
            <div class="detail-item"><span class="detail-label">资料交接日期</span><span class="detail-value">{{ fmtDate(row.handoverDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">报告日期</span><span class="detail-value">{{ fmtDate(row.reportDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">上报日期</span><span class="detail-value">{{ fmtDate(row.submitDate) || "-" }}</span></div>
            <div class="detail-item"><span class="detail-label">审计决定日期</span><span class="detail-value">{{ fmtDate(row.decisionDate) || "-" }}</span></div>
          </div>
        </section>
        <div class="detail-note"><b>备注</b>{{ row.remark || "暂无备注" }}</div>
      </template>
    </RecordTable>
  </div>
</template>
