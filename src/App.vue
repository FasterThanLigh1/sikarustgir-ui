<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref, watch } from "vue";
import { enabledActions, type ActionId } from "./actions";
import * as api from "./api";
import AppList from "./components/AppList.vue";
import BottleList from "./components/BottleList.vue";
import { keepSelected } from "./selection";

const RUNNING_CHECK_INTERVAL_MS = 2000;

const overview = ref<api.Overview>();
const loadError = ref("");
const status = ref("");
const runningIds = ref<string[]>([]);
const selectedBottleId = ref<string>();
const selectedAppIds = reactive(new Map<string, string>());
const startingApps = reactive(new Set<string>());
const stoppingBottles = reactive(new Set<string>());
const appErrors = reactive(new Map<string, string>());
const bottleErrors = reactive(new Map<string, string>());

const bottle = computed(() =>
  overview.value?.bottles.find(({ id }) => id === selectedBottleId.value),
);
const app = computed(() => {
  if (!bottle.value) return undefined;
  const { id, apps } = bottle.value;
  const selectedId = keepSelected(apps, selectedAppIds.get(id));
  return apps.find((item) => item.id === selectedId);
});

const appKey = (bottleId: string, appId: string) => `${bottleId}\n${appId}`;
const isStarting = (appId: string) =>
  startingApps.has(appKey(selectedBottleId.value ?? "", appId));
const errorFor = (appId: string) =>
  appErrors.get(appKey(selectedBottleId.value ?? "", appId));

const actions = computed(() => {
  const bottleId = bottle.value?.id ?? "";
  return enabledActions({
    bottle: bottle.value,
    app: app.value,
    isBottleRunning: runningIds.value.includes(bottleId),
    isBottleStopping: stoppingBottles.has(bottleId),
    isAppStarting: !!app.value && isStarting(app.value.id),
  });
});

async function refresh() {
  try {
    overview.value = await api.getOverview();
    loadError.value = "";
    selectedBottleId.value = keepSelected(
      overview.value.bottles,
      selectedBottleId.value,
    );
    await checkRunning();
  } catch (error) {
    loadError.value = String(error);
  }
}

async function checkRunning() {
  try {
    runningIds.value = await api.getRunningBottleIds();
    loadError.value = "";
  } catch (error) {
    loadError.value = String(error);
  }
}

async function run(bottleId: string, item: api.AppItem) {
  const key = appKey(bottleId, item.id);
  appErrors.delete(key);
  startingApps.add(key);
  status.value = `Starting ${item.name}…`;
  try {
    await api.runApp(bottleId, item.id);
    status.value = `${item.name} started.`;
    void watchOpening(bottleId, item);
  } catch (error) {
    appErrors.set(key, String(error));
    status.value = `${item.name} did not start.`;
  } finally {
    await refresh();
    startingApps.delete(key);
  }
}

async function watchOpening(bottleId: string, item: api.AppItem) {
  try {
    await api.watchAppOpening(bottleId, item.id);
  } catch (error) {
    appErrors.set(appKey(bottleId, item.id), String(error));
    status.value = `${item.name} closed.`;
  }
}

async function stop(target: api.Bottle) {
  stoppingBottles.add(target.id);
  try {
    const wasStopped = await api.stopBottle(target.id);
    if (wasStopped) status.value = `${target.name} stopped.`;
  } finally {
    await checkRunning();
    stoppingBottles.delete(target.id);
  }
}

async function add(target: api.Bottle) {
  const appId = await api.addApp(target.id);
  if (!appId) return;
  await refresh();
  selectedAppIds.set(target.id, appId);
}

async function remove(target: api.Bottle, item: api.AppItem) {
  await api.removeApp(target.id, item.id);
  appErrors.delete(appKey(target.id, item.id));
  await refresh();
  status.value = `${item.name} was removed from the list. Its file was kept.`;
}

/** Buttons, menu items and shortcuts all come through here. */
async function perform(action: ActionId) {
  if (!actions.value.includes(action)) return;
  if (action === "refresh") return refresh();

  const target = bottle.value;
  const item = app.value;
  if (!target) return;
  bottleErrors.delete(target.id);
  try {
    if (action === "stop") await stop(target);
    if (action === "add") await add(target);
    if (action === "run" && item) await run(target.id, item);
    if (action === "remove" && item) await remove(target, item);
    if (action === "openLog" && item) await api.openLog(target.id, item.id);
  } catch (error) {
    bottleErrors.set(target.id, String(error));
  }
}

watch(
  () => actions.value.join(),
  () =>
    api.setEnabledActions(actions.value).catch((error) => {
      loadError.value = String(error);
    }),
  { immediate: true },
);

let stopListening: (() => void) | undefined;
let runningCheck: ReturnType<typeof setInterval> | undefined;

onMounted(async () => {
  runningCheck = setInterval(() => {
    if (document.visibilityState === "visible") checkRunning();
  }, RUNNING_CHECK_INTERVAL_MS);
  await refresh();
  stopListening = await api.onMenuAction(perform);
});
onUnmounted(() => {
  clearInterval(runningCheck);
  stopListening?.();
});
</script>

<template>
  <div class="flex h-full flex-col">
    <p
      v-if="loadError || overview?.warning"
      role="alert"
      class="border-b px-6 py-3 text-destructive select-text"
    >
      {{ loadError || overview?.warning }}
    </p>
    <div v-if="overview" class="flex min-h-0 flex-1">
      <BottleList
        :bottles="overview.bottles"
        :selected-id="selectedBottleId"
        :running-ids="runningIds"
        @select="selectedBottleId = $event"
        @refresh="perform('refresh')"
      />
      <AppList
        v-if="bottle"
        :bottle="bottle"
        :selected-id="app?.id"
        :is-stopping="stoppingBottles.has(bottle.id)"
        :enabled-actions="actions"
        :is-starting="isStarting"
        :error-for="errorFor"
        :bottle-error="bottleErrors.get(bottle.id)"
        @select="selectedAppIds.set(bottle.id, $event)"
        @action="perform"
      />
      <main v-else class="empty">
        <header>
          <h2>No Sikarugir bottles found</h2>
          <p>
            Create one in Sikarugir Creator, save it in one of these folders,
            then refresh.
          </p>
        </header>
        <ul class="select-text">
          <li v-for="folder in overview.searchedFolders" :key="folder">
            {{ folder }}
          </li>
        </ul>
      </main>
    </div>
    <footer
      class="flex min-h-8 justify-between gap-4 border-t px-6 py-1.5 text-muted-foreground select-text"
    >
      <p role="status">{{ status }}</p>
      <p v-if="overview">v{{ overview.appVersion }}</p>
    </footer>
  </div>
</template>
