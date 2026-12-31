<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed, defineAsyncComponent } from "vue";
import { uiStore } from "./lib/stores/uiStore";
import { isRunningInWearOS } from "./lib/wearLayout";

const onWatch = isRunningInWearOS();
const WearApp = defineAsyncComponent(() => import("./ui/wear/WearLayout.vue"));
const MiuixApp = defineAsyncComponent(() => import("./ui/miuix/App.vue"));
const Md3App = defineAsyncComponent(() => import("./ui/md3/App.vue"));
const CurrentApp = computed(() =>
  uiStore.uiStyle === "md3" ? Md3App : MiuixApp,
);
</script>

<template>
  <WearApp v-if="onWatch" />
  <template v-else>
    <Teleport to="head">
      <link
        rel="stylesheet"
        href="https://mui.kernelsu.org/internal/insets.css"
      />
    </Teleport>
    <component :is="CurrentApp" />
  </template>
</template>
