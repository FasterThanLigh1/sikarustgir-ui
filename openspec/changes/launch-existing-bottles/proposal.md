## Why

Sikarugir has no window that shows your bottles and the apps inside them. When one bottle holds several apps, people write their own scripts or use the command line to start each one. A small window over the bottles they already have removes that work.

## What Changes

- Add a macOS desktop app that lists the Sikarugir bottles already on the Mac.
- Show each bottle's apps: its main program, plus any app the user adds from the bottle's C: drive.
- Run an app with a double-click or the keyboard, show whether its bottle is running, and stop the bottle.
- Show a clear message when an app cannot start.

Sikarugir still does all the Windows work. This app only finds bottles and calls the launcher inside each one.

Not in this change: creating or deleting bottles, running installers, Dock shortcuts, Wine settings, winetricks, graphics settings, app arguments, custom icons, and a packaged release.

## Capabilities

### New Capabilities
- `bottle-list`: finding the Sikarugir bottles on this Mac and showing them.
- `app-library`: the list of apps kept for each bottle, and adding or removing them.
- `app-launching`: running an app, showing the running state, stopping a bottle, and reporting failures.

### Modified Capabilities

None.

## Impact

- New code: a Tauri 2 app (Rust) with a Vue and Basecoat frontend, built with bun.
- Needs on the user's Mac: at least one existing Sikarugir bottle, and Rosetta on Apple Silicon.
- No Sikarugir files are bundled or redistributed, because its launcher is proprietary.
- Bottles are never modified by this app. Its own data stays in its Application Support and Logs folders.
