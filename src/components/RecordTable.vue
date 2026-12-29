<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch, watchEffect } from "vue";
import { confirm, message } from "../appDialog";
import { api } from "../api";
import { reload } from "../store";
import type { TableColumn, TableKey } from "../types";
import { errText } from "../utils";

/** 表格行：必须有 id，其余字段由使用方通过插槽渲染 */
type TableRow = any;

const props = withDefaults(
  defineProps<{
    columns: TableColumn[];
    rows: TableRow[];
    /** 列配置的本地存储键，按模块区分 */
    storageKey: string;
    kind: TableKey;
    /** 批量删除提示中使用的名称，如「计划」 */
    entityLabel: string;
    expandable?: boolean;
    emptyTitle?: string;
    emptyHint?: string;
  }>(),
  { expandable: true, emptyTitle: "暂无数据", emptyHint: "" },
);

const PAGE_SIZES = [10, 20, 50, 100];
const COL_STORAGE_PREFIX = "aw.cols.";
const WIDTH_STORAGE_PREFIX = "aw.colWidths.";
const PAGE_SIZE_KEY = "aw.pageSize";

const page = ref(1);
const pageSize = ref(loadPageSize());
const selected = ref<number[]>([]);
const expanded = ref<number[]>([]);
const pickerOpen = ref(false);
const visibleKeys = ref<string[]>([]);
const headCheck = ref<HTMLInputElement | null>(null);

/** 手动拖拽调整后的列宽权重（按模块持久化） */
const customWeights = ref<Record<string, number>>(loadCustomWeights());

function loadCustomWeights(): Record<string, number> {
  try {
    const raw = localStorage.getItem(WIDTH_STORAGE_PREFIX + props.storageKey);
    return raw ? JSON.parse(raw) : {};
  } catch {
    return {};
  }
}

function loadPageSize(): number {
  const n = Number(localStorage.getItem(PAGE_SIZE_KEY));
  return PAGE_SIZES.includes(n) ? n : 10;
}

function defaultKeys(): string[] {
  return props.columns.filter((c) => c.locked || !c.defaultHidden).map((c) => c.key);
}

/** 读取本地列配置：过滤已不存在的列，锁定列强制可见 */
function loadVisibleKeys(): void {
  const all = props.columns.map((c) => c.key);
  let saved: string[] = [];
  try {
    const raw = localStorage.getItem(COL_STORAGE_PREFIX + props.storageKey);
    if (raw) saved = JSON.parse(raw);
  } catch {
    saved = [];
  }
  const picked = saved.filter((k) => all.includes(k));
  // 没有本地配置时回落到默认列；有配置时只补齐锁定列（锁定列不可隐藏）
  const keys = picked.length ? picked : defaultKeys();
  for (const col of props.columns) {
    if (col.locked && !keys.includes(col.key)) keys.push(col.key);
  }
  visibleKeys.value = props.columns.filter((c) => keys.includes(c.key)).map((c) => c.key);
}
loadVisibleKeys();

const shownColumns = computed(() =>
  props.columns.filter((c) => c.locked || visibleKeys.value.includes(c.key)),
);

function isVisible(key: string): boolean {
  return props.columns.some((c) => c.key === key && c.locked) || visibleKeys.value.includes(key);
}

function toggleColumn(col: TableColumn, e: Event): void {
  if (col.locked) return;
  const checked = (e.target as HTMLInputElement).checked;
  const set = new Set(visibleKeys.value);
  if (checked) set.add(col.key);
  else set.delete(col.key);
  visibleKeys.value = props.columns.filter((c) => set.has(c.key)).map((c) => c.key);
  localStorage.setItem(COL_STORAGE_PREFIX + props.storageKey, JSON.stringify(visibleKeys.value));
}

function resetColumns(): void {
  localStorage.removeItem(COL_STORAGE_PREFIX + props.storageKey);
  localStorage.removeItem(WIDTH_STORAGE_PREFIX + props.storageKey);
  visibleKeys.value = defaultKeys();
  customWeights.value = {};
}

/* ---------------- 分页 ---------------- */
const total = computed(() => props.rows.length);
const maxPage = computed(() => Math.max(1, Math.ceil(total.value / pageSize.value)));
const pageRows = computed(() => {
  const start = (page.value - 1) * pageSize.value;
  return props.rows.slice(start, start + pageSize.value);
});

const pageItems = computed<(number | "gap")[]>(() => {
  const last = maxPage.value;
  const cur = page.value;
  if (last <= 7) return Array.from({ length: last }, (_, i) => i + 1);
  if (cur <= 4) return [1, 2, 3, 4, 5, "gap", last];
  if (cur >= last - 3) return [1, "gap", last - 4, last - 3, last - 2, last - 1, last];
  return [1, "gap", cur - 1, cur, cur + 1, "gap", last];
});

