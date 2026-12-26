/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import { computed } from "vue";
import { moduleStore } from "../../lib/stores/moduleStore";
import type { Module } from "../../lib/types";
import type { ModuleSearch } from "./navigation";

// Keep the scan order within each group. The overview and search share this snapshot.
export const moduleGroups = computed(() => {
  const mounted: Module[] = [];
  const notMounted: Module[] = [];
  for (const item of moduleStore.modules) {
    (item.is_mounted ? mounted : notMounted).push(item);
  }
  return { mounted, notMounted };
});

export const allModules = computed(() => [
  ...moduleGroups.value.mounted,
  ...moduleGroups.value.notMounted,
]);

// Build the index only after a search is submitted.
const searchIndex = computed(
  () =>
    new Map(
      allModules.value.map((item) => [
        item,
        [item.name, item.id, item.author, item.description]
          .join("\n")
          .toLowerCase(),
      ]),
    ),
);

export function filteredModules(search: ModuleSearch) {
  const mode = search.filters.mode;
  const items = mode === "all" ? allModules.value : moduleGroups.value[mode];
  if (!search.query) return items;
  const query = search.query.toLowerCase();
  const index = searchIndex.value;
  return items.filter((item) => index.get(item)?.includes(query));
}
