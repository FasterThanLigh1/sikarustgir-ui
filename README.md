# Sikarustgir

A simple macOS window for the [Sikarugir](https://github.com/Sikarugir-App/Sikarugir) bottles you already have. Pick a bottle, double-click an app, and it runs.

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

## License

[MIT](LICENSE)