function goPage(p: number): void {
  if (p < 1 || p > maxPage.value || p === page.value) return;
  page.value = p;
}

watch(pageSize, (v) => {
  localStorage.setItem(PAGE_SIZE_KEY, String(v));
  page.value = 1;
});

watch(() => props.rows, () => {
  // 筛选或刷新后回到第一页，并剔除已不存在的选中项
  page.value = 1;
  const ids = new Set(props.rows.map((r) => r.id));
  const kept = selected.value.filter((id) => ids.has(id));
  if (kept.length !== selected.value.length) selected.value = kept;
});

/* ---------------- 勾选与批量删除 ---------------- */
const pageAllChecked = computed(
  () => pageRows.value.length > 0 && pageRows.value.every((r) => selected.value.includes(r.id)),
);
const pageSomeChecked = computed(() => pageRows.value.some((r) => selected.value.includes(r.id)));

watchEffect(() => {
  if (headCheck.value) {
    headCheck.value.indeterminate = pageSomeChecked.value && !pageAllChecked.value;
  }
});

function toggleRow(id: number, e: Event): void {
  const checked = (e.target as HTMLInputElement).checked;
  if (checked) {
    if (!selected.value.includes(id)) selected.value.push(id);
  } else {
    selected.value = selected.value.filter((x) => x !== id);
  }
}

function togglePageAll(e: Event): void {
  const checked = (e.target as HTMLInputElement).checked;
  const ids = pageRows.value.map((r) => r.id);
  if (checked) {
    const set = new Set(selected.value);
    for (const id of ids) set.add(id);
    selected.value = [...set];
  } else {
    selected.value = selected.value.filter((id) => !ids.includes(id));
  }
}

function clearSelection(): void {
  selected.value = [];
}

// 供外部（如批量销号后）主动清空勾选
defineExpose({ clearSelection });

async function onBatchDelete(): Promise<void> {
  const ids = [...selected.value];
  if (!ids.length) return;
  const ok = await confirm(
    `确定删除选中的 ${ids.length} 条${props.entityLabel}吗？删除后不可恢复。`,
    { title: `批量删除${props.entityLabel}`, kind: "warning", okLabel: "删除", cancelLabel: "取消" },
  );
  if (!ok) return;
  try {
    await api.deleteRecords(props.kind, ids);
    selected.value = [];
    await reload();
  } catch (e) {
    await message(`批量删除失败：${errText(e)}`, { title: "批量删除", kind: "error" });
  }
}

/* ---------------- 行展开 ---------------- */
function isExpanded(id: number): boolean {
  return expanded.value.includes(id);
}

/** 悬停提示：被省略号截断的长文本可直接看全文（操作列不提示） */
function cellTitle(col: TableColumn, row: TableRow): string | undefined {
  if (col.key === "actions") return undefined;
  const v = row[col.key];
  return v === null || v === undefined || v === "" ? undefined : String(v);
}

function toggleExpand(id: number): void {
  const idx = expanded.value.indexOf(id);
  if (idx >= 0) expanded.value.splice(idx, 1);
  else expanded.value.push(id);
}

/** 当前页是否已全部展开 / 是否有展开行，用于批量展开按钮的禁用态 */
const pageAllExpanded = computed(
  () => pageRows.value.length > 0 && pageRows.value.every((r) => expanded.value.includes(r.id)),
);
const pageAnyExpanded = computed(() => pageRows.value.some((r) => expanded.value.includes(r.id)));

/** 一键展开当前页所有行的详情 */
function expandPageAll(): void {
  const set = new Set(expanded.value);
  for (const row of pageRows.value) set.add(row.id);
  expanded.value = [...set];
}

/** 一键收起当前页所有行的详情（保留其他页的展开状态） */
function collapsePageAll(): void {
  const ids = new Set(pageRows.value.map((r) => r.id));
  expanded.value = expanded.value.filter((id) => !ids.has(id));
}

function onRowClick(e: MouseEvent, row: TableRow): void {
  if (!props.expandable) return;
  const target = e.target as HTMLElement;
  // 点在按钮、链接、勾选框上时不切换展开状态
  if (target.closest("button, a, input, select, textarea, label")) return;
  toggleExpand(row.id);
}

const colSpan = computed(
  () => 1 + (props.expandable ? 1 : 0) + shownColumns.value.length,
);

