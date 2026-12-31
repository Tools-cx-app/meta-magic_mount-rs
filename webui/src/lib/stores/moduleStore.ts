/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import { ref } from "vue";
import type { Module } from "../types";
import i18n from "../../locales";
import { API } from "../api";
import { uiStore } from "./uiStore";
import { module_id } from "../constants";

const modules = ref<Module[]>([]);
const loading = ref(false);
const loadError = ref(false);
let pendingLoad: Promise<void> | null = null;
const hasLoaded = ref(false);

async function loadModules() {
  if (pendingLoad) {
    return pendingLoad;
  }

  loading.value = true;
  pendingLoad = (async () => {
    try {
      const data = await API.scanModules();
      modules.value = [...data];
      hasLoaded.value = true;
      loadError.value = false;
    } catch {
      loadError.value = true;
      uiStore.showToast(i18n.global.t("modules.scanError"));
    } finally {
      loading.value = false;
      pendingLoad = null;
    }
  })();

  return pendingLoad;
}

function ensureModulesLoaded() {
  if (hasLoaded.value) {
    return Promise.resolve();
  }

  return loadModules();
}

export const moduleStore = {
  get modules() {
    return modules.value.filter((module) => module.id != module_id);
  },
  get loadError() {
    return loadError.value;
  },
  get loading() {
    return loading.value;
  },
  get hasLoaded() {
    return hasLoaded.value;
  },
  ensureModulesLoaded,
  loadModules,
};
