/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

// Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license.

import {
  computed,
  inject,
  onBeforeUnmount,
  provide,
  shallowRef,
  type InjectionKey,
} from "vue";

export interface ModuleSearch {
  query: string;
  filters: { mode: "all" | "mounted" | "notMounted" };
}

export type PartitionField = "partitions" | "extra_mount";

export type WearScreen = { title: string } & (
  | { route: "main" }
  | { route: "status"; section: "system" | "errors" }
  | { route: "module"; moduleId: string }
  | { route: "partitions"; field: PartitionField }
  | { route: "filters"; search: ModuleSearch }
  | { route: "search"; search: ModuleSearch }
  | { route: "search-results"; search: ModuleSearch }
  | { route: "contributors" }
  | {
      route: "choice";
      value: string;
      options: { value: string; label: string; select: () => void }[];
    }
  | {
      route: "confirm";
      tone?: "primary" | "error";
      body: string;
      confirmLabel: string;
      confirm: () => void;
    }
);

export interface ScreenEntry {
  id: string;
  route: WearScreen["route"];
  label: string;
  screen: WearScreen;
}

const navigationKey: InjectionKey<ReturnType<typeof provideWearNavigation>> =
  Symbol("wear-navigation");

export function provideWearNavigation(title: string) {
  const session = Date.now();
  let sequence = 0;
  // Keep callbacks in memory. Browser history needs only the position in this session.
  const trail: ScreenEntry[] = [
    {
      id: "main",
      route: "main",
      label: title,
      screen: { route: "main", title },
    },
  ];
  const entries = shallowRef(trail.slice());
  const current = computed(
    () => entries.value[entries.value.length - 1].screen,
  );
  const pending = shallowRef(false);
  const initialUrl = location.pathname + location.search;
  history.replaceState({ wearSession: session, depth: 1 }, "", initialUrl);

  function navigate(screen: WearScreen, replace: boolean) {
    if (pending.value) return;
    const id = String(++sequence);
    const depth = entries.value.length + (replace ? 0 : 1);
    const entry = { id, route: screen.route, label: screen.title, screen };
    const url = `${initialUrl}#wear-${id}`;
    const state = { wearSession: session, depth };
    if (replace) {
      history.replaceState(state, "", url);
      trail[depth - 1] = entry;
    } else {
      history.pushState(state, "", url);
      // A push after going back discards the entire forward branch.
      trail.splice(depth - 1, trail.length, entry);
    }
    entries.value = trail.slice(0, depth);
  }

  function rememberFormValue(value: string) {
    const screen = current.value;
    if (screen.route === "choice") screen.value = value;
  }

  function back() {
    if (pending.value || entries.value.length === 1) return;
    pending.value = true;
    history.back();
  }

  function pop(event: PopStateEvent) {
    pending.value = false;
    const state = event.state;
    if (
      state?.wearSession !== session ||
      !Number.isInteger(state.depth) ||
      state.depth < 1 ||
      state.depth > trail.length
    )
      return;
    entries.value = trail.slice(0, state.depth);
  }

  window.addEventListener("popstate", pop);
  onBeforeUnmount(() => window.removeEventListener("popstate", pop));
  const navigation = {
    entries,
    current,
    pending,
    open: (screen: WearScreen) => navigate(screen, false),
    replace: (screen: WearScreen) => navigate(screen, true),
    back,
    rememberFormValue,
  };
  provide(navigationKey, navigation);
  return navigation;
}

export function useWearNavigation() {
  const navigation = inject(navigationKey);
  if (!navigation) throw new Error("Missing Wear navigation");
  return navigation;
}
