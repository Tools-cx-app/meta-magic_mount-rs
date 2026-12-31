/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import { computed, reactive } from "vue";
import { API } from "../../lib/api";
import type { DeviceInfo } from "../../lib/types";
import { configStore } from "../../lib/stores/configStore";
import { moduleStore } from "../../lib/stores/moduleStore";

export const watchInfo = reactive<{
  device?: DeviceInfo;
  version?: string;
  loadError: boolean;
}>({ loadError: false });

// Device identity and the binary version stay stable during a Wear UI session.
// Publish each result immediately and retry only missing data on refresh.
export async function loadWatchInfo() {
  const tasks: Promise<void>[] = [];
  if (!watchInfo.device) {
    tasks.push(
      API.getDeviceStatus().then((device) => {
        watchInfo.device = device;
      }),
    );
  }
  if (!watchInfo.version || watchInfo.version === "Unknown") {
    tasks.push(
      API.getVersion().then((version) => {
        watchInfo.version = version;
      }),
    );
  }
  const results = await Promise.allSettled(tasks);
  watchInfo.loadError = results.some((result) => result.status === "rejected");
}

export const statusErrors = computed(() => [
  ...(watchInfo.loadError ? ["status.loadError"] : []),
  ...(moduleStore.loadError ? ["modules.scanError"] : []),
  ...(configStore.loadError ? ["config.loadError"] : []),
]);