/* ---------------- 列宽：按权重比例分配 + 表头拖拽调整 ---------------- */
/** 默认权重：取列配置的基准 px 数值；未配置的列中名称/标题/描述给较大权重 */
function defaultWeight(col: TableColumn): number {
  const n = Number.parseInt(col.width || "", 10);
  if (Number.isFinite(n) && n > 0) return n;
  return ["name", "title", "description"].includes(col.key) ? 260 : 120;
}

function colWeight(col: TableColumn): number {
  return customWeights.value[col.key] ?? defaultWeight(col);
}

const fixedColsPx = computed(() => 44 + (props.expandable ? 36 : 0));
const totalWeight = computed(() => shownColumns.value.reduce((sum, c) => sum + colWeight(c), 0));

/**
 * 各数据列分配 (100% - 勾选/展开列固定宽) 的对应比例，
 * 新增/取消列或窗口缩放时所有列一起按比例伸缩，不会把某几列压死。
 */
function colStyle(col: TableColumn): { width: string } {
  const ratio = colWeight(col) / totalWeight.value;
  const pct = (ratio * 100).toFixed(3);
  const deduct = (fixedColsPx.value * ratio).toFixed(2);
  return { width: `calc(${pct}% - ${deduct}px)` };
}

/** 表格最小宽度：按当前显示列数给出温和下限，窗口过窄时才横向滚动 */
const tableMinWidth = computed(
  () => `${shownColumns.value.length * 85 + fixedColsPx.value}px`,
);

function startResize(col: TableColumn, e: MouseEvent): void {
  const th = (e.currentTarget as HTMLElement).parentElement;
  if (!th) return;
  const startX = e.clientX;
  const startPx = th.getBoundingClientRect().width;
  // 剩余可分配像素 = 表格内容宽 - 勾选/展开列固定宽
  const containerWidth = th.closest("table")?.getBoundingClientRect().width ?? 1200;
  const availablePx = Math.max(200, containerWidth - fixedColsPx.value);
  const othersWeight = totalWeight.value - colWeight(col);

  const onMove = (ev: MouseEvent) => {
    const nextPx = Math.min(600, Math.max(60, startPx + ev.clientX - startX));
    // 反解权重，使该列占比等于 nextPx / availablePx，其余列按原比例分享剩余空间
    const ratio = Math.min(0.9, nextPx / availablePx);
    const nextWeight = Math.round((othersWeight * ratio) / (1 - ratio));
    customWeights.value = { ...customWeights.value, [col.key]: nextWeight };
  };
  const onUp = () => {
    document.removeEventListener("mousemove", onMove);
    document.removeEventListener("mouseup", onUp);
    document.body.classList.remove("col-resizing");
    localStorage.setItem(WIDTH_STORAGE_PREFIX + props.storageKey, JSON.stringify(customWeights.value));
  };
  document.body.classList.add("col-resizing");
  document.addEventListener("mousemove", onMove);
  document.addEventListener("mouseup", onUp);
}

function onDocClick(e: MouseEvent): void {
  if (!pickerOpen.value) return;
  const target = e.target as HTMLElement;
  if (!target.closest(".col-picker")) pickerOpen.value = false;
}

onMounted(() => document.addEventListener("click", onDocClick));
onBeforeUnmount(() => document.removeEventListener("click", onDocClick));
</script>

