<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { dismissPrompt, installUpdate, updater } from "../updater";
import MarkdownNotes from "./MarkdownNotes.vue";

const currentVersion = ref("");
const downloading = computed(() => updater.status === "downloading");
const failed = computed(() => !downloading.value && !!updater.installError);
const hasNotes = computed(() => updater.notes.trim().length > 0);

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && updater.prompt && !downloading.value) {
    e.preventDefault();
    dismissPrompt();
  }
}

onMounted(async () => {
  window.addEventListener("keydown", onKeydown);
  try {
    currentVersion.value = await getVersion();
  } catch {
    // 获取当前版本失败时不影响更新流程
  }
});
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <Teleport to="body">
    <Transition name="app-dialog">
      <div
        v-if="updater.prompt"
        class="update-overlay"
        @click.self="!downloading && dismissPrompt()"
      >
        <div class="update-card" role="dialog" aria-modal="true">
          <div class="update-hero">
            <span class="update-hero-icon">
              <svg fill="none" height="24" viewBox="0 0 24 24" width="24">
                <path d="M12 19V6m0 0-5 5m5-5 5 5" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" />
              </svg>
            </span>
            <div class="update-hero-text">
              <div class="update-hero-title">
                <template v-if="downloading">正在下载更新</template>
                <template v-else-if="failed">更新安装失败</template>
                <template v-else>
                  发现新版本 <span class="update-version">v{{ updater.version }}</span>
                </template>
              </div>
              <div class="update-hero-sub">
                <template v-if="currentVersion">当前 v{{ currentVersion }} → 最新 v{{ updater.version }}</template>
                <template v-else>最新版本 v{{ updater.version }}</template>
              </div>
            </div>
            <button
              v-if="!downloading"
              class="update-close"
              type="button"
              title="关闭"
              @click="dismissPrompt()"
            >
              ×
            </button>
          </div>

          <div class="update-body">
            <template v-if="downloading">
              <div class="update-progress-head">
                <span>正在下载并安装更新，请勿关闭应用…</span>
                <b>{{ updater.progress }}%</b>
              </div>
              <div class="update-progress-track">
                <div class="update-progress-fill" :style="{ width: updater.progress + '%' }"></div>
              </div>
              <div class="update-tip">下载完成后会自动安装并重启应用，本地数据不会丢失。</div>
            </template>

            <template v-else-if="failed">
              <div class="update-error">
                <div class="update-error-title">升级未能完成</div>
                <div class="update-error-msg">{{ updater.installError }}</div>
              </div>
              <div class="update-tip">
                可点击「重试」再次安装；若仍失败，请前往 GitHub Releases 手动下载最新安装包覆盖安装。
              </div>
            </template>

            <template v-else>
              <div class="update-section-label">更新内容</div>
              <div class="update-notes">
                <MarkdownNotes v-if="hasNotes" :source="updater.notes" />
                <div v-else class="update-notes-empty">本次更新包含功能改进与问题修复，建议更新到最新版本。</div>
              </div>
              <div class="update-tip">安装完成后应用会自动重启，本地数据不会丢失。</div>
            </template>
          </div>

          <div class="update-actions">
            <template v-if="downloading">
              <span class="update-wait">下载中，请稍候…</span>
            </template>
            <template v-else-if="failed">
              <button class="btn btn-ghost dialog-btn" type="button" @click="dismissPrompt()">关闭</button>
              <button class="btn btn-primary dialog-btn" type="button" @click="installUpdate()">重试</button>
            </template>
            <template v-else>
              <button class="btn btn-ghost dialog-btn" type="button" @click="dismissPrompt()">稍后</button>
              <button class="btn btn-primary dialog-btn" type="button" @click="installUpdate()">
                <svg fill="none" height="16" viewBox="0 0 24 24" width="16">
                  <path d="M12 4v11m0 0-4-4m4 4 4-4M5 19h14" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9" />
                </svg>
                下载并安装
              </button>
            </template>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
