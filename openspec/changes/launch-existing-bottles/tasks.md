## 1. Setup

- [x] 1.1 Create the Tauri 2, Vue, TypeScript and Basecoat project with bun, using the default Tauri icon; `bun run tauri dev` opens a window
- [x] 1.2 In a temporary bottle, never a real one, check the working folder of a directly started `.exe` and starting the main program with no arguments; record the results in design.md, and stop to revise the design if either fails
- [x] 1.3 Set a strict Content Security Policy and remove unused Tauri permissions
- [x] 1.4 Add a test helper that builds a fake bottle in a temporary folder, with a shell script as its launcher

## 2. Bottles

- [x] 2.1 Find bottles in the three folders, with tests for ignored apps, missing folders and sorting
- [x] 2.2 Read the main program from `Info.plist`, with tests for a set, unset and missing file

## 3. App library

- [x] 3.1 Load and save `apps.json` safely, with tests for a missing and a damaged file
- [x] 3.2 Add an app through the file picker, with tests for a wrong file type, a path outside the C: drive, a link leading outside it, and a duplicate
- [x] 3.3 Remove an added app, with a test that its file is kept

## 4. Launching

- [x] 4.1 Run an app through the bottle's launcher so that it outlives this app, writing its log, with tests using the fake launcher
- [x] 4.2 Report a missing file and `WineAppInitializationError`, with a test where the launcher fails with exit code 0
- [x] 4.3 Read the running state from the process list, with tests on sample `ps` output, including paths with spaces and two bottles with similar names
- [x] 4.4 Stop a bottle without waiting for the command, with tests for success and for the 10-second limit

## 5. Window

- [x] 5.1 Add thin commands and the typed `api.ts`
- [x] 5.2 Build the bottle list with selection, running state, refresh and empty state
- [x] 5.3 Build the app list with run, add, remove, starting state, empty state and errors shown next to the app
- [x] 5.4 Add Stop with confirmation, and the action that opens the log
- [x] 5.5 Add menu items and shortcuts that run the same code as the buttons
- [x] 5.6 Check keyboard-only use, visible focus, accessible names, and light and dark mode

## 6. Finish

- [x] 6.1 Run the Rust tests, frontend tests and type check
- [ ] 6.2 With the PO's permission, try the app on a real bottle: run two apps, quit and reopen this app, then stop the bottle
- [x] 6.3 Write a README with requirements, the tested Sikarugir version, the Rosetta limit, log privacy, and a note that the project is not affiliated with Sikarugir
