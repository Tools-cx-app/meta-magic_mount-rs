<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { useI18n } from "vue-i18n";
import {
  WearListItem,
  WearText,
  WearEdgeButton,
} from "@hanhanawa/wear-m3e-vue";
import WearPage from "./WearPage.vue";
import ManagerIcon from "./ManagerIcon.vue";

defineProps<{
  title: string;
  reason: string;
  detail?: string;
  loading?: boolean;
}>();
defineEmits<{ retry: [] }>();
const { t } = useI18n();
</script>

<template>
  <WearPage :title="title" :loading="loading" hide-heading>
    <WearListItem effect="none">
      <div class="mmrs-load-failure-content" role="alert">
        <ManagerIcon class="mmrs-load-failure-icon" name="warning" />
        <WearText as="h1" class="mmrs-load-failure-title" role="titleMedium">
          {{ t("wear.loadFailed") }}
        </WearText>
        <WearText role="bodyMedium">{{ reason }}</WearText>
        <WearText
          v-if="detail"
          class="mmrs-load-failure-detail"
          role="bodySmall"
        >
          {{ detail }}
        </WearText>
      </div>
    </WearListItem>
    <template #edge>
      <WearEdgeButton
        :disabled="loading"
        :aria-label="t('wear.retry')"
        @click="$emit('retry')"
      >
        <template #icon><ManagerIcon name="refresh" /></template>
      </WearEdgeButton>
    </template>
  </WearPage>
</template>
