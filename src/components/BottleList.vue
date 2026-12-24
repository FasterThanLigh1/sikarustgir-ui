<script setup lang="ts">
import type { Bottle } from "../api";
import SelectableList from "./SelectableList.vue";

defineProps<{
  bottles: Bottle[];
  selectedId?: string;
  runningIds: string[];
}>();
const emit = defineEmits<{ select: [id: string]; refresh: [] }>();
</script>

<template>
  <nav
    aria-label="Bottles"
    class="flex w-60 shrink-0 flex-col gap-2 border-r bg-sidebar p-3"
  >
    <header class="flex h-9 items-center justify-between pl-3">
      <h1 class="font-semibold">Bottles</h1>
      <button
        type="button"
        class="btn"
        data-variant="ghost"
        data-size="sm"
        title="Refresh (⌘R)"
        @click="emit('refresh')"
      >
        Refresh
      </button>
    </header>
    <SelectableList
      v-if="bottles.length"
      label="Bottles"
      :items="bottles"
      :selected-id="selectedId"
      @select="emit('select', $event)"
    >
      <template #default="{ item }">
        <div class="flex items-center justify-between gap-2">
          <span class="truncate" :title="item.name">{{ item.name }}</span>
          <span
            v-if="runningIds.includes(item.id)"
            class="badge"
            data-variant="secondary"
          >
            Running
          </span>
        </div>
      </template>
    </SelectableList>
  </nav>
</template>
