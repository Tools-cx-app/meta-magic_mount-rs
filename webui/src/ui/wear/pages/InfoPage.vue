<!--
Copyright (C) 2026 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { WearListItem, WearText } from "@hanhanawa/wear-m3e-vue";
import { watchInfo } from "../status";
import { API } from "../../../lib/api";
import ManagerRow from "../components/ManagerRow.vue";
import WearPage from "../components/WearPage.vue";
import { useWearNavigation } from "../navigation";

const REPOSITORY_URL = "https://github.com/Tools-cx-app/meta-magic_mount-rs";
const { t } = useI18n();
const navigation = useWearNavigation();
</script>

<template>
  <WearPage class="mmrs-info-screen" :title="t('tabs.info')">
    <WearListItem>
      <div class="mmrs-brand-mark">
        <div class="mmrs-brand-logo" aria-hidden="true" />
      </div>
    </WearListItem>
    <WearListItem>
      <div class="mmrs-brand-header">
        <WearText as="strong" role="titleLarge">
          {{ t("common.appName") }}
        </WearText>
        <WearText class="mmrs-brand-version" role="titleSmall">
          {{ watchInfo.version ?? "…" }}
        </WearText>
        <WearText class="mmrs-brand-device" role="labelSmall">
          {{ watchInfo.device?.model ?? "-" }}
        </WearText>
      </div>
    </WearListItem>
    <WearListItem class="mmrs-group-start" effect="surface">
      <ManagerRow
        icon="link"
        actionable
        :label="t('info.projectLink')"
        detail="GitHub"
        @click="API.openLink(REPOSITORY_URL)"
      />
    </WearListItem>

    <WearListItem effect="surface">
      <ManagerRow
        icon="people"
        actionable
        :label="t('info.contributors')"
        @click="
          navigation.open({
            route: 'contributors',
            title: t('info.contributors'),
          })
        "
      />
    </WearListItem>

    <WearListItem class="mmrs-supporting-text">
      <WearText role="bodySmall">GPL-3.0 / Apache-2.0</WearText>
    </WearListItem>
  </WearPage>
</template>
