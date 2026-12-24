## Context

See proposal.md for motivation. The behaviour below was tested on 23 December 2026 with Template 1.0.31 and engine WS12WineSikarugir11.0_2, in temporary bottles.

| Call | Result |
|---|---|
| `Contents/MacOS/Sikarugir <file>` | Runs the file. For a `.bat`, the working folder is the file's folder. |
| `Sikarugir run <file>`, `Sikarugir create-prefix` | Fail, although the built-in help lists them. |
| `Sikarugir <file.bat> <argument>` | The argument does not arrive. |
| `Sikarugir <file.exe>` | Runs the file, with the file's folder as the working folder. |
| `Sikarugir` with no arguments | Runs the main program set in Sikarugir, in its own folder. |
| A failed start | Prints `WineAppInitializationError` and still exits with code 0. |
| `Contents/MacOS/launcher WSS-wineserverkill` | Wine stops in about 2 seconds, but the command itself can keep running for much longer. |
| Stopping while the launcher is still starting an app | The launcher can open the app after Wine has stopped. |
| Stopping while an app is connecting to Wine | The app's process can stay and wait forever, but it ends on a normal terminate signal. |
| `wine` called directly, without the launcher | Failed to start Wine. |

In `ps` output, `wineserver` is always listed under the bottle's fully resolved path. App processes use the path they were started with, so this app starts them with the resolved path too.

## Goals / Non-Goals

**Goals:**
- All Sikarugir knowledge sits in one Rust module, because upstream behaviour can change.
- The rules can be tested without a window, Wine or a real bottle.

**Non-Goals:**
- Replacing or patching any part of Sikarugir.
- Supporting old Wineskin wrappers that lack the `Sikarugir` launcher.

## Decisions

**Call the bottle's own launcher.** It sets up libraries, renderers and settings. Calling `wine` directly would mean copying proprietary behaviour, and it failed in testing.

**Start the main program with no arguments.** This is what opening the bottle in Finder does, so its Sikarugir settings, including program flags, still apply. Added apps are passed as a file path.

**Detect a running bottle from the process list.** A bottle is running while `ps` lists a process whose path starts with the bottle's resolved `Contents/SharedSupport/` path. This also finds bottles started elsewhere, which tracking our own child processes would miss. The frontend asks every 2 seconds while the window is visible.

**Show running state and Stop per bottle, not per app.** Sikarugir can only stop a whole bottle. A Stop button on each app would close the others without warning.

**Detect failure from the log.** Watch the log for `WineAppInitializationError` for 10 seconds after a start. The exit code is not usable.

**Watch the app's own process while it opens.** Wine can run while the app itself has crashed, so a running bottle does not prove that the app opened. The watch runs after the start, so the window does not wait for it. An app that never appears in `ps` is not reported, because its state is unknown. Apps are matched by file name, because Wine lists them in different forms.

**Stop without waiting for the command.** First end the bottle's launchers, so none of them opens an app after the stop. Then start `WSS-wineserverkill`, poll the running state for up to 10 seconds, end any process left after `wineserver` is gone, then end the helper process that we started.

**Save one JSON file, `apps.json`, in Application Support.** Apps are grouped by bottle path and stored relative to `drive_c`. Saving inside the bottle would travel with it, but would modify the user's bottles. The file is written to a temporary file and then renamed.

**Open the file picker from Rust.** The webview then needs no file or dialog permission, and Rust checks that the path is inside `drive_c` after resolving links. The bottle and app sent by the frontend are looked up in Rust's own list, so the webview can never run an arbitrary path.

**Use Tauri 2, not the Tauri 3 alpha.** Use Basecoat's CSS only, with Vue for behaviour, so two scripts never control the same element.

**Modules**

| Rust module | Job |
|---|---|
| `bottles` | Find bottles and read each one's main program |
| `app_library` | Load, save, add and remove apps |
| `launcher` | Run, stop, running state, logs and failure detection |
| `commands` | Thin Tauri commands |
| `menu` | The Bottle menu, which triggers the same actions as the buttons |

The frontend has one `api.ts` for all `invoke` calls, `actions.ts` for which actions are enabled, `selection.ts` for list selection, and the components `BottleList.vue`, `AppList.vue` and `SelectableList.vue`.

## Risks / Trade-offs

- [macOS 28 largely drops Rosetta, and the tested Wine engine is Intel-only] → This app contains no Wine, so it keeps working if Sikarugir ships an ARM engine. State the limit in the README.
- [Upstream changes the launcher] → Only `launcher` needs to change. The README lists the tested version.
- [Moving or renaming a bottle loses its added apps] → Accepted for v1. The files are safe and can be added again.
- [Bottles in other folders, such as an external drive, are not found] → Accepted for v1. Add a folder setting if people ask.
- [Logs can contain file names or other private details] → Keep them local, keep one per app, and tell people in the README to check a log before attaching it to an issue.
