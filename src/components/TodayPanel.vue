<script setup lang="ts">
import { message } from "../appDialog";
import { api } from "../api";
import { reload, todayItems } from "../store";
import { errText } from "../utils";

async function onCloseIssue(id: number) {
  try {
    await api.closeIssue(id);
    await reload();
  } catch (e) {
    await message(`操作失败：${errText(e)}`, { title: "标记销号", kind: "error" });
  }
}

async function onCloseProject(id: number) {
  try {
    await api.closeProject(id);
    await reload();
  } catch (e) {
    await message(`操作失败：${errText(e)}`, { title: "标记完成", kind: "error" });
  }
}
</script>

<template>
  <section class="today">
    <div class="today-head">
      <h2>
        <svg aria-hidden="true" fill="none" height="18" viewBox="0 0 24 24" width="18">
          <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.8" />
          <path
            d="M12 7v5l3 3"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-width="1.8"
          />
        </svg>
        今天要处理
      </h2>
      <span class="count-badge" :class="{ zero: todayItems.length === 0 }">
        {{ todayItems.length }}
      </span>
    </div>
    <div class="today-list">
      <div v-if="todayItems.length === 0" class="empty">
        <div class="empty-title">暂无待处理事项</div>
        <div class="empty-hint">逾期或临期的问题/项目会自动出现在这里</div>
      </div>
      <div
        v-for="it in todayItems"
        :key="it.type + '-' + it.id"
        class="today-item"
        :class="{ 'today-overdue': it.tag === 'overdue' }"
      >
        <div class="today-main">
          <span
            class="today-type"
            :class="it.type === 'issue' ? 'today-type-issue' : 'today-type-project'"
          >{{ it.type === "issue" ? "整改问题" : "审计项目" }}</span>
          <span class="today-title">{{ it.title }}</span>
          <span class="today-sub">{{ it.sub }}</span>
        </div>
        <div class="today-side">
          <span class="pill" :class="it.tag === 'overdue' ? 'pill-red' : 'pill-amber'">
            {{ it.tag === "overdue" ? `逾期 ${-it.days} 天` : `${it.days} 天后到期` }}
          </span>
          <button
            v-if="it.type === 'issue'"
            class="btn btn-primary btn-sm"
            @click="onCloseIssue(it.id)"
          >
            标记销号
          </button>
          <button v-else class="btn btn-primary btn-sm" @click="onCloseProject(it.id)">
            标记完成
          </button>
        </div>
      </div>
    </div>
  </section>
</template>
