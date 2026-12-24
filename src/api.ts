import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActionId } from "./actions";

export interface AppItem {
  id: string;
  name: string;
  isMainProgram: boolean;
  hasLog: boolean;
}

export interface Bottle {
  id: string;
  name: string;
  apps: AppItem[];
}

export interface Overview {
  bottles: Bottle[];
  searchedFolders: string[];
  appVersion: string;
  warning: string | null;
}

export const getOverview = () => invoke<Overview>("get_overview");

export const getRunningBottleIds = () =>
  invoke<string[]>("get_running_bottle_ids");

/** Returns the app's ID, or `null` when the user cancels. */
export const addApp = (bottleId: string) =>
  invoke<string | null>("add_app", { bottleId });

export const removeApp = (bottleId: string, appId: string) =>
  invoke<void>("remove_app", { bottleId, appId });

export const runApp = (bottleId: string, appId: string) =>
  invoke<void>("run_app", { bottleId, appId });

/** Call after `runApp`. Rejects when the app closes by itself soon after it opened. */
export const watchAppOpening = (bottleId: string, appId: string) =>
  invoke<void>("watch_app_opening", { bottleId, appId });

/** Returns `false` when the user cancels. */
export const stopBottle = (bottleId: string) =>
  invoke<boolean>("stop_bottle", { bottleId });

export const openLog = (bottleId: string, appId: string) =>
  invoke<void>("open_log", { bottleId, appId });

export const setEnabledActions = (actions: ActionId[]) =>
  invoke<void>("set_enabled_actions", { actions });

export const onMenuAction = (
  handler: (action: ActionId) => void,
): Promise<UnlistenFn> =>
  listen<ActionId>("menu-action", (event) => handler(event.payload));
