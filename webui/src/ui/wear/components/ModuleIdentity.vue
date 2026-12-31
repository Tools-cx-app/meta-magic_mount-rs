<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Module } from "../../../lib/types";

defineProps<{ module: Module; detail?: boolean }>();
const { t } = useI18n();
</script>

<template>
  <div class="mmrs-identity">
    <div class="mmrs-identity-title">
      <strong>{{ module.name || module.id }}</strong>
      <span
        class="mmrs-badge"
        :data-mode="module.is_mounted ? 'magic' : 'ignore'"
      >
        {{
          t(
            module.is_mounted
              ? "modules.modes.short.magic"
              : "modules.modes.short.ignore",
          )
        }}
      </span>
    </div>
    <div v-if="detail" class="mmrs-metadata">
      <code>{{ module.id }}</code>
    </div>
    <div class="mmrs-metadata">
      {{ module.version || "-" }} ·
      <span class="mmrs-mount-state">
        {{ t(module.is_mounted ? "wear.mounted" : "wear.notMounted") }}
      </span>
    </div>
  </div>
</template>
