<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { message } from "../appDialog";
import { api } from "../api";
import {
  AUDIT_TYPES,
  ISSUE_CATEGORIES,
  ISSUE_STATUS,
  PLAN_LEVELS,
  PLAN_STATUS,
  PROJECT_STATUS,
  REG_CATEGORIES,
  WORK_PROJECT_STATUS,
  YES_NO,
} from "../options";
import { reload, selectableValues, store, ui } from "../store";
import type { Issue, Plan, Project, Regulation, TableKey, WorkProject } from "../types";
import { centsToYuanInput, errText, normDate, parsePct, parseYuanCents, yuanToCents } from "../utils";
import YearSelect from "./YearSelect.vue";

const kind = ref<TableKey>("projects");
const saving = ref(false);

const kindNames: Record<TableKey, string> = {
  projects: "项目",
  issues: "问题",
  plans: "计划",
  regulations: "法规",
  workProjects: "工作项目",
};
const title = computed(() => {
  if (!ui.modal) return "";
  return `${ui.modal.record ? "编辑" : "新增"}${kindNames[kind.value]}`;
});

/* ---------------- 表单模型 ---------------- */
const pf = reactive({
  id: 0,
  year: "",
  seq: "",
  name: "",
  reportNo: "",
  businessMode: "",
  auditType: AUDIT_TYPES[0],
  status: PROJECT_STATUS[0],
  audited: YES_NO[0],
  manager: "",
  accountant: "",
  chief: "",
  planId: "",
  contractAmount: "",
  settlementAmount: "",
  mgmtFeeRate: "",
  mgmtFeePayable: "",
  salaryPayable: "",
  paidTotal: "",
  bookProfit: "",
  profitLoss: "",
  riskDepositPayable: "",
  riskDepositPaid: "",
  handoverDate: "",
  reportDate: "",
  submitDate: "",
  decisionDate: "",
  remark: "",
});

const ifm = reactive({
  id: 0,
  year: "",
  description: "",
  category: ISSUE_CATEGORIES[0],
  unit: "",
  status: ISSUE_STATUS[0],
  foundDate: "",
  dueDate: "",
  closeDate: "",
  remark: "",
});

const plf = reactive({
  id: 0,
  year: "",
  name: "",
  level: PLAN_LEVELS[0],
  parentId: "",
  auditType: AUDIT_TYPES[0],
  auditedUnit: "",
  owner: "",
  startDate: "",
  endDate: "",
  status: PLAN_STATUS[0],
  remark: "",
});

const rf = reactive({
  id: 0,
  year: "",
  title: "",
  category: REG_CATEGORIES[0],
  docNo: "",
  summary: "",
  url: "",
  updatedDate: "",
});

const wf = reactive({
  id: 0,
  year: "",
  name: "",
  status: WORK_PROJECT_STATUS[0],
  owner: "",
  startDate: "",
  endDate: "",
  folderPath: "",
});

function defaultYear(): string {
  return store.currentYear || String(new Date().getFullYear());
}

/** 通过系统文件夹选择对话框设置工作项目的文件夹路径 */
async function pickFolder() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择项目文件夹",
    });
    if (selected && !Array.isArray(selected)) {
      wf.folderPath = selected;
    }
  } catch (e) {
    await message(`选择文件夹失败：${errText(e)}`, { title: "选择文件夹", kind: "error" });
  }
}

/** 应上缴管理费 = 含税结算金额 × 管理费上缴比例（任一字段变化时自动重算） */
function autoCalcMgmtFee() {
  const cents = parseYuanCents(pf.settlementAmount);
  const pct = parsePct(pf.mgmtFeeRate);
  if (cents === null || pct === null) return;
  pf.mgmtFeePayable = (Math.round(cents * pct) / 100).toFixed(2);
}

const settlementModel = computed({
  get: () => pf.settlementAmount,
  set: (v: string) => {
    pf.settlementAmount = v;
    autoCalcMgmtFee();
  },
});

const mgmtRateModel = computed({
  get: () => pf.mgmtFeeRate,
  set: (v: string) => {
    pf.mgmtFeeRate = v;
    autoCalcMgmtFee();
  },
});

