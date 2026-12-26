/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

// Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license.

import { ref } from "vue";

const key = "mmrs_wear_search_history:installed-modules";

function readHistory(): string[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(key) ?? "[]");
    if (!Array.isArray(saved)) return [];
    return [
      ...new Set(
        saved
          .filter(
            (query): query is string =>
              typeof query === "string" && !!query.trim(),
          )
          .map((query) => query.trim()),
      ),
    ].slice(0, 10);
  } catch {
    return [];
  }
}

const queries = ref<string[]>();

function recentQueries() {
  return (queries.value ??= readHistory());
}

function save(recent: string[]) {
  queries.value = recent;
  try {
    localStorage.setItem(key, JSON.stringify(recent));
  } catch {
    // Searches still work when the manager disables persistent WebView storage.
  }
}

export const searchHistory = {
  get queries() {
    return recentQueries();
  },
  record(query: string) {
    save(
      [
        query,
        ...recentQueries().filter((previous) => previous !== query),
      ].slice(0, 10),
    );
  },
  remove(query: string) {
    save(recentQueries().filter((previous) => previous !== query));
  },
};
