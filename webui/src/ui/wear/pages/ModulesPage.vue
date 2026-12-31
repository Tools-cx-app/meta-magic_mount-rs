<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  WearListItem,
  WearAlert,
  WearText,
  WearCard,
  WearFilledTonalIconButton,
  WearPullToRefresh,
  WearButton,
} from "@hanhanawa/wear-m3e-vue";
import { moduleStore } from "../../../lib/stores/moduleStore";
import { allModules, filteredModules } from "../modules";
import type { Module } from "../../../lib/types";
import ManagerRow from "../components/ManagerRow.vue";
import ManagerIcon from "../components/ManagerIcon.vue";
import ModuleIdentity from "../components/ModuleIdentity.vue";
import WearPage from "../components/WearPage.vue";
import LoadFailurePage from "../components/LoadFailurePage.vue";
import {
  useWearNavigation,
  type ModuleSearch,
  type WearScreen,
} from "../navigation";

const props = defineProps<{
  screen?: Extract<WearScreen, { route: "search-results" }>;
}>();
const { t } = useI18n();
const navigation = useWearNavigation();
const search =
  props.screen?.search ??
  reactive<ModuleSearch>({ query: "", filters: { mode: "all" } });
const title = computed(() =>
  t(props.screen ? "wear.searchModules" : "tabs.modules"),
);
const refreshing = ref(false);
const loading = computed(() => moduleStore.loading);
const filtered = computed(() => filteredModules(search));
const filterLabel = computed(() =>
  search.filters.mode === "all"
    ? t("modules.filterAll")
    : t(search.filters.mode === "mounted" ? "wear.mounted" : "wear.notMounted"),
);
const moduleKey = (module: Module) => module.id;
function open(module: Module) {
  navigation.open({
    route: "module",
    title: module.name || module.id,
    moduleId: module.id,
  });
}
function editSearch() {
  navigation.open({
    route: "search",
    title: t("wear.searchModules"),
    search,
  });
}
async function refresh() {
  try {
    await moduleStore.loadModules();
  } finally {
    refreshing.value = false;
  }
}
</script>

<template>
  <LoadFailurePage
    v-if="moduleStore.loadError && !moduleStore.hasLoaded"
    :title="title"
    :reason="t('wear.modulesUnavailable')"
    :loading="loading"
    @retry="refresh"
  />
  <WearPullToRefresh
    v-else
    v-model="refreshing"
    :label="t('status.refresh')"
    :loading-label="t('modules.scanning')"
    :disabled="loading"
    @refresh="refresh"
  >
    <WearPage
      :title="title"
      :loading="loading && !moduleStore.hasLoaded"
      :loading-label="t('modules.scanning')"
      :items="filtered"
      :item-key="moduleKey"
    >
      <template #before-items>
        <WearListItem v-if="screen" effect="surface">
          <ManagerRow
            icon="search"
            actionable
            class="mmrs-search-action"
            :label="search.query"
            @click="editSearch"
          />
        </WearListItem>
        <WearListItem v-else effect="surface">
          <div class="mmrs-search-form mmrs-module-tools">
            <WearButton
              variant="tonal"
              :aria-label="
                [t('modules.filterLabel'), filterLabel, filtered.length].join(
                  ' ',
                )
              "
              @click="
                navigation.open({
                  route: 'filters',
                  title: t('wear.searchAdvanced'),
                  search,
                })
              "
            >
              <span class="mmrs-module-filter-label">
                <span>{{ filterLabel }} ({{ filtered.length }})</span>
                <svg viewBox="0 0 8 12" aria-hidden="true" focusable="false">
                  <path d="M0 0 8 6 0 12Z" />
                </svg>
              </span>
            </WearButton>
            <WearFilledTonalIconButton
              :aria-label="t('wear.searchModules')"
              @click="editSearch"
            >
              <template #icon><ManagerIcon name="search" /></template>
            </WearFilledTonalIconButton>
          </div>
        </WearListItem>
        <WearListItem v-if="moduleStore.loadError" effect="surface">
          <WearAlert tone="error">{{ t("modules.scanError") }}</WearAlert>
        </WearListItem>
      </template>
      <template #item="{ item: module }">
        <WearCard
          class="mmrs-module-card"
          actionable
          :data-mounted="module.is_mounted"
          @click="open(module)"
        >
          <ModuleIdentity :module="module" />
        </WearCard>
      </template>
      <WearListItem
        v-if="!loading && !moduleStore.loadError && !filtered.length"
      >
        <div class="mmrs-search-empty">
          <ManagerIcon :name="screen ? 'searchOff' : 'module'" />
          <WearText role="titleMedium">
            {{ t(allModules.length ? "modules.emptyState" : "modules.empty") }}
          </WearText>
        </div>
      </WearListItem>
    </WearPage>
  </WearPullToRefresh>
</template>

<style scoped>
.mmrs-module-filter-label {
  display: flex;
  align-items: center;
  gap: calc(6 * var(--wear-unit));
}

.mmrs-module-filter-label > svg {
  flex: none;
  inline-size: calc(8 * var(--wear-unit));
  block-size: calc(12 * var(--wear-unit));
  margin-inline-start: auto;
  fill: currentColor;
}
</style>
