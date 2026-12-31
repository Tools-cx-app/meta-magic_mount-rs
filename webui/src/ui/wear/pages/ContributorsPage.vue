<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import { onMounted, ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import {
  loadGitHubContributors,
  type GitHubContributor,
} from "../../../lib/contributors";
import { API } from "../../../lib/api";
import ManagerText from "../components/ManagerText.vue";
import ManagerRow from "../components/ManagerRow.vue";
import ManagerIcon from "../components/ManagerIcon.vue";
import WearPage from "../components/WearPage.vue";
import LoadFailurePage from "../components/LoadFailurePage.vue";

const { t } = useI18n();
const contributors = shallowRef<GitHubContributor[]>([]);
const contributorKey = (contributor: GitHubContributor) => contributor.login;
const failedAvatars = ref(new Set<string>());
const loading = ref(false);
const failed = ref(false);
async function load() {
  loading.value = true;
  try {
    contributors.value = await loadGitHubContributors();
    failed.value = false;
  } catch {
    failed.value = true;
  } finally {
    loading.value = false;
  }
}
onMounted(load);
</script>

<template>
  <LoadFailurePage
    v-if="failed"
    :title="t('info.contributors')"
    :reason="t('wear.contributorsUnavailable')"
    :loading="loading"
    @retry="load"
  />
  <WearPage
    class="mmrs-info-screen"
    v-else
    :title="t('info.contributors')"
    :loading="loading"
    :loading-label="t('info.loading')"
    :items="contributors"
    :item-key="contributorKey"
  >
    <template #item="{ item: contributor }">
      <ManagerRow
        class="mmrs-contributor-row"
        icon="people"
        actionable
        :label="contributor.name || contributor.login"
        @click="API.openLink(contributor.html_url)"
      >
        <template #detail>
          <ManagerText
            :text="
              contributor.bio ||
              (contributor.name ? '@' + contributor.login : t('info.noBio'))
            "
          />
        </template>
        <template #icon>
          <img
            v-if="
              contributor.avatar_url && !failedAvatars.has(contributor.login)
            "
            :src="contributor.avatar_url"
            alt=""
            decoding="async"
            loading="lazy"
            @error="failedAvatars.add(contributor.login)"
          />
          <ManagerIcon v-else name="people" />
        </template>
      </ManagerRow>
    </template>
  </WearPage>
</template>
