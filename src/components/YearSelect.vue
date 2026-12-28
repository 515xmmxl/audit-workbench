<script setup lang="ts">
import { computed } from "vue";
import { years } from "../store";

const props = defineProps<{ modelValue: string }>();
const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

// 数据中出现过的年度 + 当前值兜底，避免编辑旧记录时丢失年度
const options = computed(() => {
  const list = years.value;
  if (props.modelValue && !list.includes(props.modelValue)) {
    return [...list, props.modelValue];
  }
  return list;
});

function onChange(e: Event) {
  emit("update:modelValue", (e.target as HTMLSelectElement).value);
}
</script>

<template>
  <label>年度
    <select :value="modelValue" @change="onChange">
      <option value="">（未分类）</option>
      <option v-for="y in options" :key="y" :value="y">{{ y }}年</option>
    </select>
  </label>
</template>
