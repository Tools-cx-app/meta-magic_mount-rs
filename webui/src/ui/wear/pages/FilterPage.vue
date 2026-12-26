<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import {
  WearListItem,
  WearRadioGroup,
  WearRadioButton,
} from "@hanhanawa/wear-m3e-vue";
import ManagerIcon from "../components/ManagerIcon.vue";
import type { ManagerIconName } from "../icons";
import WearPage from "../components/WearPage.vue";
import { type ModuleSearch, type WearScreen } from "../navigation";

const props = defineProps<{
  screen: Extract<WearScreen, { route: "filters" }>;
}>();
const { t } = useI18n();
const filters = props.screen.search.filters;
const options = computed<
  {
    value: ModuleSearch["filters"]["mode"];
    label: string;
    icon: ManagerIconName;
  }[]
>(() => [
  { value: "all", label: t("modules.filterAll"), icon: "module" },
  { value: "mounted", label: t("wear.mounted"), icon: "status" },
  { value: "notMounted", label: t("wear.notMounted"), icon: "close" },
]);
</script>

<template>
  <WearRadioGroup
    class="mmrs-wear-fill"
    :label="t('modules.filterLabel')"
    :model-value="screen.search.filters.mode"
  >
    <WearPage :title="screen.title">
      <WearListItem
        v-for="option in options"
        :key="option.value"
        effect="content"
      >
        <WearRadioButton
          :value="option.value"
          @change="filters.mode = option.value"
        >
          <template #icon><ManagerIcon :name="option.icon" /></template>
          {{ option.label }}
        </WearRadioButton>
      </WearListItem>
    </WearPage>
  </WearRadioGroup>
</template>
