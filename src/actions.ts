import type { AppItem, Bottle } from "./api";

/** The IDs match `ACTIONS` in `src-tauri/src/menu.rs`. */
export type ActionId =
  | "run"
  | "stop"
  | "add"
  | "remove"
  | "openLog"
  | "refresh";

export interface Situation {
  bottle?: Bottle;
  app?: AppItem;
  isBottleRunning: boolean;
  isBottleStopping: boolean;
  isAppStarting: boolean;
}

/** The actions that make sense right now, for both the buttons and the menu. */
export function enabledActions(situation: Situation): ActionId[] {
  const { bottle, app, isBottleRunning, isBottleStopping, isAppStarting } =
    situation;
  const canChangeApp = !!app && !isAppStarting && !isBottleStopping;
  const rules: Record<ActionId, boolean> = {
    run: canChangeApp,
    stop: isBottleRunning && !isBottleStopping,
    add: !!bottle,
    remove: canChangeApp && !app.isMainProgram,
    openLog: !!app?.hasLog,
    refresh: true,
  };
  return (Object.keys(rules) as ActionId[]).filter((action) => rules[action]);
}
