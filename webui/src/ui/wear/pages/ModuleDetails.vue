<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { WearListSubHeader, WearText } from "@hanhanawa/wear-m3e-vue";
import { allModules } from "../modules";
import ManagerRow from "../components/ManagerRow.vue";
import ModuleIdentity from "../components/ModuleIdentity.vue";
import WearPage from "../components/WearPage.vue";
import type { WearScreen } from "../navigation";

const props = defineProps<{
  screen: Extract<WearScreen, { route: "module" }>;
}>();
const { t } = useI18n();
const module = computed(() =>
  allModules.value.find((item) => item.id === props.screen.moduleId),
);
// Give metadata and rules their own rows so each one scales at the round screen edge.
type DetailRow =
  | "identity"
  | "information"
  | "author"
  | "description"
  | "rules"
  | [path: string, mode: string];
const rows = computed<DetailRow[]>(() => {
  if (!module.value) return [];
  const metadata: DetailRow[] = ["identity", "information", "author"];
  if (module.value.description) metadata.push("description");
  const rules = Object.entries(module.value.paths ?? {});
  if (!rules.length) return metadata;
  return [...metadata, "rules", ...rules];
});
const rowKey = (row: DetailRow) =>
  typeof row === "string" ? row : "path:" + row[0];
</script>

<template>
  <WearPage
    class="mmrs-module-details"
    :title="screen.title"
    hide-heading
    :items="rows"
    :item-key="rowKey"
  >
    <template #item="{ item }">
      <template v-if="module">
        <div
          v-if="item === 'identity'"
          class="mmrs-panel"
          role="heading"
          aria-level="1"
          :aria-label="screen.title"
        >
          <ModuleIdentity :module="module" detail />
        </div>
        <WearListSubHeader v-else-if="item === 'information'">
          {{ t("wear.moduleInformation") }}
        </WearListSubHeader>
        <ManagerRow
          v-else-if="item === 'author'"
          icon="people"
          :label="t('modules.authorLabel')"
          :detail="module.author || t('modules.unknownLabel')"
        />
        <ManagerRow
          v-else-if="item === 'description'"
          icon="info"
          :label="t('modules.descriptionLabel')"
          :detail="module.description"
        />
        <WearListSubHeader v-else-if="item === 'rules'">
          {{ t("wear.rulesTitle") }}
        </WearListSubHeader>
        <ManagerRow v-else icon="file" :label="item[0]" :detail="item[1]" />
      </template>
    </template>
    <WearText v-if="!module">{{ t("modules.empty") }}</WearText>
  </WearPage>
</template>
