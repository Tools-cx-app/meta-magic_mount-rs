<!--
Copyright (C) 2027 meta-magic_mount-rs developers
SPDX-License-Identifier: GPL-v3
-->

<!-- Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license. -->

<script setup lang="ts">
import type { WearScreen } from "../navigation";
import PartitionsPage from "./PartitionsPage.vue";
import StatusDetails from "./StatusDetails.vue";
import ModuleDetails from "./ModuleDetails.vue";
import FilterPage from "./FilterPage.vue";
import SearchPage from "./SearchPage.vue";
import ModulesPage from "./ModulesPage.vue";
import ChoicePage from "./ChoicePage.vue";
import ContributorsPage from "./ContributorsPage.vue";

defineProps<{ screen: WearScreen }>();
</script>

<template>
  <PartitionsPage v-if="screen.route === 'partitions'" :screen="screen" />
  <StatusDetails v-if="screen.route === 'status'" :screen="screen" />
  <ModuleDetails v-if="screen.route === 'module'" :screen="screen" />
  <FilterPage v-if="screen.route === 'filters'" :screen="screen" />
  <SearchPage v-if="screen.route === 'search'" :screen="screen" />
  <ModulesPage v-if="screen.route === 'search-results'" :screen="screen" />
  <ChoicePage v-if="screen.route === 'choice'" :screen="screen" />
  <ContributorsPage v-if="screen.route === 'contributors'" />
</template>
