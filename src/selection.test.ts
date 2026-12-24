import { expect, test } from "bun:test";
import { itemAfterKey, keepSelected } from "./selection";

const items = [{ id: "a" }, { id: "b" }, { id: "c" }];

test("keeps the selected item while it exists", () => {
  expect(keepSelected(items, "b")).toBe("b");
  expect(keepSelected(items, "gone")).toBe("a");
  expect(keepSelected([], "b")).toBeUndefined();
});

test("moves with the keyboard and stops at the ends", () => {
  expect(itemAfterKey("ArrowDown", items, "a")).toBe("b");
  expect(itemAfterKey("ArrowDown", items, "c")).toBe("c");
  expect(itemAfterKey("ArrowUp", items, "a")).toBe("a");
  expect(itemAfterKey("End", items, "a")).toBe("c");
  expect(itemAfterKey("Home", items, "c")).toBe("a");
});

test("ignores other keys and empty lists", () => {
  expect(itemAfterKey("x", items, "a")).toBeUndefined();
  expect(itemAfterKey("ArrowDown", [], undefined)).toBeUndefined();
});
