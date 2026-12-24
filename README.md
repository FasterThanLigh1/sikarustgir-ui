# Sikarustgir

A simple macOS window for the [Sikarugir](https://github.com/Sikarugir-App/Sikarugir) bottles you already have. Pick a bottle, double-click an app, and it runs.

**[Download the latest version](https://github.com/FasterThanLigh1/sikarustgir-ui/releases/latest)** · [All releases](https://github.com/FasterThanLigh1/sikarustgir-ui/releases)

This is an independent project. It is not affiliated with or supported by the Sikarugir team, and it does not include any Sikarugir files.

## What it does

- Lists the bottles in `~/Applications/Sikarugir`, `~/Applications` and `/Applications`.
- Shows each bottle's main program, and lets you add more `.exe`, `.bat` or `.msi` files from its C: drive.
- Runs apps, shows which bottles are running, and stops a bottle.

It never changes files inside a bottle. To create or configure a bottle, use Sikarugir.

## Requirements

- macOS 14.6 or later, and Rosetta on Apple Silicon.
- At least one bottle made with Sikarugir. Tested with Template 1.0.31 and engine WS12WineSikarugir11.0_2.

Apple plans to remove most of Rosetta in macOS 28. Bottles with an Intel engine, like the one tested here, may stop working then.

## Install

### 1. Set up Sikarugir

Skip this step if you already have a bottle.

Install Sikarugir by following the instructions on its [official GitHub page](https://github.com/Sikarugir-App/Sikarugir), then use it to create a bottle and install your Windows app.

> [!CAUTION]
> Get Sikarugir only from its official GitHub. The Sikarugir team warns that sikarugir.com is not theirs, and that anyone who used it should scan their Mac for malware.

### 2. Install Sikarustgir

1. Open the [latest release](https://github.com/FasterThanLigh1/sikarustgir-ui/releases/latest) and, under Assets, download the file ending in `.dmg`. It is built for Apple Silicon and Intel Macs, but has not been tested on Intel yet.
2. Open the `.dmg` and drag Sikarustgir to Applications.
3. Open Sikarustgir. macOS blocks it the first time, because it is not notarized by Apple.
4. Go to System Settings → Privacy & Security, and choose Open Anyway. You only do this once per version.

To update, quit Sikarustgir and repeat these steps with the new version, replacing the old app. Your added apps are kept.

## Sikarugir links

- [Sikarugir](https://github.com/Sikarugir-App/Sikarugir): the official project, with its install instructions.
- [Report a Sikarugir problem](https://github.com/Sikarugir-App/Sikarugir/issues): for problems with bottles or Wine. For problems with this window, [open an issue here](https://github.com/FasterThanLigh1/sikarustgir-ui/issues).

## Good to know

- Stop closes every app in the bottle. Sikarugir cannot stop just one.
- Moving or renaming a bottle clears its list of added apps. The apps themselves are not affected.
- Logs stay on your Mac, in `~/Library/Logs/io.github.sikarustgir`. They can contain file names and other private details, so read a log before you share it.

## Development

The version number is set in `src-tauri/Cargo.toml` only.

You need [Rust](https://rustup.rs), [bun](https://bun.sh) and the Xcode Command Line Tools.

```sh
bun install
bun run tauri dev      # run the app
bun run tauri build    # build the app and a .dmg

bun run typecheck
bun run test
cd src-tauri && cargo test
```

One more test runs Notepad in a real bottle. It closes every app in that bottle, so use one made for testing:

```sh
SIKARUGIR_TEST_BOTTLE=/path/to/Test.app cargo test -- --ignored
```

### Release

On an up-to-date `main` with no uncommitted changes, signed in to `gh` with write access:

```sh
script/release v1.2.3
```

This runs the checks, sets the version, builds a `.dmg` for Apple Silicon and Intel, pushes a tag, and publishes a GitHub release. Nothing is published if a check or the build fails.

## License

[MIT](LICENSE)
