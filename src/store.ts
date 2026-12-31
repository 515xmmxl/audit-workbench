import { computed, reactive } from "vue";
import { api } from "./api";
import type { Issue, Plan, Project, Regulation, TableKey, WorkProject } from "./types";
import { daysDiff, fmtDate } from "./utils";

export const store = reactive({
  loaded: false,
  loadError: "",
  projects: [] as Project[],
  issues: [] as Issue[],
  plans: [] as Plan[],
  regulations: [] as Regulation[],
  workProjects: [] as WorkProject[],
  /** 可配置的下拉选项（key 与后端 option_items 分组一致） */
  options: {} as Record<string, string[]>,
  activeTab: "overview",
  /** 年度筛选：空串表示全部年度 */
  currentYear: "",
});

export type AnyRecord = Project | Issue | Plan | Regulation | WorkProject;

export const ui = reactive<{
  modal: { kind: TableKey; record: AnyRecord | null } | null;
  importOpen: boolean;
  importKind: TableKey | "";
  importPath: string;
  dataOpen: boolean;
  settingsOpen: boolean;
}>({
  modal: null,
  importOpen: false,
  importKind: "",
  importPath: "",
  dataOpen: false,
  settingsOpen: false,
});

export async function reload(): Promise<void> {
  const data = await api.getAll();
  store.projects = data.projects;
  store.issues = data.issues;
  store.plans = data.plans;
  store.regulations = data.regulations;
  store.workProjects = data.workProjects;
  try {
    store.options = await api.getOptions();
  } catch {
    // 选项加载失败时沿用内置默认值，不影响数据浏览
  }
  store.loaded = true;
}

/** 下拉选项：优先使用设置中的配置，缺失时回退内置默认值 */
export function optionValues(group: string, fallback: readonly string[]): string[] {
  const list = store.options[group];
  return list && list.length ? list : [...fallback];
}

/** 编辑记录时，若当前值已不在配置中（选项被删除），追加为可选项避免丢失 */
export function selectableValues(
  group: string,
  fallback: readonly string[],
  current: string,
): string[] {
  const list = optionValues(group, fallback);
  if (current && !list.includes(current)) {
    return [...list, current];
  }
  return list;
}

/** 是否属于当前选中的年度（未选择年度时全部命中） */
export function matchYear(r: { year: string }): boolean {
  return !store.currentYear || (r.year || "") === store.currentYear;
}

/** 可选年度：各模块数据中出现过的年度 + 当前自然年，按年份倒序 */
export const years = computed<string[]>(() => {
  const set = new Set<string>();
  for (const list of [store.projects, store.issues, store.plans, store.regulations, store.workProjects]) {
    for (const r of list) {
      if (r.year) set.add(r.year);
    }
  }
  set.add(String(new Date().getFullYear()));
  return [...set].sort((a, b) => Number(b) - Number(a));
});

export function planNameOf(id: number | null | undefined): string {
  if (!id) return "";
  const p = store.plans.find((x) => x.id === id);
  return p ? p.name : "";
}

export const issueStats = computed(() => {
  let total = store.issues.length;
  let closed = 0;
  let overdue = 0;
  const cat: Record<string, number> = {};
  for (const r of store.issues) {
    if (!matchYear(r)) continue;
    if (r.status === "已销号") closed++;
    else if (r.dueDate) {
      const diff = daysDiff(fmtDate(r.dueDate));
      if (diff !== null && diff < 0) overdue++;
    }
    const c = r.category || "其他";
    cat[c] = (cat[c] || 0) + 1;
  }
  return {
    total,
    closed,
    overdue,
    rate: total ? Math.round((closed / total) * 100) : 0,
    cat,
  };
});

export const projectStats = computed(() => {
  let total = 0;
  const sc: Record<string, number> = {};
  for (const r of store.projects) {
    if (!matchYear(r)) continue;
    total++;
    const s = r.status || "未分类";
    sc[s] = (sc[s] || 0) + 1;
  }
  return { total, sc };
});

export const planStats = computed(() => {
  let total = 0;
  let group = 0;
  let company = 0;
  let done = 0;
  let doneGroup = 0;
  let doneCompany = 0;
  for (const p of store.plans) {
    if (!matchYear(p)) continue;
    total++;
    const isGroup = (p.level || "集团级") === "集团级";
    if (isGroup) group++;
    else company++;
    if (p.status === "已完成") {
      done++;
      if (isGroup) doneGroup++;
      else doneCompany++;
    }
  }
  return { total, group, company, done, doneGroup, doneCompany };
});

export interface TodayItem {
  tag: "overdue" | "soon";
  type: "issue" | "project";
  title: string;
  sub: string;
  days: number;
  id: number;
}

export const todayItems = computed<TodayItem[]>(() => {
  const items: TodayItem[] = [];
  for (const r of store.issues) {
    if (!matchYear(r)) continue;
    if (r.status === "已销号") continue;
    if (!r.dueDate) continue;
    const diff = daysDiff(fmtDate(r.dueDate));
    if (diff === null) continue;
    if (diff > 3) continue;
    items.push({
      tag: diff < 0 ? "overdue" : "soon",
      type: "issue",
      title: r.description,
      sub: `${r.unit || ""}${r.unit ? " · " : ""}整改期限 ${fmtDate(r.dueDate)}`,
      days: diff,
      id: r.id,
    });
  }
  for (const r of store.projects) {
    if (!matchYear(r)) continue;
    if (r.status === "已完成") continue;
    if (!r.submitDate) continue;
    const diff = daysDiff(fmtDate(r.submitDate));
    if (diff === null) continue;
    if (diff > 3) continue;
    items.push({
      tag: diff < 0 ? "overdue" : "soon",
      type: "project",
      title: r.name,
      sub: `${r.manager || ""}${r.manager ? " · " : ""}上报 ${fmtDate(r.submitDate)}`,
      days: diff,
      id: r.id,
    });
  }
  items.sort((a, b) => a.days - b.days);
  return items;
});