/** 项目「所属计划」下拉：按项目年度过滤，保留当前已关联的计划 */
const projectPlanOptions = computed(() => {
  const list = store.plans.filter((p) => !pf.year || (p.year || "") === pf.year);
  if (pf.planId && !list.some((p) => String(p.id) === pf.planId)) {
    const cur = store.plans.find((p) => String(p.id) === pf.planId);
    if (cur) return [cur, ...list];
  }
  return list;
});

/** 集团级计划「所属公司级计划」下拉：仅列出同年度公司级计划 */
const parentPlanOptions = computed(() => {
  const list = store.plans.filter(
    (p) =>
      (p.level || "") === "公司级" && p.id !== plf.id && (!plf.year || (p.year || "") === plf.year),
  );
  if (plf.parentId && !list.some((p) => String(p.id) === plf.parentId)) {
    const cur = store.plans.find((p) => String(p.id) === plf.parentId);
    if (cur) return [cur, ...list];
  }
  return list;
});

// 计划改为非集团级时清空所属公司级计划
watch(() => plf.level, (lv) => {
  if (lv !== "集团级") plf.parentId = "";
});

watch(
  () => ui.modal,
  (m) => {
    if (!m) return;
    kind.value = m.kind;
    if (m.kind === "projects") {
      const r = m.record as Project | null;
      Object.assign(pf, {
        id: r?.id ?? 0,
        year: r ? r.year ?? "" : defaultYear(),
        seq: r?.seq ?? "",
        name: r?.name ?? "",
        reportNo: r?.reportNo ?? "",
        businessMode: r?.businessMode ?? "",
        auditType: r?.auditType || AUDIT_TYPES[0],
        status: r?.status || PROJECT_STATUS[0],
        audited: r?.audited || YES_NO[0],
        manager: r?.manager ?? "",
        accountant: r?.accountant ?? "",
        chief: r?.chief ?? "",
        planId: r?.planId != null ? String(r.planId) : "",
        contractAmount: centsToYuanInput(r?.contractAmount),
        settlementAmount: centsToYuanInput(r?.settlementAmount),
        mgmtFeeRate: r?.mgmtFeeRate ?? "",
        mgmtFeePayable: centsToYuanInput(r?.mgmtFeePayable),
        salaryPayable: centsToYuanInput(r?.salaryPayable),
        paidTotal: centsToYuanInput(r?.paidTotal),
        bookProfit: centsToYuanInput(r?.bookProfit),
        profitLoss: centsToYuanInput(r?.profitLoss),
        riskDepositPayable: centsToYuanInput(r?.riskDepositPayable),
        riskDepositPaid: centsToYuanInput(r?.riskDepositPaid),
        handoverDate: r?.handoverDate ?? "",
        reportDate: r?.reportDate ?? "",
        submitDate: r?.submitDate ?? "",
        decisionDate: r?.decisionDate ?? "",
        remark: r?.remark ?? "",
      });
    } else if (m.kind === "issues") {
      const r = m.record as Issue | null;
      Object.assign(ifm, {
        id: r?.id ?? 0,
        year: r ? r.year ?? "" : defaultYear(),
        description: r?.description ?? "",
        category: r?.category || ISSUE_CATEGORIES[0],
        unit: r?.unit ?? "",
        status: r?.status || ISSUE_STATUS[0],
        foundDate: r?.foundDate ?? "",
        dueDate: r?.dueDate ?? "",
        closeDate: r?.closeDate ?? "",
        remark: r?.remark ?? "",
      });
    } else if (m.kind === "plans") {
      const r = m.record as Plan | null;
      Object.assign(plf, {
        id: r?.id ?? 0,
        year: r ? r.year ?? "" : defaultYear(),
        name: r?.name ?? "",
        level: r?.level || PLAN_LEVELS[0],
        parentId: r?.parentId != null ? String(r.parentId) : "",
        auditType: r?.auditType || AUDIT_TYPES[0],
        auditedUnit: r?.auditedUnit ?? "",
        owner: r?.owner ?? "",
        startDate: r?.startDate ?? "",
        endDate: r?.endDate ?? "",
        status: r?.status || PLAN_STATUS[0],
        remark: r?.remark ?? "",
      });
    } else if (m.kind === "workProjects") {
      const r = m.record as WorkProject | null;
      Object.assign(wf, {
        id: r?.id ?? 0,
        year: r ? r.year ?? "" : defaultYear(),
        name: r?.name ?? "",
        status: r?.status || WORK_PROJECT_STATUS[0],
        owner: r?.owner ?? "",
        startDate: r?.startDate ?? "",
        endDate: r?.endDate ?? "",
        folderPath: r?.folderPath ?? "",
      });
    } else {
      const r = m.record as Regulation | null;
      Object.assign(rf, {
        id: r?.id ?? 0,
        year: r ? r.year ?? "" : defaultYear(),
        title: r?.title ?? "",
        category: r?.category || REG_CATEGORIES[0],
        docNo: r?.docNo ?? "",
        summary: r?.summary ?? "",
        url: r?.url ?? "",
        updatedDate: r?.updatedDate ?? "",
      });
    }
  },
  { immediate: true },
);

