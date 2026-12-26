<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import {
  computed,
  defineAsyncComponent,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowRef,
  watch,
} from "vue";
import { useI18n } from "vue-i18n";
import {
  WearMaterialTheme,
  WearScaffold,
  WearTimeText,
  WearPager,
  WearNavigation,
  WearAlertDialog,
  WearCurvedText,
  useLogicalSize,
  segmentPath,
  wearColorRoles,
  wearTypeScale,
  type WearColorSchemeInput,
} from "@hanhanawa/wear-m3e-vue";
import "@fontsource-variable/roboto-flex";
import fontLicense from "@fontsource-variable/roboto-flex/LICENSE?url";
import "@hanhanawa/wear-m3e-vue/style.css";
import "./wear.css";
import { loadOptionalManagerColors } from "../../lib/managerColors";
import { uiStore } from "../../lib/stores/uiStore";
import {
  provideWearNavigation,
  type ScreenEntry,
  type WearScreen,
} from "./navigation";
import { useWearHost } from "./host";
import StatusPage from "./pages/StatusPage.vue";
import ConfigPage from "./pages/ConfigPage.vue";
import ModulesPage from "./pages/ModulesPage.vue";
import InfoPage from "./pages/InfoPage.vue";
import ManagerIcon from "./components/ManagerIcon.vue";

const DetailScreen = defineAsyncComponent(
  () => import("./pages/DetailScreen.vue"),
);
const { t, locale } = useI18n();
const navigation = provideWearNavigation(t("common.appName"));
const pageEntries = computed(() =>
  navigation.entries.value.filter((entry) => entry.route !== "confirm"),
);
const confirmation = computed(() => {
  const screen = navigation.current.value;
  return screen.route === "confirm" ? screen : undefined;
});
type Confirmation = Extract<WearScreen, { route: "confirm" }>;
const dialogContent = shallowRef<Omit<Confirmation, "confirm" | "route">>();
watch(confirmation, (screen) => {
  if (!screen) return;
  const { title, body, tone, confirmLabel } = screen;
  dialogContent.value = { title, body, tone, confirmLabel };
});
function confirm() {
  if (!confirmation.value || navigation.pending.value) return;
  navigation.back();
  confirmation.value.confirm();
}
const host = useWearHost();
const page = ref(0);
// Prepare the next swipe and retain visited pages, including scroll and form state.
const preparedThrough = ref(1);
watch(page, (index) => {
  preparedThrough.value = Math.max(preparedThrough.value, index + 1);
});
watch(
  [page, () => navigation.entries.value.at(-1)?.id],
  host.resetRotaryTarget,
  {
    flush: "sync",
  },
);
const pages = computed(() =>
  ["status", "config", "modules", "info"].map((id) => ({
    id,
    label: t(`tabs.${id}`),
  })),
);
const labels = computed(() => ({
  previous: t("wear.previous"),
  next: t("wear.next"),
  position: (index: number, count: number, label: string) =>
    t("wear.pagePosition", { index, count, label }),
}));
const direction = computed(() =>
  /^(ar|fa|he|ur)(-|$)/.test(locale.value) ? "rtl" : "ltr",
);
const colors = ref<WearColorSchemeInput>({});
const toast = ref("");
const toastRoot = ref<HTMLElement>();
const toastMeasure = ref<SVGTextElement>();
const toastSize = useLogicalSize(toastRoot);
const toastDiameter = computed(() =>
  Math.min(toastSize.width.value, toastSize.height.value),
);
const toastLines = ref<{ text: string; radius: number; width: number }[]>([]);
const toastBackground = computed(() => {
  const radius =
    toastDiameter.value / 2 - 21 - (toastLines.value.length - 1) * 10;
  const sweep =
    Math.max(0, ...toastLines.value.map((line) => line.width / line.radius)) *
    (180 / Math.PI);
  return segmentPath(
    { kind: "arc", startAngle: 90 - sweep / 2, sweep },
    [toastDiameter.value / 2, toastDiameter.value / 2],
    radius,
  );
});
let toastTimer = 0;
loadOptionalManagerColors();
const colorLink = document.querySelector('link[data-manager-colors="true"]');

const graphemes = computed(() =>
  typeof Intl.Segmenter === "function"
    ? new Intl.Segmenter(locale.value, { granularity: "grapheme" })
    : undefined,
);

