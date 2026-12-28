<script setup lang="ts">
import { computed } from "vue";

interface Segment {
  text: string;
  bold?: boolean;
  code?: boolean;
}

type Block =
  | { type: "heading"; segments: Segment[] }
  | { type: "paragraph"; segments: Segment[] }
  | { type: "list"; items: Segment[][] };

const props = defineProps<{ source: string }>();

function parseInline(raw: string): Segment[] {
  const out: Segment[] = [];
  const re = /\*\*(.+?)\*\*|`([^`]+)`/g;
  let last = 0;
  let m: RegExpExecArray | null;
  while ((m = re.exec(raw))) {
    if (m.index > last) out.push({ text: raw.slice(last, m.index) });
    if (m[1] !== undefined) out.push({ text: m[1], bold: true });
    else out.push({ text: m[2], code: true });
    last = re.lastIndex;
  }
  if (last < raw.length) out.push({ text: raw.slice(last) });
  return out.length ? out : [{ text: raw }];
}

const blocks = computed<Block[]>(() => {
  const lines = (props.source || "").replace(/\r\n/g, "\n").split("\n");
  const result: Block[] = [];
  let para: string[] = [];
  let list: Segment[][] = [];

  const flushPara = () => {
    if (para.length) {
      result.push({ type: "paragraph", segments: parseInline(para.join(" ")) });
      para = [];
    }
  };
  const flushList = () => {
    if (list.length) {
      result.push({ type: "list", items: list });
      list = [];
    }
  };

  for (const line of lines) {
    const t = line.trim();
    if (!t) {
      flushPara();
      flushList();
      continue;
    }
    const heading = t.match(/^#{1,6}\s+(.*)$/);
    if (heading) {
      flushPara();
      flushList();
      result.push({ type: "heading", segments: parseInline(heading[1]) });
      continue;
    }
    const bracketHeading = t.match(/^【(.+)】$/);
    if (bracketHeading) {
      flushPara();
      flushList();
      result.push({ type: "heading", segments: parseInline(bracketHeading[1]) });
      continue;
    }
    const item = t.match(/^(?:[-*]|•|·)\s*(.*)$/);
    if (item && item[1].trim()) {
      flushPara();
      list.push(parseInline(item[1].trim()));
      continue;
    }
    flushList();
    para.push(t);
  }
  flushPara();
  flushList();
  return result;
});
</script>

<template>
  <div class="notes-doc">
    <template v-for="(b, i) in blocks" :key="i">
      <h4 v-if="b.type === 'heading'" class="notes-heading">
        <span
          v-for="(s, k) in b.segments"
          :key="k"
          :class="{ 'notes-bold': s.bold, 'notes-code': s.code }"
        >{{ s.text }}</span>
      </h4>
      <ul v-else-if="b.type === 'list'" class="notes-list">
        <li v-for="(item, j) in b.items" :key="j">
          <span
            v-for="(s, k) in item"
            :key="k"
            :class="{ 'notes-bold': s.bold, 'notes-code': s.code }"
          >{{ s.text }}</span>
        </li>
      </ul>
      <p v-else class="notes-para">
        <span
          v-for="(s, k) in b.segments"
          :key="k"
          :class="{ 'notes-bold': s.bold, 'notes-code': s.code }"
        >{{ s.text }}</span>
      </p>
    </template>
  </div>
</template>
