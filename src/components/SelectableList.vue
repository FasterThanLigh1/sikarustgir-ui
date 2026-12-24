<script setup lang="ts" generic="T extends { id: string }">
import { nextTick, useId, useTemplateRef } from "vue";
import { itemAfterKey } from "../selection";

const props = defineProps<{ label: string; items: T[]; selectedId?: string }>();
const emit = defineEmits<{ select: [id: string]; activate: [id: string] }>();

const listId = useId();
const list = useTemplateRef("list");
const optionId = (index: number) => `${listId}-${index}`;
const selectedIndex = () =>
  props.items.findIndex((item) => item.id === props.selectedId);

async function handleKey(event: KeyboardEvent) {
  const hasModifier = event.metaKey || event.ctrlKey || event.altKey;
  if (hasModifier) return;
  if (event.key === "Enter" && props.selectedId) {
    event.preventDefault();
    if (!event.repeat) emit("activate", props.selectedId);
    return;
  }
  const target = itemAfterKey(event.key, props.items, props.selectedId);
  if (!target) return;
  event.preventDefault();
  emit("select", target);
  await nextTick();
  list.value?.children[selectedIndex()]?.scrollIntoView({ block: "nearest" });
}
</script>

<template>
  <ul
    ref="list"
    role="listbox"
    tabindex="0"
    :aria-label="label"
    :aria-activedescendant="
      selectedIndex() >= 0 ? optionId(selectedIndex()) : undefined
    "
    class="group min-h-0 flex-1 overflow-y-auto rounded-md p-1 outline-none focus-visible:ring-2 focus-visible:ring-ring"
    @keydown="handleKey"
  >
    <li
      v-for="(item, index) in items"
      :id="optionId(index)"
      :key="item.id"
      role="option"
      :aria-selected="item.id === selectedId"
      class="rounded-md px-3 py-2 aria-selected:bg-accent aria-selected:text-accent-foreground"
      @click="emit('select', item.id)"
      @dblclick="emit('activate', item.id)"
    >
      <slot :item="item" />
    </li>
  </ul>
</template>
