<script setup lang="ts">
import type { ActionId } from "../actions";
import type { Bottle } from "../api";
import SelectableList from "./SelectableList.vue";

defineProps<{
  bottle: Bottle;
  selectedId?: string;
  isStopping: boolean;
  enabledActions: ActionId[];
  isStarting: (appId: string) => boolean;
  errorFor: (appId: string) => string | undefined;
  bottleError?: string;
}>();
const emit = defineEmits<{ select: [id: string]; action: [id: ActionId] }>();
</script>

<template>
  <main class="flex min-w-0 flex-1 flex-col gap-3 p-3">
    <header class="flex h-9 items-center justify-between gap-3 pl-3">
      <h2 class="truncate text-base font-semibold" :title="bottle.name">
        {{ bottle.name }}
      </h2>
      <button
        type="button"
        class="btn"
        data-variant="outline"
        title="Stop bottle (⌘.)"
        :disabled="!enabledActions.includes('stop')"
        @click="emit('action', 'stop')"
      >
        {{ isStopping ? "Stopping…" : "Stop" }}
      </button>
    </header>

    <p
      v-if="bottleError"
      role="alert"
      class="px-3 text-destructive select-text"
    >
      {{ bottleError }}
    </p>

    <SelectableList
      v-if="bottle.apps.length"
      :label="`Apps in ${bottle.name}`"
      :items="bottle.apps"
      :selected-id="selectedId"
      @select="emit('select', $event)"
      @activate="emit('action', 'run')"
    >
      <template #default="{ item }">
        <div class="flex items-center justify-between gap-2">
          <span class="truncate" :title="item.id">{{ item.name }}</span>
          <span v-if="isStarting(item.id)" class="text-muted-foreground">
            Starting…
          </span>
        </div>
        <p v-if="errorFor(item.id)" class="text-destructive select-text">
          {{ errorFor(item.id) }}
        </p>
      </template>
    </SelectableList>
    <div v-else class="empty">
      <header>
        <h3>No apps in this bottle yet</h3>
        <p>Add an app from its C: drive to run it here.</p>
      </header>
    </div>

    <footer class="flex items-center gap-2">
      <button
        type="button"
        class="btn"
        data-variant="outline"
        title="Add app (⌘N)"
        :disabled="!enabledActions.includes('add')"
        @click="emit('action', 'add')"
      >
        Add App…
      </button>
      <button
        type="button"
        class="btn"
        data-variant="ghost"
        title="Remove from list (⌘⌫)"
        :disabled="!enabledActions.includes('remove')"
        @click="emit('action', 'remove')"
      >
        Remove
      </button>
      <button
        type="button"
        class="btn"
        data-variant="ghost"
        title="Open log (⌘L)"
        :disabled="!enabledActions.includes('openLog')"
        @click="emit('action', 'openLog')"
      >
        Open Log
      </button>
      <button
        type="button"
        class="btn ml-auto"
        title="Run (Return or ⌘Return)"
        :disabled="!enabledActions.includes('run')"
        @click="emit('action', 'run')"
      >
        Run
      </button>
    </footer>
  </main>
</template>
