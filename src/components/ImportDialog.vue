<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { save } from "@tauri-apps/plugin-dialog";
import { message } from "../appDialog";
import { api } from "../api";
import { KIND_LABELS } from "../excelActions";
import { reload, ui } from "../store";
import type { ImportPreview, TableKey } from "../types";
import { errText } from "../utils";

const loading = ref(false);
const applying = ref(false);
const error = ref("");
const preview = ref<ImportPreview | null>(null);

const kindLabel = computed(() => (ui.importKind ? KIND_LABELS[ui.importKind] : ""));

const canApply = computed(() => {
  const p = preview.value;
  if (!p || loading.value || applying.value) return false;
  return p.newCount + p.existingCount > 0;
});

async function loadPreview(kind: TableKey, path: string) {
  loading.value = true;
  error.value = "";
  preview.value = null;
  try {
    preview.value = await api.importPreview(kind, path);
  } catch (e) {
    error.value = errText(e);
  } finally {
    loading.value = false;
  }
}

watch(
  () => [ui.importOpen, ui.importKind, ui.importPath] as const,
  ([open, kind, path]) => {
    if (open && kind && path) {
      void loadPreview(kind, path);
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
  const kind = ui.importKind;
  if (!kind) return;
  try {
    const target = await save({
      title: `保存${KIND_LABELS[kind]}导入模板`,
      defaultPath: `内审工作台_${KIND_LABELS[kind]}_导入模板.xlsx`,
      filters: [{ name: "Excel 工作簿", extensions: ["xlsx"] }],
    });
    if (!target) return;
    await api.exportTemplate(kind, target);
    await message(`导入模板已保存到：\n${target}`, { title: "下载模板", kind: "info" });
  } catch (e) {
    await message(`保存模板失败：${errText(e)}`, { title: "下载模板", kind: "error" });
  }
}

async function onApply() {
  if (!preview.value || applying.value || !ui.importKind) return;
  applying.value = true;
  try {
    const res = await api.importApply(ui.importKind, ui.importPath);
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
        <h3>导入 Excel · {{ kindLabel }}</h3>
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
                <th>数据类型</th>
                <th style="text-align: right">新增</th>
                <th style="text-align: right">覆盖已有</th>
                <th style="text-align: right">错误行</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>{{ preview.label }}</td>
                <td class="num">{{ preview.newCount }}</td>
                <td class="num">{{ preview.existingCount }}</td>
                <td class="num" :class="{ 'text-red': preview.errorCount > 0 }">
                  {{ preview.errorCount }}
                </td>
              </tr>
            </tbody>
          </table>

          <div v-if="preview.errors.length" class="import-errors">
            <div style="font-weight: 600; margin-bottom: 4px">
              有 {{ preview.errorCount }} 行未通过校验（这些行不会导入）：
            </div>
            <div v-for="e in preview.errors" :key="e.row">第 {{ e.row }} 行：{{ e.message }}</div>
            <div v-if="preview.errorCount > preview.errors.length">
              …仅显示前 {{ preview.errors.length }} 条，共 {{ preview.errorCount }} 条
            </div>
          </div>
          <div v-for="(n, i) in preview.notes" :key="i" class="import-notes">{{ n }}</div>

          <div class="import-options">
            <div class="import-rule">
              导入规则：按去重键匹配已有记录则整行覆盖（表格中留空的单元格也会覆盖原值），未匹配则新增。
            </div>
            <div>
              <button class="import-link" type="button" @click="onDownloadTemplate">
                没有现成表格？下载{{ kindLabel }}导入模板（含字段可选值与填写说明）
              </button>
            </div>
          </div>

          <div class="form-actions" style="margin-top: 18px">
            <button class="btn btn-ghost" type="button" :disabled="applying" @click="onDownloadTemplate">
              下载模板
            </button>
            <button class="btn btn-ghost" type="button" :disabled="applying" @click="close">
              取消
            </button>
            <button class="btn btn-primary" type="button" :disabled="!canApply" @click="onApply">
              {{ applying ? "导入中..." : "确认导入" }}
            </button>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