function close() {
  if (saving.value) return;
  ui.modal = null;
}

async function onSubmit() {
  if (saving.value) return;
  saving.value = true;
  try {
    if (kind.value === "projects") {
      if (!pf.name.trim()) throw new Error("请填写项目名称");
      const record: Project = {
        id: pf.id,
        year: pf.year,
        seq: pf.seq.trim(),
        name: pf.name.trim(),
        reportNo: pf.reportNo.trim(),
        businessMode: pf.businessMode.trim(),
        auditType: pf.auditType,
        status: pf.status,
        audited: pf.audited,
        manager: pf.manager.trim(),
        accountant: pf.accountant.trim(),
        chief: pf.chief.trim(),
        planId: pf.planId ? Number(pf.planId) : null,
        contractAmount: yuanToCents(pf.contractAmount),
        settlementAmount: yuanToCents(pf.settlementAmount),
        mgmtFeeRate: pf.mgmtFeeRate.trim(),
        mgmtFeePayable: yuanToCents(pf.mgmtFeePayable),
        salaryPayable: yuanToCents(pf.salaryPayable),
        paidTotal: yuanToCents(pf.paidTotal),
        bookProfit: yuanToCents(pf.bookProfit),
        profitLoss: yuanToCents(pf.profitLoss),
        riskDepositPayable: yuanToCents(pf.riskDepositPayable),
        riskDepositPaid: yuanToCents(pf.riskDepositPaid),
        handoverDate: normDate(pf.handoverDate),
        reportDate: normDate(pf.reportDate),
        submitDate: normDate(pf.submitDate),
        decisionDate: normDate(pf.decisionDate),
        remark: pf.remark.trim(),
      };
      await api.saveProject(record);
    } else if (kind.value === "issues") {
      if (!ifm.description.trim()) throw new Error("请填写问题描述");
      const record: Issue = {
        id: ifm.id,
        year: ifm.year,
        // 序号由后端分配（新增取最大号+1，编辑时保持原值）
        seqNo: 0,
        description: ifm.description.trim(),
        category: ifm.category,
        unit: ifm.unit.trim(),
        status: ifm.status,
        foundDate: normDate(ifm.foundDate),
        dueDate: normDate(ifm.dueDate),
        closeDate: normDate(ifm.closeDate),
        remark: ifm.remark.trim(),
      };
      await api.saveIssue(record);
    } else if (kind.value === "plans") {
      if (!plf.name.trim()) throw new Error("请填写计划名称");
      const record: Plan = {
        id: plf.id,
        year: plf.year,
        // 序号由后端分配（新增取最大号+1，编辑时保持原值）
        seqNo: 0,
        name: plf.name.trim(),
        level: plf.level,
        parentId: plf.level === "集团级" && plf.parentId ? Number(plf.parentId) : null,
        auditType: plf.auditType,
        auditedUnit: plf.auditedUnit.trim(),
        owner: plf.owner.trim(),
        startDate: normDate(plf.startDate),
        endDate: normDate(plf.endDate),
        status: plf.status,
        remark: plf.remark.trim(),
      };
      await api.savePlan(record);
    } else if (kind.value === "workProjects") {
      if (!wf.name.trim()) throw new Error("请填写项目名称");
      const record: WorkProject = {
        id: wf.id,
        year: wf.year,
        name: wf.name.trim(),
        status: wf.status,
        owner: wf.owner.trim(),
        startDate: normDate(wf.startDate),
        endDate: normDate(wf.endDate),
        folderPath: wf.folderPath.trim(),
      };
      await api.saveWorkProject(record);
    } else {
      if (!rf.title.trim()) throw new Error("请填写法规标题");
      const record: Regulation = {
        id: rf.id,
        year: rf.year,
        // 序号由后端分配（新增取最大号+1，编辑时保持原值）
        seqNo: 0,
        title: rf.title.trim(),
        category: rf.category,
        docNo: rf.docNo.trim(),
        summary: rf.summary.trim(),
        url: rf.url.trim(),
        updatedDate: normDate(rf.updatedDate),
      };
      await api.saveRegulation(record);
    }
    ui.modal = null;
    await reload();
  } catch (e) {
    await message(errText(e), { title: "保存失败", kind: "error" });
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="modal-overlay" :class="{ open: !!ui.modal }" @click.self="close">
    <div class="modal-card wide">
      <div class="modal-head">
        <h3>{{ title }}</h3>
        <button class="modal-close" type="button" @click="close">×</button>
      </div>
      <div class="modal-body">
        <!-- 审计项目 -->
        <form v-if="kind === 'projects'" class="form" @submit.prevent="onSubmit">
          <YearSelect v-model="pf.year" />
          <div class="fg">基本信息</div>
          <div class="form-row">
            <label>序号<input v-model="pf.seq" placeholder="留空自动编号" type="text" /></label>
            <label><span class="req">项目名称</span><input v-model="pf.name" placeholder="如：XX公司2026年度经济责任审计" required type="text" /></label>
          </div>
          <div class="form-row">
            <label>报告号<input v-model="pf.reportNo" placeholder="如：豫审报〔2026〕XX号" type="text" /></label>
            <label>经营方式<input v-model="pf.businessMode" placeholder="如：自营 / 承包 / 租赁" type="text" /></label>
          </div>
          <div class="form-row">
            <label>审计类型<select v-model="pf.auditType"><option v-for="o in selectableValues('auditType', AUDIT_TYPES, pf.auditType)" :key="o" :value="o">{{ o }}</option></select></label>
            <label>进度状态<select v-model="pf.status"><option v-for="o in selectableValues('projectStatus', PROJECT_STATUS, pf.status)" :key="o" :value="o">{{ o }}</option></select></label>
          </div>
          <div class="form-row">
            <label>是否经过审计<select v-model="pf.audited"><option v-for="o in YES_NO" :key="o" :value="o">{{ o }}</option></select></label>
          </div>

          <div class="fg">人员与关联</div>
          <div class="form-row">
            <label>项目经理<input v-model="pf.manager" placeholder="如：张伟" type="text" /></label>
            <label>主管会计<input v-model="pf.accountant" type="text" /></label>
          </div>
          <div class="form-row">
            <label>主审<input v-model="pf.chief" type="text" /></label>
            <label>所属计划
              <select v-model="pf.planId">
                <option value="">不关联</option>
                <option v-for="p in projectPlanOptions" :key="p.id" :value="String(p.id)">
                  {{ p.name }}（{{ p.level }}）
                </option>
              </select>
            </label>
          </div>

          <div class="fg">金额（元）</div>
          <div class="form-row">
            <label>合同金额<input v-model="pf.contractAmount" inputmode="decimal" placeholder="0.00" type="text" /></label>
            <label>含税结算金额<input v-model="settlementModel" inputmode="decimal" placeholder="0.00" type="text" /></label>
          </div>
          <div class="form-row">
            <label>管理费上缴比例<input v-model="mgmtRateModel" placeholder="如：10%" type="text" /></label>
            <label>应上缴管理费<input v-model="pf.mgmtFeePayable" inputmode="decimal" placeholder="0.00" type="text" /></label>
          </div>
          <div class="form-row">
            <label>应上缴人员工资<input v-model="pf.salaryPayable" inputmode="decimal" placeholder="0.00" type="text" /></label>
            <label>实际上缴管理费与人员工资<input v-model="pf.paidTotal" inputmode="decimal" placeholder="0.00" type="text" /></label>
          </div>
          <div class="form-row">
            <label>账面利润<input v-model="pf.bookProfit" inputmode="decimal" placeholder="0.00" type="text" /></label>
            <label>盈亏<input v-model="pf.profitLoss" inputmode="decimal" placeholder="0.00" type="text" /></label>
          </div>
          <div class="form-row">
            <label>应缴风险抵押金<input v-model="pf.riskDepositPayable" inputmode="decimal" placeholder="0.00" type="text" /></label>
            <label>实缴风险抵押金<input v-model="pf.riskDepositPaid" inputmode="decimal" placeholder="0.00" type="text" /></label>
          </div>

          <div class="fg">日期</div>
          <div class="form-row">
            <label>资料交接日期<input v-model="pf.handoverDate" type="date" /></label>
            <label>报告日期<input v-model="pf.reportDate" type="date" /></label>
          </div>
          <div class="form-row">
            <label>上报日期<input v-model="pf.submitDate" type="date" /></label>
            <label>审计决定日期<input v-model="pf.decisionDate" type="date" /></label>
          </div>

          <div class="fg">其他</div>
          <label>备注<textarea v-model="pf.remark" rows="2"></textarea></label>
          <div class="form-actions">
            <button class="btn btn-ghost" type="button" @click="close">取消</button>
            <button class="btn btn-primary" :disabled="saving" type="submit">{{ saving ? "保存中..." : "保存" }}</button>
          </div>
        </form>

        <!-- 问题整改 -->
        <form v-else-if="kind === 'issues'" class="form" @submit.prevent="onSubmit">
          <YearSelect v-model="ifm.year" />
          <label><span class="req">问题描述</span><textarea v-model="ifm.description" placeholder="如：XX项目招投标程序不规范" required rows="2"></textarea></label>
          <div class="form-row">
            <label>问题分类<select v-model="ifm.category"><option v-for="o in selectableValues('issueCategory', ISSUE_CATEGORIES, ifm.category)" :key="o" :value="o">{{ o }}</option></select></label>
            <label>责任单位<input v-model="ifm.unit" placeholder="如：项目公司 / 财务部" type="text" /></label>
          </div>
          <div class="form-row">
            <label>销号状态<select v-model="ifm.status"><option v-for="o in selectableValues('issueStatus', ISSUE_STATUS, ifm.status)" :key="o" :value="o">{{ o }}</option></select></label>
            <label>发现日期<input v-model="ifm.foundDate" type="date" /></label>
          </div>
          <div class="form-row">
            <label>整改期限<input v-model="ifm.dueDate" type="date" /></label>
            <label>销号日期<input v-model="ifm.closeDate" type="date" /></label>
          </div>
          <label>备注<textarea v-model="ifm.remark" rows="2"></textarea></label>
          <div class="form-actions">
            <button class="btn btn-ghost" type="button" @click="close">取消</button>
            <button class="btn btn-primary" :disabled="saving" type="submit">{{ saving ? "保存中..." : "保存" }}</button>
          </div>
        </form>

        <!-- 工作项目 -->
        <form v-else-if="kind === 'workProjects'" class="form" @submit.prevent="onSubmit">
          <YearSelect v-model="wf.year" />
          <label><span class="req">项目名称</span><input v-model="wf.name" placeholder="如：2026年度内控自查项目" required type="text" /></label>
          <div class="form-row">
            <label>状态<select v-model="wf.status"><option v-for="o in WORK_PROJECT_STATUS" :key="o" :value="o">{{ o }}</option></select></label>
            <label>负责人<input v-model="wf.owner" placeholder="如：张伟" type="text" /></label>
          </div>
          <div class="form-row">
            <label>开始日期<input v-model="wf.startDate" type="date" /></label>
            <label>结束日期<input v-model="wf.endDate" type="date" /></label>
          </div>
          <label>文件夹路径
            <div class="folder-pick">
              <input :value="wf.folderPath" placeholder="点击右侧按钮选择本机文件夹" readonly type="text" />
              <button class="btn btn-ghost btn-sm" type="button" @click="pickFolder">选择文件夹</button>
              <button v-if="wf.folderPath" class="btn btn-ghost btn-sm" type="button" @click="wf.folderPath = ''">清除</button>
            </div>
          </label>
          <div class="form-actions">
            <button class="btn btn-ghost" type="button" @click="close">取消</button>
            <button class="btn btn-primary" :disabled="saving" type="submit">{{ saving ? "保存中..." : "保存" }}</button>
          </div>
        </form>

        <!-- 法规制度 -->
        <form v-else-if="kind === 'regulations'" class="form" @submit.prevent="onSubmit">
          <YearSelect v-model="rf.year" />
          <label><span class="req">标题</span><input v-model="rf.title" placeholder="如：企业内部控制基本规范" required type="text" /></label>
          <div class="form-row">
            <label>分类<select v-model="rf.category"><option v-for="o in selectableValues('regCategory', REG_CATEGORIES, rf.category)" :key="o" :value="o">{{ o }}</option></select></label>
            <label>文号<input v-model="rf.docNo" placeholder="如：财会〔2008〕7号" type="text" /></label>
          </div>
          <label>要点摘要<textarea v-model="rf.summary" placeholder="记录核心条款、适用范围、易忽略点" rows="3"></textarea></label>
          <label>原文链接<input v-model="rf.url" placeholder="https://..." type="url" /></label>
          <label>更新时间<input v-model="rf.updatedDate" type="date" /></label>
          <div class="form-actions">
            <button class="btn btn-ghost" type="button" @click="close">取消</button>
            <button class="btn btn-primary" :disabled="saving" type="submit">{{ saving ? "保存中..." : "保存" }}</button>
          </div>
        </form>

        <!-- 审计计划 -->
        <form v-else class="form" @submit.prevent="onSubmit">
          <YearSelect v-model="plf.year" />
          <label><span class="req">计划名称</span><input v-model="plf.name" placeholder="如：2026年度集团重点子公司审计计划" required type="text" /></label>
          <div class="form-row">
            <label>计划级别<select v-model="plf.level"><option v-for="o in selectableValues('planLevel', PLAN_LEVELS, plf.level)" :key="o" :value="o">{{ o }}</option></select></label>
            <label>审计类型<select v-model="plf.auditType"><option v-for="o in selectableValues('auditType', AUDIT_TYPES, plf.auditType)" :key="o" :value="o">{{ o }}</option></select></label>
          </div>
          <label v-if="plf.level === '集团级'">所属公司级计划
            <select v-model="plf.parentId">
              <option value="">不关联（独立计划）</option>
              <option v-for="p in parentPlanOptions" :key="p.id" :value="String(p.id)">{{ p.name }}</option>
            </select>
          </label>
          <div class="form-row">
            <label>被审计单位<input v-model="plf.auditedUnit" placeholder="如：集团本部 / XX子公司" type="text" /></label>
            <label>责任人<input v-model="plf.owner" placeholder="如：张伟" type="text" /></label>
          </div>
          <div class="form-row">
            <label>计划开始<input v-model="plf.startDate" type="date" /></label>
            <label>计划完成<input v-model="plf.endDate" type="date" /></label>
          </div>
          <label>计划状态<select v-model="plf.status"><option v-for="o in selectableValues('planStatus', PLAN_STATUS, plf.status)" :key="o" :value="o">{{ o }}</option></select></label>
          <label>备注<textarea v-model="plf.remark" rows="2"></textarea></label>
          <div class="form-actions">
            <button class="btn btn-ghost" type="button" @click="close">取消</button>
            <button class="btn btn-primary" :disabled="saving" type="submit">{{ saving ? "保存中..." : "保存" }}</button>
          </div>
        </form>
      </div>
    </div>
  </div>
</template>

<style scoped>
.folder-pick{display:flex;gap:8px;align-items:center}
.folder-pick input{flex:1;min-width:0}
.folder-pick .btn{flex:none;min-height:40px}
</style>
