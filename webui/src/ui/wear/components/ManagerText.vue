<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from "vue";

defineProps<{ text: string }>();
const box = useTemplateRef<HTMLElement>("box");
const content = useTemplateRef<HTMLElement>("content");
const distance = ref(0);

// Contributor bios use a single line. Observe the actual text, including font changes.
const observer = new ResizeObserver(() => {
  if (!content.value || !box.value) return;
  distance.value = Math.max(
    0,
    content.value.offsetWidth - box.value.clientWidth,
  );
});
onMounted(() => {
  if (box.value && content.value) {
    observer.observe(box.value);
    observer.observe(content.value);
  }
});
onBeforeUnmount(() => observer.disconnect());
</script>
<template>
  <span
    ref="box"
    class="mmrs-manager-text"
    :data-scrolling="distance > 1"
    :style="{
      '--mmrs-text-travel': `${distance}px`,
      '--mmrs-text-duration': `${Math.max(3, distance / 30)}s`,
    }"
  >
    <span ref="content" class="mmrs-manager-text-content">{{ text }}</span>
  </span>
</template>
