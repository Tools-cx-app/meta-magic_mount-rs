<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { ref } from "vue";
import {
  WearRadioGroup,
  WearRadioButton,
  WearListItem,
} from "@hanhanawa/wear-m3e-vue";
import WearPage from "../components/WearPage.vue";
import { useWearNavigation, type WearScreen } from "../navigation";

const props = defineProps<{
  screen: Extract<WearScreen, { route: "choice" }>;
}>();
const selected = ref<string | number | undefined>(props.screen.value);
const navigation = useWearNavigation();
function choose(value: string | number | undefined) {
  const option = props.screen.options.find((option) => option.value === value);
  if (!option) return;
  option.select();
  selected.value = option.value;
  navigation.rememberFormValue(option.value);
  navigation.back();
}
</script>

<template>
  <WearRadioGroup
    class="mmrs-wear-fill"
    :label="screen.title"
    :model-value="selected"
    @update:model-value="choose"
  >
    <WearPage :title="screen.title">
      <WearListItem
        v-for="option in screen.options"
        :key="option.value"
        effect="content"
      >
        <WearRadioButton :value="option.value">
          {{ option.label }}
        </WearRadioButton>
      </WearListItem>
    </WearPage>
  </WearRadioGroup>
</template>
