import { expect, test } from "bun:test";
import { enabledActions, type Situation } from "./actions";

const app = { id: "a.exe", name: "a", isMainProgram: false, hasLog: true };
const situation: Situation = {
  bottle: { id: "/Test.app", name: "Test", apps: [app] },
  app,
  isBottleRunning: false,
  isBottleStopping: false,
  isAppStarting: false,
};

test("without a bottle, only refresh is possible", () => {
  const empty = { ...situation, bottle: undefined, app: undefined };
  expect(enabledActions(empty)).toEqual(["refresh"]);
});

test("a selected app can be run and removed", () => {
  expect(enabledActions(situation)).toEqual([
    "run",
    "add",
    "remove",
    "openLog",
    "refresh",
  ]);
});

test("the main program cannot be removed", () => {
  const main = { ...situation, app: { ...app, isMainProgram: true } };
  expect(enabledActions(main)).not.toContain("remove");
});

test("an app that is starting cannot be run again", () => {
  const starting = { ...situation, isAppStarting: true };
  expect(enabledActions(starting)).not.toContain("run");
});

test("another app can be run while the bottle is running", () => {
  const running = enabledActions({ ...situation, isBottleRunning: true });
  expect(running).toContain("run");
  expect(running).toContain("stop");
});

test("nothing is run or stopped while the bottle is stopping", () => {
  const stopping = enabledActions({
    ...situation,
    isBottleRunning: true,
    isBottleStopping: true,
  });
  expect(stopping).not.toContain("run");
  expect(stopping).not.toContain("stop");
});
