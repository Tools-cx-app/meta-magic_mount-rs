<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed, ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import {
  WearListItem,
  WearSwitchButton,
  WearEdgeButton,
  WearText,
} from "@hanhanawa/wear-m3e-vue";
import { configStore } from "../../../lib/stores/configStore";
import { DEFAULT_CONFIG } from "../../../lib/constants";
import { uiStore } from "../../../lib/stores/uiStore";
import type { AppConfig } from "../../../lib/types";
import ManagerRow from "../components/ManagerRow.vue";
import WearPage from "../components/WearPage.vue";
import LoadFailurePage from "../components/LoadFailurePage.vue";
import { type PartitionField, useWearNavigation } from "../navigation";

const { t } = useI18n();
const navigation = useWearNavigation();
const busy = computed(() => configStore.loading || configStore.saving);
const language = computed(
  () =>
    uiStore.availableLanguages.find((item) => item.code === uiStore.lang)
      ?.display ?? uiStore.lang,
);
function update(patch: Partial<AppConfig>) {
  configStore.setConfig({ ...configStore.config, ...patch });
}
const fields = ["partitions", "extra_mount"] as const;
function title(field: PartitionField) {
  return t(field === "partitions" ? "config.partitions" : "config.extraMount");
}
function chooseLanguage() {
  navigation.open({
    route: "choice",
    title: t("common.language"),
    value: uiStore.lang,
    options: uiStore.availableLanguages.map((item) => ({
      value: item.code,
      label: item.display,
      select: () => {
        void uiStore.setLang(item.code);
      },
    })),
  });
}
const source = useTemplateRef<HTMLTextAreaElement>("source");
const sourceDraft = ref<string>();
function finishSource() {
  const mountsource = sourceDraft.value?.replace(/[\r\n]/g, "").trim();
  if (
    mountsource !== undefined &&
    mountsource !== configStore.config.mountsource
  )
    update({ mountsource });
  sourceDraft.value = undefined;
}
function sourceKey(event: KeyboardEvent) {
  if (event.isComposing) return;
  event.preventDefault();
  if (event.key === "Escape") sourceDraft.value = undefined;
  source.value?.blur();
}
async function save() {
  const ok = await configStore.saveConfig();
  uiStore.showToast(t(ok ? "config.saveSuccess" : "config.saveFailed"));
}
function reset() {
  navigation.open({
    route: "confirm",
    title: t("config.reset"),
    body: t("wear.resetConfirm"),
    confirmLabel: t("config.reset"),
    confirm: () => {
      configStore.setConfig(structuredClone(DEFAULT_CONFIG));
      uiStore.showToast(t("config.loadDefault"));
    },
  });
}
</script>

<template>
  <LoadFailurePage
    v-if="!configStore.hasLoaded"
    :title="t('tabs.config')"
    :reason="t('wear.configUnavailable')"
    :loading="configStore.loading"
    @retry="configStore.loadConfig"
  />
  <WearPage v-else class="mmrs-config-screen" :title="t('tabs.config')">
    <WearListItem :effect="sourceDraft === undefined ? 'surface' : 'none'">
      <ManagerRow
        class="mmrs-source"
        icon="storage"
        :label="t('status.mountSource')"
        @click="source?.focus()"
      >
        <template #detail>
          <textarea
            ref="source"
            :value="sourceDraft ?? configStore.config.mountsource"
            :aria-label="t('status.mountSource')"
            :disabled="busy"
            rows="1"
            placeholder="KSU"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            enterkeyhint="done"
            @focus="sourceDraft = configStore.config.mountsource"
            @input="sourceDraft = source?.value"
            @keydown.enter.esc="sourceKey"
            @blur="finishSource"
          />
        </template>
      </ManagerRow>
    </WearListItem>
    <WearListItem v-for="field in fields" :key="field" effect="surface">
      <ManagerRow
        icon="folder"
        actionable
        :disabled="busy"
        :label="title(field)"
        :detail="String(configStore.config[field].length)"
        @click="
          navigation.open({ route: 'partitions', field, title: title(field) })
        "
      />
    </WearListItem>
    <WearListItem effect="content">
      <WearSwitchButton
        :disabled="busy"
        :model-value="configStore.config.umount"
        @update:model-value="update({ umount: $event })"
      >
        {{ t("config.umountLabel") }}
        <template #detail>
          {{
            t(
              configStore.config.umount
                ? "config.umountOn"
                : "config.umountOff",
            )
          }}
        </template>
      </WearSwitchButton>
    </WearListItem>
    <WearListItem effect="surface">
      <ManagerRow
        icon="language"
        actionable
        :label="t('common.language')"
        :detail="language"
        @click="chooseLanguage"
      />
    </WearListItem>
    <WearListItem class="mmrs-supporting-text">
      <WearText role="bodySmall">{{ t("wear.applyHint") }}</WearText>
    </WearListItem>
    <WearListItem effect="surface">
      <ManagerRow
        icon="refresh"
        actionable
        :disabled="busy"
        :label="t('config.reload')"
        @click="configStore.loadConfig"
      />
    </WearListItem>
    <WearListItem effect="surface">
      <ManagerRow
        icon="reset"
        tone="primary"
        actionable
        :label="t('config.reset')"
        :disabled="busy"
        @click="reset"
      />
    </WearListItem>
    <template #edge>
      <WearEdgeButton
        :disabled="busy"
        :aria-label="t(configStore.saving ? 'common.saving' : 'config.save')"
        @click="save"
      >
        {{ t(configStore.saving ? "common.saving" : "config.save") }}
      </WearEdgeButton>
    </template>
  </WearPage>
</template>
