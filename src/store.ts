import { computed, reactive } from "vue";
import { api } from "./api";
import type { Issue, Plan, Project, Regulation, TableKey } from "./types";
import { daysDiff, fmtDate } from "./utils";

export const store = reactive({
  loaded: false,
  loadError: "",
  projects: [] as Project[],
  issues: [] as Issue[],
  plans: [] as Plan[],
  regulations: [] as Regulation[],
  activeTab: "overview",
});

export type AnyRecord = Project | Issue | Plan | Regulation;

export const ui = reactive<{
  modal: { kind: TableKey; record: AnyRecord | null } | null;
  importOpen: boolean;
  importPath: string;
}>({
  modal: null,
  importOpen: false,
  importPath: "",
});

export async function reload(): Promise<void> {
  const data = await api.getAll();
  store.projects = data.projects;
  store.issues = data.issues;
  store.plans = data.plans;
  store.regulations = data.regulations;
  store.loaded = true;
}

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
  const total = store.projects.length;
  const sc: Record<string, number> = {};
  for (const r of store.projects) {
    const s = r.status || "未分类";
    sc[s] = (sc[s] || 0) + 1;
  }
  return { total, sc };
});

export const planStats = computed(() => {
  let group = 0;
  let company = 0;
  for (const p of store.plans) {
    if ((p.level || "集团级") === "集团级") group++;
    else company++;
  }
  return { total: store.plans.length, group, company };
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
