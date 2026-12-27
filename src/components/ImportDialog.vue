<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { message, save } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { reload, ui } from "../store";
import type { ImportPreview } from "../types";
import { errText } from "../utils";

const loading = ref(false);
const applying = ref(false);
const error = ref("");
const preview = ref<ImportPreview | null>(null);
const mode = ref<"skip" | "overwrite">("skip");

const canApply = computed(() => {
  const p = preview.value;
  if (!p || loading.value || applying.value) return false;
  if (p.totalNew > 0) return true;
  return mode.value === "overwrite" && p.totalExisting > 0;
});

async function loadPreview(path: string) {
  loading.value = true;
  error.value = "";
  preview.value = null;
  mode.value = "skip";
  try {
    preview.value = await api.importPreview(path);
  } catch (e) {
    error.value = errText(e);
  } finally {
    loading.value = false;
  }
}

watch(
  () => [ui.importOpen, ui.importPath] as const,
  ([open, path]) => {
    if (open && path) {
      void loadPreview(path);
    } else if (!open) {
      preview.value = null;
      error.value = "";
    }
  },
  { immediate: true },
);

function close() {
  if (applying.value) return;
  ui.importOpen = false;
}

async function onDownloadTemplate() {
  try {
    const target = await save({
      title: "保存导入模板",
      defaultPath: "内审工作台_导入模板.xlsx",
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx"] }],
    });
    if (!target) return;
    await api.exportTemplate(target);
    await message(`导入模板已保存到：\n${target}`, { title: "下载模板", kind: "info" });
  } catch (e) {
    await message(`保存模板失败：${errText(e)}`, { title: "下载模板", kind: "error" });
  }
}

async function onApply() {
  if (!preview.value || applying.value) return;
  applying.value = true;
  try {
    const res = await api.importApply(ui.importPath, mode.value);
    ui.importOpen = false;
    await reload();
    await message(res.summary, { title: "导入完成", kind: "info" });
  } catch (e) {
    await message(`导入失败：${errText(e)}\n\n本次导入未写入任何数据（已回滚）。`, {
      title: "导入失败",
      kind: "error",
    });
  } finally {
    applying.value = false;
  }
}
</script>

<template>
  <div class="modal-overlay" :class="{ open: ui.importOpen }" @click.self="close">
    <div class="modal-card wide">
      <div class="modal-head">
        <h3>导入 Excel</h3>
        <button class="modal-close" type="button" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="import-file">文件：{{ ui.importPath }}</div>

        <div v-if="loading" class="empty" style="padding: 20px 0">
          <div class="empty-hint">正在解析工作表，请稍候…</div>
        </div>

        <div v-else-if="error" class="import-errors" style="max-height: none">
          <div>解析失败：{{ error }}</div>
        </div>

        <template v-else-if="preview">
          <table class="import-table">
            <thead>
              <tr>
                <th>工作表</th>
                <th style="text-align: right">新增</th>
                <th style="text-align: right">已存在/重复</th>
                <th style="text-align: right">错误行</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="s in preview.sheets" :key="s.sheetName">
                <td>{{ s.sheetName }}</td>
                <td class="num">{{ s.newCount }}</td>
                <td class="num">{{ s.existingCount }}</td>
                <td class="num" :class="{ 'text-red': s.errorCount > 0 }">{{ s.errorCount }}</td>
              </tr>
            </tbody>
          </table>

          <template v-for="s in preview.sheets" :key="'detail-' + s.sheetName">
            <div v-if="s.errors.length" class="import-errors">
              <div style="font-weight: 600; margin-bottom: 4px">
                「{{ s.sheetName }}」有 {{ s.errorCount }} 行未通过校验（这些行不会导入）：
              </div>
              <div v-for="e in s.errors" :key="e.row">第 {{ e.row }} 行：{{ e.message }}</div>
              <div v-if="s.errorCount > s.errors.length">
                …仅显示前 {{ s.errors.length }} 条，共 {{ s.errorCount }} 条
              </div>
            </div>
            <div v-for="(n, i) in s.notes" :key="i" class="import-notes">{{ n }}</div>
          </template>

          <div class="import-options">
            <label class="import-radio">
              <input v-model="mode" type="radio" value="skip" />
              <span>
                跳过已存在/重复的记录（只新增）
                <small>适合首次导入或补充新数据</small>
              </span>
            </label>
            <label class="import-radio" :class="{ disabled: preview.totalExisting === 0 }">
              <input v-model="mode" :disabled="preview.totalExisting === 0" type="radio" value="overwrite" />
              <span>
                覆盖更新已存在的记录
                <small>按去重键匹配后，用表格内容覆盖原记录（空单元格也会覆盖）</small>
              </span>
            </label>
            <div>
              <button class="import-link" type="button" @click="onDownloadTemplate">
                没有现成表格？下载导入模板（含各字段可选值与填写说明）
              </button>
            </div>
          </div>

          <div class="form-actions" style="margin-top: 18px">
            <button class="btn btn-ghost" type="button" :disabled="applying" @click="onDownloadTemplate">
              下载模板
            </button>
            <button class="btn btn-ghost" type="button" :disabled="applying" @click="close">取消</button>
            <button class="btn btn-primary" type="button" :disabled="!canApply" @click="onApply">
              {{ applying ? "导入中..." : "确认导入" }}
            </button>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
