<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  WearListItem,
  WearFilledTonalIconButton,
  WearText,
  WearAlert,
} from "@hanhanawa/wear-m3e-vue";
import { configStore } from "../../../lib/stores/configStore";
import { isValidExtraMount } from "../../../lib/extraMount";
import ManagerIcon from "../components/ManagerIcon.vue";
import ManagerRow from "../components/ManagerRow.vue";
import WearPage from "../components/WearPage.vue";
import { useWearNavigation, type WearScreen } from "../navigation";

const props = defineProps<{
  screen: Extract<WearScreen, { route: "partitions" }>;
}>();
const { t } = useI18n();
const navigation = useWearNavigation();
const field = props.screen.field;
const extra = field === "extra_mount";
const names = computed(() => configStore.config[field]);
const input = ref("");
const error = ref("");

function update(values: string[]) {
  configStore.setConfig({ ...configStore.config, [field]: values });
  error.value = "";
}

function add() {
  const name = input.value.trim();
  if (!name || (extra && !isValidExtraMount(name))) {
    error.value = t(extra ? "config.extraMountInvalid" : "wear.fieldRequired");
    return;
  }
  if (names.value.includes(name)) {
    error.value = t("wear.duplicate");
    return;
  }
  update([...names.value, name]);
  input.value = "";
}

function remove(name: string, index: number) {
  navigation.open({
    route: "confirm",
    title: t("wear.remove"),
    body: name,
    tone: "error",
    confirmLabel: t("wear.remove"),
    confirm: () => {
      if (names.value[index] === name)
        update(names.value.filter((_, i) => i !== index));
    },
  });
}
</script>

<template>
  <WearPage :title="screen.title">
    <WearListItem effect="none">
      <form class="mmrs-search-form" @submit.prevent="add">
        <input
          v-model="input"
          class="mmrs-wear-input"
          :aria-label="screen.title"
          :placeholder="extra ? 'my_product' : 'product'"
          :aria-invalid="!!error"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          enterkeyhint="done"
          @input="error = ''"
        />
        <WearFilledTonalIconButton type="submit" :aria-label="t('wear.add')">
          <template #icon><ManagerIcon name="add" /></template>
        </WearFilledTonalIconButton>
      </form>
    </WearListItem>
    <WearListItem v-if="error" effect="surface">
      <WearAlert tone="error" role="alert">{{ error }}</WearAlert>
    </WearListItem>
    <WearListItem
      v-for="(name, index) in names"
      :key="name + ':' + index"
      effect="surface"
    >
      <ManagerRow
        actionable
        icon="delete"
        :label="name"
        :aria-label="t('wear.remove') + ' ' + name"
        @click="remove(name, index)"
      />
    </WearListItem>
    <WearListItem class="mmrs-supporting-text">
      <WearText role="bodySmall">
        {{ t(extra ? "config.extraMountDesc" : "config.partitionsDesc") }}
      </WearText>
    </WearListItem>
  </WearPage>
</template>