function layoutToast() {
  const probe = toastMeasure.value;
  if (!probe || !toast.value || toastDiameter.value <= 72) return;
  const measure = (text: string) => {
    probe.textContent = text;
    return probe.getComputedTextLength();
  };
  const outerRadius = toastDiameter.value / 2 - 16;
  const maxSweep = (160 * Math.PI) / 180;
  const message = toast.value.trim();
  const width = measure(message);
  if (width <= outerRadius * maxSweep) {
    toastLines.value = [{ text: message, radius: outerRadius, width }];
    return;
  }

  const characters = graphemes.value
    ? Array.from(graphemes.value.segment(message), (part) => part.segment)
    : Array.from(message);

  // Each SVG measurement can force layout. Find a fitting prefix without
  // measuring every character or splitting joined emoji.
  function fit(start: number, radius: number, suffix = "") {
    let lo = start;
    let hi = characters.length;
    while (lo < hi) {
      const mid = Math.ceil((lo + hi) / 2);
      if (
        measure(characters.slice(start, mid).join("") + suffix) <=
        radius * maxSweep
      )
        lo = mid;
      else hi = mid - 1;
    }
    return lo;
  }
  const innerRadius = outerRadius - 20;
  let split = fit(0, innerRadius);
  for (let i = split - 1; i > (split * 2) / 3; i--) {
    if (/\s/u.test(characters[i])) {
      split = i;
      break;
    }
  }
  const first = characters.slice(0, split).join("").trimEnd();
  while (split < characters.length && /\s/u.test(characters[split])) split++;
  let second = characters.slice(split).join("");
  let secondWidth = measure(second);
  if (secondWidth > outerRadius * maxSweep) {
    const end = fit(split, outerRadius, "…");
    second = characters.slice(split, end).join("").trimEnd() + "…";
    secondWidth = measure(second);
  }
  toastLines.value = [
    { text: first, radius: innerRadius, width: measure(first) },
    { text: second, radius: outerRadius, width: secondWidth },
  ];
}

watch([toast, toastDiameter, locale], layoutToast, { flush: "post" });

function readColors() {
  const style = getComputedStyle(document.documentElement);
  colors.value = Object.fromEntries(
    wearColorRoles
      .map((role) => [
        role,
        style.getPropertyValue(`--wear-manager-${role}`).trim() ||
          style.getPropertyValue(`--${role}`).trim(),
      ])
      .filter(([, value]) => value),
  );
}

onMounted(() => {
  document.documentElement.classList.add("wear-active");
  readColors();
  colorLink?.addEventListener("load", readColors);
  void document.fonts.ready.then(layoutToast);
  uiStore.setToastHandler((message) => {
    toast.value = message;
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => (toast.value = ""), 4000);
  });
});

onBeforeUnmount(() => {
  document.documentElement.classList.remove("wear-active");
  colorLink?.removeEventListener("load", readColors);
  window.clearTimeout(toastTimer);
  uiStore.setToastHandler();
});
</script>

<template>
  <Teleport to="head"><link rel="license" :href="fontLicense" /></Teleport>
  <WearMaterialTheme
    :colors="colors"
    font-family="'Roboto Flex Variable', 'Noto Sans SC', 'Noto Sans CJK SC', system-ui, sans-serif"
  >
    <WearScaffold
      class="mmrs-manager-app"
      :host-scale="host.state.value.scale"
      :round="host.state.value.round"
      :dir="direction"
    >
      <template #time>
        <WearTimeText
          :locale="locale"
          :hour-cycle="host.state.value.hourCycle"
          :arc="host.state.value.round"
          scroll-away
        />
      </template>
      <WearNavigation
        :model-value="pageEntries"
        :back-label="t('wear.back')"
        :swipe-enabled="!host.nativeBack"
        :show-back-button="false"
        @update:model-value="navigation.back"
      >
        <template #main>
          <WearPager
            v-model="page"
            :pages="pages"
            :labels="labels"
            :label="t('common.appName')"
            :dir="direction"
          >
            <template #status><StatusPage /></template>
            <template #config><ConfigPage /></template>
            <template #modules>
              <ModulesPage v-if="preparedThrough >= 2" />
            </template>
            <template #info><InfoPage v-if="preparedThrough >= 3" /></template>
          </WearPager>
        </template>
        <template #default="{ entry }">
          <DetailScreen :screen="(entry as ScreenEntry).screen" />
        </template>
      </WearNavigation>
      <WearAlertDialog
        class="mmrs-confirm-dialog"
        :data-tone="dialogContent?.tone"
        role="alertdialog"
        aria-modal="true"
        :model-value="!!confirmation"
        :title="dialogContent?.title"
        :confirm-label="dialogContent?.confirmLabel"
        :cancel-label="t('common.cancel')"
        :confirm-disabled="navigation.pending.value"
        @confirm="confirm"
        @cancel="navigation.back"
      >
        <template #icon><ManagerIcon name="warning" /></template>
        {{ dialogContent?.body }}
      </WearAlertDialog>
      <Transition name="mmrs-toast">
        <div
          v-if="toast"
          ref="toastRoot"
          class="mmrs-wear-toast"
          role="status"
          aria-atomic="true"
          :aria-label="toast"
        >
          <svg
            class="mmrs-toast-surface"
            :viewBox="`0 0 ${toastDiameter} ${toastDiameter}`"
            aria-hidden="true"
            focusable="false"
          >
            <path
              :d="toastBackground ?? undefined"
              :stroke-width="28 + (toastLines.length - 1) * 20"
            />
            <text
              ref="toastMeasure"
              class="mmrs-toast-measure"
              :font-size="wearTypeScale.arcSmall.size"
              :font-weight="wearTypeScale.arcSmall.weight"
              :letter-spacing="wearTypeScale.arcSmall.trackingBottom"
            />
          </svg>
          <WearCurvedText
            v-for="(line, index) in toastLines"
            :key="index"
            :text="line.text"
            :radius="line.radius"
            position="bottom"
            size="small"
            aria-hidden="true"
          />
        </div>
      </Transition>
    </WearScaffold>
  </WearMaterialTheme>
</template>
