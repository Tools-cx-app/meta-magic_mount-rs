/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import { ref } from "vue";
import type { AppConfig } from "../types";
import i18n from "../../locales";
import { API } from "../api";
import { DEFAULT_CONFIG } from "../constants";
import { uiStore } from "./uiStore";

const config = ref<AppConfig>({ ...DEFAULT_CONFIG });
const loading = ref(false);
const loadError = ref(false);
const saving = ref(false);
const savedMountSource = ref<string>();

function setConfig(next: AppConfig) {
  config.value = { ...next };
}

async function loadConfig() {
  if (loading.value || saving.value) return;
  loading.value = true;
  try {
    const data = await API.loadConfig();
    config.value = { ...data };
    savedMountSource.value = data.mountsource;
    loadError.value = false;
  } catch {
    loadError.value = true;
    uiStore.showToast(i18n.global.t("config.loadError"));
  } finally {
    loading.value = false;
  }
}

async function saveConfig(): Promise<boolean> {
  if (saving.value || loading.value) return false;
  saving.value = true;
  try {
    const submitted = config.value;
    await API.saveConfig(submitted);
    savedMountSource.value = submitted.mountsource;
    return true;
  } catch {
    return false;
  } finally {
    saving.value = false;
  }
}

export const configStore = {
  get config() {
    return config.value;
  },
  setConfig,
  get hasLoaded() {
    return savedMountSource.value !== undefined;
  },
  get savedMountSource() {
    return savedMountSource.value;
  },
  get loadError() {
    return loadError.value;
  },
  get loading() {
    return loading.value;
  },
  get saving() {
    return saving.value;
  },
  loadConfig,
  saveConfig,
};
