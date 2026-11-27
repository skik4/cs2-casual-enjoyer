# CS2 Casual Enjoyer 1.0, in progress

The rewrite of CS2 Casual Enjoyer on Tauri 2: a Rust core and a page in TypeScript. The released app is 0.9.7, kept in the branch `legacy/electron` and the tags `v0.3.0` to `v0.9.7`. Download it from [the releases](https://github.com/skik4/cs2-casual-enjoyer/releases).

- What the app does, and must keep doing: [docs/README.md](docs/README.md).
- How work is done here: [CLAUDE.md](CLAUDE.md).

## Layout

- `core/`: the rules as pure state machines, with no I/O.
- `adapters/`: Steam, files, GSI and the OS.
- `app/`: the Tauri shell.
- `ui/`: the page.
- `docs/`: the specification.

## Checks

`npm run check` runs formatting, lints, types and every test. Each commit passes it first.

A check that runs the app sets `CASUAL_ENJOYER_DATA_DIR` to a folder of its own and `CASUAL_ENJOYER_HIDDEN=1`, so it never touches real data or shows a window.

## Releases

How a release is built, checked and published: [docs/release.md](docs/release.md).
