#!/usr/bin/env node
// 根据上一个版本标签以来的提交生成更新说明（Markdown），供更新弹窗与 GitHub Release 使用
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

function arg(name, fallback = "") {
  const index = process.argv.indexOf(`--${name}`);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

const version = arg("version", "").replace(/^v/, "");
const outPath = resolve(arg("out", ".release-work/release-notes.md"));
const fallbackPath = resolve(arg("fallback", "docs/release-notes.md"));

function git(args) {
  return execFileSync("git", args, { encoding: "utf8" }).trim();
}

function compareSemver(a, b) {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < 3; i++) {
    if (pa[i] !== pb[i]) return pa[i] - pb[i];
  }
  return 0;
}

let tags = [];
try {
  tags = git(["tag", "--list", "v*"]).split(/\r?\n/).filter(Boolean);
} catch {
  tags = [];
}

const previous = tags
  .map((tag) => ({ tag, version: tag.slice(1) }))
  .filter((t) => /^\d+\.\d+\.\d+$/.test(t.version) && (!version || compareSemver(t.version, version) < 0))
  .sort((a, b) => compareSemver(a.version, b.version))
  .at(-1);

function unique(list) {
  return [...new Set(list)];
}

function emitSection(title, entries, lines) {
  if (!entries.length) return;
  lines.push(`### ${title}`, "");
  for (const entry of entries) lines.push(entry);
  lines.push("");
}

let notes = "";
if (previous) {
  const subjects = git(["log", "--no-merges", "--format=%s", `${previous.tag}..HEAD`])
    .split(/\r?\n/)
    .filter(Boolean);
  const features = [];
  const fixes = [];
  const others = [];

  for (const subject of subjects) {
    const match = subject.match(/^(feat|fix|perf|refactor|style|build|chore|docs|test|ci)(?:\(([^)]+)\))?(!)?:\s+(.+)$/);
    if (!match) continue;
    const [, type, scope, breaking, rawDesc] = match;
    // 仅汇总用户可感知的变更
    if (["chore", "docs", "test", "ci"].includes(type)) continue;
    let desc = rawDesc.trim();
    if (breaking) desc += "（不兼容变更）";
    const entry = scope ? `- ${desc}（${scope}）` : `- ${desc}`;
    if (type === "feat") features.push(entry);
    else if (type === "fix") fixes.push(entry);
    else others.push(entry);
  }

  const lines = [];
  emitSection("新功能", unique(features), lines);
  emitSection("修复", unique(fixes), lines);
  emitSection("优化", unique(others), lines);
  if (!lines.length) {
    lines.push("- 例行发布，无用户可感知的变更。", "");
  }
  if (version) {
    console.log(`更新说明基于 ${previous.tag}..HEAD 生成（v${version}）`);
  }
  notes = lines.join("\n").trim() + "\n";
} else if (existsSync(fallbackPath)) {
  notes = readFileSync(fallbackPath, "utf8").trim() + "\n";
} else {
  notes = `- 内审工作台 v${version || ""} 发布。\n`;
}

mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, notes, "utf8");
console.log(notes);
