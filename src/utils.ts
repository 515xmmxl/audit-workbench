/** 金额（分）→ 显示文本 ¥1,234.50 */
export function fmtMoney(cents: number | null | undefined): string {
  if (cents === null || cents === undefined) return "";
  const yuan = cents / 100;
  const neg = yuan < 0;
  const abs = Math.abs(yuan).toFixed(2).split(".");
  const intPart = abs[0].replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return (neg ? "-" : "") + "¥" + intPart + "." + abs[1];
}

/** 金额（分）→ 表单输入框显示的元字符串 */
export function centsToYuanInput(cents: number | null | undefined): string {
  if (cents === null || cents === undefined) return "";
  return trimTrailingZeros((cents / 100).toFixed(2));
}

function trimTrailingZeros(s: string): string {
  return s.replace(/(\.\d*?)0+$/, "$1").replace(/\.$/, "");
}

/** 表单输入的元字符串 → 分；空返回 null；非法抛错 */
export function yuanToCents(raw: string): number | null {
  const s = String(raw ?? "")
    .replace(/[¥￥,，\s元]/g, "")
    .trim();
  if (!s) return null;
  const v = Number(s);
  if (!Number.isFinite(v)) throw new Error(`金额格式不正确：${raw}`);
  return Math.round(v * 100);
}

/** 规范化日期为 YYYY-MM-DD；空返回空串；非法抛错 */
export function normDate(raw: string): string {
  const s = String(raw ?? "").trim();
  if (!s) return "";
  const m = s.match(/^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})/);
  if (m) {
    return `${m[1]}-${m[2].padStart(2, "0")}-${m[3].padStart(2, "0")}`;
  }
  if (/^\d{8}$/.test(s)) {
    return `${s.slice(0, 4)}-${s.slice(4, 6)}-${s.slice(6, 8)}`;
  }
  throw new Error(`日期格式不正确：${raw}`);
}

export function fmtDate(v: string | null | undefined): string {
  if (!v) return "";
  const m = String(v).match(/^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})/);
  if (m) return `${m[1]}-${m[2].padStart(2, "0")}-${m[3].padStart(2, "0")}`;
  const d = new Date(v);
  if (Number.isNaN(d.getTime())) return String(v).slice(0, 10);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

export function todayStr(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** 距目标日期天数（负数为已逾期） */
export function daysDiff(dateStr: string): number | null {
  if (!dateStr) return null;
  const t = new Date(dateStr + "T00:00:00");
  if (Number.isNaN(t.getTime())) return null;
  const now = new Date();
  now.setHours(0, 0, 0, 0);
  return Math.round((t.getTime() - now.getTime()) / 86400000);
}

export function statusClass(s: string): string {
  const map: Record<string, string> = {
    待启动: "pill-gray",
    进行中: "pill-blue",
    现场结束: "pill-purple",
    报告阶段: "pill-amber",
    已完成: "pill-green",
    未整改: "pill-red",
    整改中: "pill-amber",
    已销号: "pill-green",
    计划中: "pill-gray",
    已立项: "pill-purple",
    已调整: "pill-amber",
    筹备中: "pill-gray",
    完成归档: "pill-green",
  };
  return map[s] || "pill-gray";
}

/** 解析比例文本：支持 "10%"、"10"（大于 1 视为百分数）、"0.1" */
export function parsePct(raw: string): number | null {
  if (!raw) return null;
  const m = String(raw).match(/(\d+(?:\.\d+)?)\s*%/);
  if (m) return parseFloat(m[1]) / 100;
  const n = parseFloat(raw);
  if (!Number.isNaN(n)) return n > 1 ? n / 100 : n;
  return null;
}

/** 宽松解析金额（元）文本为分；空或不合法返回 null */
export function parseYuanCents(raw: string): number | null {
  const s = String(raw ?? "").replace(/[¥￥,，\s元]/g, "").trim();
  if (!s) return null;
  const v = Number(s);
  return Number.isFinite(v) ? Math.round(v * 100) : null;
}

export function timestampForFile(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}${p(d.getMonth() + 1)}${p(d.getDate())}_${p(d.getHours())}${p(d.getMinutes())}`;
}

export function errText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return String(e);
}
