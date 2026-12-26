<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { managerIcons, type ManagerIconName } from "../icons";
defineProps<{ name: ManagerIconName }>();
</script>
<template>
  <svg class="mmrs-manager-icon" viewBox="0 0 24 24" aria-hidden="true">
    <path :d="managerIcons[name]" />
  </svg>
</template>
