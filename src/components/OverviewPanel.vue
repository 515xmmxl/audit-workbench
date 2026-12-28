<script setup lang="ts">
import { computed } from "vue";
import { issueStats, planStats, projectStats } from "../store";
import TodayPanel from "./TodayPanel.vue";

const CIRC = 2 * Math.PI * 50;

const ringOffset = computed(() => (CIRC * (1 - issueStats.value.rate / 100)).toFixed(2));
const ringColor = computed(() =>
  issueStats.value.rate >= 80 ? "#1e8e3e" : issueStats.value.rate >= 40 ? "#f0a35e" : "#d93025",
);

const planRate = computed(() => {
  const pl = planStats.value;
  return pl.total ? Math.round((pl.done / pl.total) * 100) : 0;
});
const planRingOffset = computed(() => (CIRC * (1 - planRate.value / 100)).toFixed(2));
const planRingColor = computed(() =>
  planRate.value >= 80 ? "#1e8e3e" : planRate.value >= 40 ? "#f0a35e" : "#d93025",
);

const projPalette = ["#2e6da4", "#6c8ec7", "#f0a35e", "#6b4f9c", "#1e8e3e", "#9aa3b2"];
const catPalette = ["#2e6da4", "#6c8ec7", "#f0a35e", "#6b4f9c", "#9aa3b2"];

const projBars = computed(() => {
  const { sc, total } = projectStats.value;
  return Object.keys(sc).map((k, i) => ({
    label: k,
    val: sc[k],
    pct: total ? Math.round((sc[k] / total) * 100) : 0,
    color: projPalette[i % projPalette.length],
  }));
});

const catBars = computed(() => {
  const { cat, total } = issueStats.value;
  return Object.keys(cat).map((k, i) => ({
    label: k,
    val: cat[k],
    pct: total ? Math.round((cat[k] / total) * 100) : 0,
    color: catPalette[i % catPalette.length],
  }));
});
</script>

<template>
  <div>
    <div class="stat-strip">
      <div class="stat-box">
        <div class="num blue">{{ projectStats.total }}</div>
        <div class="lbl">审计项目总数</div>
      </div>
      <div class="stat-box">
        <div class="num amber">{{ projectStats.sc["进行中"] || 0 }}</div>
        <div class="lbl">进行中项目</div>
      </div>
      <div class="stat-box">
        <div class="num">{{ issueStats.total }}</div>
        <div class="lbl">问题总数</div>
      </div>
      <div class="stat-box">
        <div class="num red">{{ issueStats.overdue }}</div>
        <div class="lbl">逾期未销号</div>
      </div>
    </div>

    <TodayPanel />

    <div class="grid-2">
      <div class="card">
        <div class="sec-title">整改率</div>
        <div class="ring-wrap">
          <svg aria-hidden="true" height="120" viewBox="0 0 120 120" width="120">
            <circle cx="60" cy="60" fill="none" r="50" stroke="#eef1f5" stroke-width="13" />
            <circle
              cx="60"
              cy="60"
              fill="none"
              r="50"
              :stroke="ringColor"
              :stroke-dasharray="CIRC.toFixed(2)"
              :stroke-dashoffset="ringOffset"
              stroke-linecap="round"
              stroke-width="13"
              transform="rotate(-90 60 60)"
            />
            <text
              fill="#1f2937"
              font-size="24"
              font-weight="700"
              text-anchor="middle"
              x="60"
              y="64"
            >
              {{ issueStats.rate }}%
            </text>
          </svg>
          <div>
            <div class="num green" style="font-size: 30px">{{ issueStats.rate }}%</div>
            <div style="color: var(--text-sub); font-size: 13px">已销号 / 全部问题</div>
          </div>
        </div>
      </div>

      <div class="card">
        <div class="sec-title">计划完成率</div>
        <div class="ring-wrap">
          <svg aria-hidden="true" height="120" viewBox="0 0 120 120" width="120">
            <circle cx="60" cy="60" fill="none" r="50" stroke="#eef1f5" stroke-width="13" />
            <circle
              cx="60"
              cy="60"
              fill="none"
              r="50"
              :stroke="planRingColor"
              :stroke-dasharray="CIRC.toFixed(2)"
              :stroke-dashoffset="planRingOffset"
              stroke-linecap="round"
              stroke-width="13"
              transform="rotate(-90 60 60)"
            />
            <text
              fill="#1f2937"
              font-size="24"
              font-weight="700"
              text-anchor="middle"
              x="60"
              y="64"
            >
              {{ planRate }}%
            </text>
          </svg>
          <div>
            <div class="num blue" style="font-size: 30px">{{ planRate }}%</div>
            <div style="color: var(--text-sub); font-size: 13px">已完成 / 全部计划</div>
            <div style="color: var(--text-sub); font-size: 12px; margin-top: 4px">
              集团级 {{ planStats.doneGroup }}/{{ planStats.group }} · 公司级
              {{ planStats.doneCompany }}/{{ planStats.company }}
            </div>
          </div>
        </div>
      </div>

      <div class="card">
        <div class="sec-title">项目进度分布</div>
        <div v-if="projBars.length === 0" class="empty-hint" style="text-align: center; padding: 12px 0">
          暂无数据
        </div>
        <div v-for="b in projBars" :key="b.label" class="bar-row">
          <span class="bar-label" :title="b.label">{{ b.label }}</span>
          <div class="bar-track">
            <div class="bar-fill" :style="{ width: b.pct + '%', background: b.color }"></div>
          </div>
          <span class="bar-val">{{ b.val }}</span>
        </div>
      </div>

      <div class="card">
        <div class="sec-title">问题分类分布</div>
        <div v-if="catBars.length === 0" class="empty-hint" style="text-align: center; padding: 12px 0">
          暂无数据
        </div>
        <div v-for="b in catBars" :key="b.label" class="bar-row">
          <span class="bar-label" :title="b.label">{{ b.label }}</span>
          <div class="bar-track">
            <div class="bar-fill" :style="{ width: b.pct + '%', background: b.color }"></div>
          </div>
          <span class="bar-val">{{ b.val }}</span>
        </div>
      </div>

      <div class="card quick-start">
        <div class="sec-title">快速上手</div>
        <div class="rec-note" style="font-size: 13.5px; line-height: 1.8">
          1. 在「审计项目」里登记项目与节点，进度一目了然<br />
          2. 在「问题整改」里录入审计发现问题，盯整改期限、一键销号<br />
          3. 在「审计计划」里分「集团级 / 公司级」登记年度审计计划<br />
          4. 到期/逾期的事项会自动顶到上方「今天要处理」<br />
          5. 各模块工具栏的「导入 Excel / 导出 Excel」可批量交换数据，模板在导入弹窗内下载
        </div>
      </div>
    </div>
  </div>
</template>
