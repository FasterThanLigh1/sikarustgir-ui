interface Item {
  id: string;
}

/** Keeps the selected item if it still exists, and otherwise selects the first one. */
export function keepSelected(
  items: Item[],
  selectedId?: string,
): string | undefined {
  const stillExists = items.some((item) => item.id === selectedId);
  return stillExists ? selectedId : items[0]?.id;
}

/** The item a navigation key moves to, or `undefined` for any other key. */
export function itemAfterKey(
  key: string,
  items: Item[],
  selectedId?: string,
): string | undefined {
  const selected = items.findIndex((item) => item.id === selectedId);
  const last = items.length - 1;
  const targets: Record<string, number> = {
    ArrowUp: Math.max(selected - 1, 0),
    ArrowDown: Math.min(selected + 1, last),
    Home: 0,
    End: last,
  };
  return items[targets[key] ?? -1]?.id;
}
