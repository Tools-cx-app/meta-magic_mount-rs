<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { computed, onMounted, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { WearListItem, WearAlert } from "@hanhanawa/wear-m3e-vue";
import { API } from "../../../lib/api";
import type { SystemInfo } from "../../../lib/types";
import { configStore } from "../../../lib/stores/configStore";
import { watchInfo, statusErrors as errors } from "../status";
import ManagerRow from "../components/ManagerRow.vue";
import ManagerIcon from "../components/ManagerIcon.vue";
import WearPage from "../components/WearPage.vue";
import { type WearScreen } from "../navigation";

const props = defineProps<{
  screen: Extract<WearScreen, { route: "status" }>;
}>();
const { t } = useI18n();
const systemInfo = shallowRef<SystemInfo>();
onMounted(async () => {
  if (props.screen.section !== "system") return;
  try {
    systemInfo.value = await API.getSystemInfo();
  } catch {
    systemInfo.value = { kernel: "-", selinux: "-" };
  }
});
const rows = computed(
  () =>
    [
      {
        icon: "watch",
        label: t("wear.deviceModel"),
        value: watchInfo.device?.model || "-",
      },
      {
        icon: "memory",
        label: t("wear.kernelVersion"),
        value: systemInfo.value?.kernel ?? "…",
      },
      {
        icon: "android",
        label: t("status.androidLabel"),
        value: watchInfo.device?.android || "-",
      },
      {
        icon: "security",
        label: t("status.selinuxLabel"),
        value: systemInfo.value?.selinux ?? "…",
      },
      {
        icon: "storage",
        label: t("status.mountSource"),
        value: configStore.savedMountSource || "-",
      },
    ] as const,
);
</script>

<template>
  <WearPage :title="screen.title">
    <template v-if="screen.section === 'system'">
      <WearListItem v-for="row in rows" :key="row.icon" effect="surface">
        <ManagerRow
          class="mmrs-system-row"
          :icon="row.icon"
          :label="row.label"
          :detail="row.value"
        />
      </WearListItem>
    </template>
    <template v-else>
      <WearListItem v-for="error in errors" :key="error" effect="surface">
        <WearAlert tone="error">
          <template #icon><ManagerIcon name="error" /></template>
          {{ t(error) }}
        </WearAlert>
      </WearListItem>
    </template>
  </WearPage>
</template>
