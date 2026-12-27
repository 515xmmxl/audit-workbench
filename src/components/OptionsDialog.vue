<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { message } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import { OPTION_GROUPS } from "../options";
import { store, ui } from "../store";
import { errText } from "../utils";

const activeKey = ref(OPTION_GROUPS[0].key);
const items = ref<string[]>([]);
const newValue = ref("");
const saving = ref(false);

const activeGroup = computed(
  () => OPTION_GROUPS.find((g) => g.key === activeKey.value) ?? OPTION_GROUPS[0],
);

function currentValues(key: string): string[] {
  const list = store.options[key];
  if (list && list.length) return [...list];
  const def = OPTION_GROUPS.find((g) => g.key === key);
  return def ? [...def.defaults] : [];
}

function loadGroup(key: string) {
  activeKey.value = key;
  items.value = currentValues(key);
  newValue.value = "";
}

watch(
  () => ui.settingsOpen,
  (open) => {
    if (open) loadGroup(activeKey.value);
  },
  { immediate: true },
);

function close() {
  if (saving.value) return;
  ui.settingsOpen = false;
}

function addItem() {
  const v = newValue.value.trim();
  if (!v) return;
  if (v.length > 20) {
    void message("单个选项不能超过 20 个字符。", { title: "设置", kind: "warning" });
    return;
  }
  if (items.value.includes(v)) {
    void message("该选项已存在。", { title: "设置", kind: "warning" });
    return;
  }
  if (items.value.length >= 50) {
    void message("每组最多 50 个选项。", { title: "设置", kind: "warning" });
    return;
  }
  items.value.push(v);
  newValue.value = "";
}

function removeItem(index: number) {
  items.value.splice(index, 1);
}

function moveItem(index: number, delta: number) {
  const target = index + delta;
  if (target < 0 || target >= items.value.length) return;
  const list = items.value;
  [list[index], list[target]] = [list[target], list[index]];
}

async function onSave() {
  if (saving.value) return;
  const clean = items.value.map((s) => s.trim()).filter(Boolean);
  if (!clean.length) {
    await message("至少保留一个选项。", { title: "设置", kind: "warning" });
    return;
  }
  saving.value = true;
  try {
    const saved = await api.saveOptions(activeKey.value, clean);
    store.options[activeKey.value] = saved;
    items.value = [...saved];
    await message(`「${activeGroup.value.label}」已保存。`, { title: "设置", kind: "info" });
  } catch (e) {
    await message(`保存失败：${errText(e)}`, { title: "设置", kind: "error" });
  } finally {
    saving.value = false;
  }
}

async function onReset() {
  if (saving.value) return;
  saving.value = true;
  try {
    const reset = await api.resetOptions(activeKey.value);
    store.options[activeKey.value] = reset;
    items.value = [...reset];
    await message(`「${activeGroup.value.label}」已恢复默认值。`, {
      title: "设置",
      kind: "info",
    });
  } catch (e) {
    await message(`恢复失败：${errText(e)}`, { title: "设置", kind: "error" });
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="modal-overlay" :class="{ open: ui.settingsOpen }" @click.self="close">
    <div class="modal-card wide">
      <div class="modal-head">
        <h3>设置 · 下拉选项</h3>
        <button class="modal-close" type="button" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="options-layout">
          <aside class="options-groups">
            <button
              v-for="g in OPTION_GROUPS"
              :key="g.key"
              class="options-group"
              :class="{ active: g.key === activeKey }"
              type="button"
              @click="loadGroup(g.key)"
            >
              {{ g.label }}
              <span class="options-count">{{ (store.options[g.key] || g.defaults).length }}</span>
            </button>
          </aside>

          <div class="options-panel">
            <div class="options-head">
              <b>{{ activeGroup.label }}</b>
              <span class="options-hint">修改后点击保存生效；删除的选项不影响已有记录</span>
            </div>

            <div class="options-list">
              <div v-for="(item, i) in items" :key="i" class="options-row">
                <span class="options-index">{{ i + 1 }}</span>
                <input v-model="items[i]" maxlength="20" type="text" />
                <button class="btn-icon" :disabled="i === 0" title="上移" type="button" @click="moveItem(i, -1)">↑</button>
                <button
                  class="btn-icon"
                  :disabled="i === items.length - 1"
                  title="下移"
                  type="button"
                  @click="moveItem(i, 1)"
                >
                  ↓
                </button>
                <button class="btn-icon danger" title="删除" type="button" @click="removeItem(i)">×</button>
              </div>
              <div v-if="items.length === 0" class="empty-hint">暂无选项，请在下方添加</div>
            </div>

            <div class="options-add">
              <input
                v-model="newValue"
                maxlength="20"
                placeholder="新增选项（最多 20 字）"
                type="text"
                @keyup.enter="addItem"
              />
              <button class="btn btn-ghost" type="button" @click="addItem">添加</button>
            </div>

            <div class="form-actions">
              <button class="btn btn-ghost" type="button" @click="close">关闭</button>
              <button class="btn btn-ghost" :disabled="saving" type="button" @click="onReset">
                恢复默认
              </button>
              <button class="btn btn-primary" :disabled="saving" type="button" @click="onSave">
                {{ saving ? "保存中..." : "保存" }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