<template>
  <div class="table-card">
    <div class="table-topbar">
      <div class="table-total">共 <b>{{ total }}</b> 条</div>
      <div class="topbar-actions">
        <template v-if="expandable">
          <button
            :disabled="pageAllExpanded"
            class="btn btn-ghost btn-sm"
            title="展开当前页所有行的详情"
            type="button"
            @click="expandPageAll"
          >
            <svg fill="none" height="14" viewBox="0 0 24 24" width="14">
              <path d="M6 9l6 6 6-6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8" />
            </svg>
            展开详情
          </button>
          <button
            :disabled="!pageAnyExpanded"
            class="btn btn-ghost btn-sm"
            title="收起当前页所有行的详情"
            type="button"
            @click="collapsePageAll"
          >
            <svg fill="none" height="14" viewBox="0 0 24 24" width="14">
              <path d="M6 15l6-6 6 6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8" />
            </svg>
            收起详情
          </button>
        </template>
        <div class="col-picker">
          <button class="btn btn-ghost btn-sm" type="button" @click.stop="pickerOpen = !pickerOpen">
            <svg fill="none" height="14" viewBox="0 0 24 24" width="14">
              <path d="M4 7h9M19 7h1M4 17h5M15 17h5" stroke="currentColor" stroke-linecap="round" stroke-width="1.8" />
              <circle cx="15.5" cy="7" r="2.2" stroke="currentColor" stroke-width="1.8" />
              <circle cx="11.5" cy="17" r="2.2" stroke="currentColor" stroke-width="1.8" />
            </svg>
            列展示
          </button>
          <div v-if="pickerOpen" class="col-picker-panel">
            <div class="col-picker-head">
              <span>列展示</span>
              <button class="link-btn" type="button" @click="resetColumns">重置</button>
            </div>
            <label
              v-for="col in columns"
              :key="col.key"
              class="col-picker-item"
              :class="{ locked: col.locked }"
            >
              <input
                :checked="isVisible(col.key)"
                :disabled="col.locked"
                type="checkbox"
                @change="toggleColumn(col, $event)"
              />
              <span>{{ col.label }}</span>
            </label>
          </div>
        </div>
      </div>
    </div>

    <div v-if="selected.length" class="batch-bar">
      <span class="batch-text">已选 <b>{{ selected.length }}</b> 条</span>
      <div class="batch-actions">
        <slot name="batch-actions" :ids="selected" :count="selected.length" />
        <button class="btn btn-danger-ghost btn-sm" type="button" @click="onBatchDelete">批量删除</button>
        <button class="btn btn-ghost btn-sm" type="button" @click="clearSelection">取消选择</button>
      </div>
    </div>

    <div v-if="pageRows.length === 0" class="empty">
      <div class="empty-title">{{ emptyTitle }}</div>
      <div v-if="emptyHint" class="empty-hint">{{ emptyHint }}</div>
    </div>
    <div v-else class="table-scroll">
      <table class="data-table" :style="{ minWidth: tableMinWidth }">
        <thead>
          <tr>
            <th class="cell-check" style="width: 42px">
              <input
                ref="headCheck"
                :checked="pageAllChecked"
                type="checkbox"
                @change="togglePageAll"
              />
            </th>
            <th v-if="expandable" style="width: 36px"></th>
            <th
              v-for="col in shownColumns"
              :key="col.key"
              :class="[`cell-${col.key}`, col.align ? `ta-${col.align}` : '']"
              :style="colStyle(col)"
            >
              {{ col.label }}
              <span class="col-resizer" title="拖拽调整列宽" @mousedown.stop.prevent="startResize(col, $event)" @click.stop></span>
            </th>
          </tr>
        </thead>
        <tbody>
          <template v-for="row in pageRows" :key="row.id">
            <tr class="data-row" :class="{ selected: selected.includes(row.id) }" @click="onRowClick($event, row)">
              <td class="cell-check">
                <input
                  :checked="selected.includes(row.id)"
                  type="checkbox"
                  @click.stop
                  @change="toggleRow(row.id, $event)"
                />
              </td>
              <td v-if="expandable">
                <button class="row-toggle" :class="{ open: isExpanded(row.id) }" type="button" @click.stop="toggleExpand(row.id)">
                  <svg fill="none" height="14" viewBox="0 0 24 24" width="14">
                    <path d="M9 6l6 6-6 6" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" />
                  </svg>
                </button>
              </td>
              <td
                v-for="col in shownColumns"
                :key="col.key"
                :class="[`cell-${col.key}`, col.align ? `ta-${col.align}` : '']"
                :title="cellTitle(col, row)"
              >
                <slot :name="`cell-${col.key}`" :row="row">{{ row[col.key] }}</slot>
              </td>
            </tr>
            <tr v-if="expandable && isExpanded(row.id)" class="expand-row">
              <td :colspan="colSpan">
                <div class="detail-panel">
                  <slot name="expand" :row="row" />
                </div>
              </td>
            </tr>
          </template>
        </tbody>
      </table>
    </div>

    <div class="table-pager">
      <label class="pager-size">
        每页
        <select v-model.number="pageSize">
          <option v-for="s in PAGE_SIZES" :key="s" :value="s">{{ s }}</option>
        </select>
        条
      </label>
      <div class="pager-pages">
        <button class="pager-btn" :disabled="page <= 1" type="button" @click="goPage(page - 1)">‹</button>
        <template v-for="(p, i) in pageItems" :key="`${p}-${i}`">
          <span v-if="p === 'gap'" class="pager-gap">…</span>
          <button
            v-else
            class="pager-btn"
            :class="{ active: p === page }"
            type="button"
            @click="goPage(p)"
          >
            {{ p }}
          </button>
        </template>
        <button class="pager-btn" :disabled="page >= maxPage" type="button" @click="goPage(page + 1)">›</button>
      </div>
    </div>
  </div>
</template>
