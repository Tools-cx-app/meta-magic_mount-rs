<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  WearCard,
  WearEdgeButton,
  WearListItem,
  WearListSubHeader,
} from "@hanhanawa/wear-m3e-vue";
import { sysStore } from "../../../lib/stores/sysStore";
import { moduleStore } from "../../../lib/stores/moduleStore";
import { configStore } from "../../../lib/stores/configStore";
import { loadWatchInfo, watchInfo, statusErrors as errors } from "../status";
import { moduleGroups } from "../modules";
import ManagerRow from "../components/ManagerRow.vue";
import ManagerIcon from "../components/ManagerIcon.vue";
import WearPage from "../components/WearPage.vue";
import LoadFailurePage from "../components/LoadFailurePage.vue";
import { useWearNavigation } from "../navigation";

const { t } = useI18n();
const navigation = useWearNavigation();
const refreshing = ref(false);
const loading = computed(
  () => refreshing.value || moduleStore.loading || configStore.loading,
);
const mounted = computed(() => moduleGroups.value.mounted.length);
const status = computed(() => {
  if (errors.value.length) return "abnormal";
  return moduleStore.hasLoaded && configStore.hasLoaded ? "working" : "loading";
});
const statistics = computed(() => [
  { mode: "magic", label: t("modules.modes.magic"), count: mounted.value },
  {
    mode: "ignore",
    label: t("wear.notMounted"),
    count: moduleGroups.value.notMounted.length,
  },
]);
async function refresh() {
  if (refreshing.value) return;
  refreshing.value = true;
  try {
    await Promise.all([
      loadWatchInfo(),
      moduleStore.loadModules(),
      configStore.hasLoaded ? undefined : configStore.loadConfig(),
    ]);
  } finally {
    refreshing.value = false;
  }
}
function reboot() {
  navigation.open({
    route: "confirm",
    title: t("common.rebootTitle"),
    body: t("common.rebootConfirm"),
    confirmLabel: t("common.reboot"),
    confirm: () => {
      void sysStore.rebootDevice();
    },
  });
}
onMounted(refresh);
</script>

<template>
  <LoadFailurePage
    v-if="
      watchInfo.loadError &&
      moduleStore.loadError &&
      !moduleStore.hasLoaded &&
      !configStore.hasLoaded
    "
    :title="t('common.appName')"
    :reason="t('wear.statusUnavailable')"
    :loading="loading"
    @retry="refresh"
  />
  <WearPage v-else class="mmrs-status-screen" :title="t('common.appName')">
    <WearListItem class="mmrs-status-summary" effect="surface">
      <WearCard
        class="mmrs-wear-hero"
        :data-status="status"
        :actionable="errors.length > 0"
        @click="
          errors.length &&
          navigation.open({
            route: 'status',
            section: 'errors',
            title: t('wear.statusErrors'),
          })
        "
      >
        <div class="mmrs-health-row">
          <span class="mmrs-badge mmrs-health">
            <ManagerIcon v-if="status === 'abnormal'" name="error" />
            {{
              t(
                status === "working"
                  ? "wear.snapshot"
                  : status === "abnormal"
                    ? "wear.abnormal"
                    : "wear.loading",
              )
            }}
          </span>
        </div>
        <strong class="mmrs-hero-backend">
          {{ t("modules.modes.magic") }}
        </strong>
        <span class="mmrs-hero-version">{{ watchInfo.version ?? "…" }}</span>
      </WearCard>
    </WearListItem>
    <WearListItem class="mmrs-status-summary">
      <div class="mmrs-metrics-grid">
        <WearCard class="mmrs-metric-card">
          <span class="mmrs-card-pair">
            <span>{{ t("wear.mountedModules") }}</span>
            <strong>
              {{
                moduleStore.hasLoaded
                  ? mounted
                  : moduleStore.loadError
                    ? "-"
                    : "…"
              }}
            </strong>
          </span>
        </WearCard>
        <WearCard class="mmrs-metric-card">
          <span class="mmrs-card-pair">
            <span>{{ t("wear.mountSource") }}</span>
            <strong>
              {{
                configStore.savedMountSource ||
                (configStore.loading ? "…" : "-")
              }}
            </strong>
          </span>
        </WearCard>
      </div>
    </WearListItem>
    <WearListItem v-if="moduleStore.hasLoaded">
      <WearListSubHeader>{{ t("status.moduleTitle") }}</WearListSubHeader>
    </WearListItem>
    <WearListItem v-if="moduleStore.hasLoaded" effect="surface">
      <WearCard class="mmrs-stats-card">
        <div class="mmrs-distribution" aria-hidden="true">
          <span
            v-for="row in statistics"
            :key="row.mode"
            :data-mode="row.mode"
            :style="{
              flexGrow: row.count,
              display: row.count ? undefined : 'none',
            }"
          />
        </div>
        <div v-for="row in statistics" :key="row.mode" class="mmrs-stat-row">
          <div class="mmrs-card-pair">
            <span>{{ row.label }}</span>
            <strong>{{ row.count }}</strong>
          </div>
        </div>
      </WearCard>
    </WearListItem>
    <WearListItem effect="surface">
      <ManagerRow
        icon="info"
        :aria-label="t('status.sysInfoTitle')"
        :detail="watchInfo.device?.model ?? (watchInfo.loadError ? '-' : '…')"
        actionable
        :label="t('status.sysInfoTitle')"
        @click="
          navigation.open({
            route: 'status',
            section: 'system',
            title: t('status.sysInfoTitle'),
          })
        "
      />
    </WearListItem>
    <WearListItem effect="surface">
      <ManagerRow
        icon="power"
        tone="primary"
        actionable
        :label="t('common.reboot')"
        @click="reboot"
      />
    </WearListItem>
    <template #edge>
      <WearEdgeButton
        :disabled="loading"
        :aria-label="t('status.refresh')"
        @click="refresh"
      >
        {{ t("status.refresh") }}
      </WearEdgeButton>
    </template>
  </WearPage>
</template>
