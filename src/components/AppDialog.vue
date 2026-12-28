<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, watch, ref } from "vue";
import { appDialog, closeDialog } from "../appDialog";

const okBtn = ref<HTMLButtonElement | null>(null);

const paragraphs = computed(() =>
  appDialog.message
    .replace(/\r\n/g, "\n")
    .split(/\n{2,}/)
    .map((p) => p.trim())
    .filter(Boolean),
);

function onKeydown(e: KeyboardEvent) {
  if (!appDialog.open) return;
  if (e.key === "Escape") {
    e.preventDefault();
    closeDialog(false);
  }
}

watch(
  () => appDialog.open,
  async (open) => {
    if (open) {
      await nextTick();
      okBtn.value?.focus();
    }
  },
);

window.addEventListener("keydown", onKeydown);
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <Teleport to="body">
    <Transition name="app-dialog">
      <div
        v-if="appDialog.open"
        class="app-dialog-overlay"
        @click.self="closeDialog(false)"
      >
        <div class="app-dialog-card" :class="'kind-' + appDialog.kind" role="dialog" aria-modal="true">
          <div class="app-dialog-head">
            <span class="app-dialog-icon">
              <svg v-if="appDialog.kind === 'success'" fill="none" height="22" viewBox="0 0 24 24" width="22">
                <circle cx="12" cy="12" r="9.2" stroke="currentColor" stroke-width="1.8" />
                <path d="M8 12.4l2.7 2.7 5.3-5.8" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9" />
              </svg>
              <svg v-else-if="appDialog.kind === 'warning'" fill="none" height="22" viewBox="0 0 24 24" width="22">
                <path d="M12 3.6 2.8 19.2a1.4 1.4 0 0 0 1.2 2.1h16a1.4 1.4 0 0 0 1.2-2.1L12 3.6z" stroke="currentColor" stroke-linejoin="round" stroke-width="1.8" />
                <path d="M12 9.6v4.6" stroke="currentColor" stroke-linecap="round" stroke-width="1.9" />
                <circle cx="12" cy="17.6" fill="currentColor" r="1.1" />
              </svg>
              <svg v-else-if="appDialog.kind === 'error'" fill="none" height="22" viewBox="0 0 24 24" width="22">
                <circle cx="12" cy="12" r="9.2" stroke="currentColor" stroke-width="1.8" />
                <path d="M9 9l6 6M15 9l-6 6" stroke="currentColor" stroke-linecap="round" stroke-width="1.9" />
              </svg>
              <svg v-else fill="none" height="22" viewBox="0 0 24 24" width="22">
                <circle cx="12" cy="12" r="9.2" stroke="currentColor" stroke-width="1.8" />
                <path d="M12 11v5.2" stroke="currentColor" stroke-linecap="round" stroke-width="1.9" />
                <circle cx="12" cy="7.8" fill="currentColor" r="1.1" />
              </svg>
            </span>
            <h3>{{ appDialog.title }}</h3>
            <button class="app-dialog-close" type="button" title="关闭" @click="closeDialog(false)">×</button>
          </div>
          <div class="app-dialog-body">
            <p v-for="(p, i) in paragraphs" :key="i">{{ p }}</p>
          </div>
          <div class="app-dialog-actions">
            <button
              v-if="appDialog.mode === 'confirm'"
              class="btn btn-ghost dialog-btn"
              type="button"
              @click="closeDialog(false)"
            >
              {{ appDialog.cancelLabel }}
            </button>
            <button
              ref="okBtn"
              class="btn btn-primary dialog-btn"
              type="button"
              @click="closeDialog(true)"
            >
              {{ appDialog.okLabel }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
