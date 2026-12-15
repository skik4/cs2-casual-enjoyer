# Rewrite to 1.0: start here

This folder holds everything a new session needs to rewrite CS2 Casual Enjoyer from scratch as version 1.0.0, without losing any behaviour the 0.x app learned the hard way. Notes kept by earlier sessions were tied to the old working folder and will not follow a session into a new one. What mattered from them is written down here.

## State of the old app

- Version 0.9.7, released 2026-11-07 from commit `4f1b311` of `skik4/cs2-casual-enjoyer`.
- Electron 45, plain JavaScript, about 17,000 lines in 75 files, 829 Jest tests in 63 files. ESLint and Prettier are clean.
- The owner's view: the code holds junk and hacks, and the architecture drifted. Much of what looks like a hack, though, is measured behaviour. That is why this specification exists.

## Read in this order

1. [CLAUDE.md](../CLAUDE.md), formerly `working-rules.md`: how the owner wants work done.
2. [spec/01-overview.md](spec/01-overview.md): what the app does, the glossary, cross-cutting requirements and the owner's decisions.
3. The area specifications:

   - [02 Account and friends](spec/02-account-and-friends.md)
   - [03 Joining](spec/03-joining.md)
   - [04 Maps](spec/04-maps.md)
   - [05 CS2, GSI and Steam on this computer](spec/05-cs2-gsi-and-local-steam.md)
   - [06 Steam Web API](spec/06-steam-web-api.md)
   - [07 UI shell, security and updates](spec/07-ui-shell-security-and-updates.md)
   - [08 Coplay players as seeds](spec/08-coplay-candidates.md): the pool source new in 1.0

   Each one has rules with reasons, data kept, `path:line` references into the 0.9.7 code, and its smells and open questions.

4. [architecture.md](architecture.md): the layers on Tauri 2.
5. [test-plan.md](test-plan.md): test levels, must-have cases, the UI checklist, open in-game checks.
6. [migration.md](migration.md): bringing 0.9 users over; since 2026-12-15 without their data.
7. [plan.md](plan.md): the steps of the work, each with its tests.
8. [release.md](release.md): building, checking and publishing a release, with the test of the switch on a spare Windows user.

The 0.x code stays the reference. The `path:line` references point at commit `4f1b311`; later 0.x commits changed only documents. Use:

- its tests, as a catalogue of cases;
- `CHANGELOG.md`, for the history of every behaviour.

## Decided by the owner, 2026-11-07

- 1.0.0 is written from this specification, with tests from it.
- **Platform: Tauri 2**, with a Rust core and a web UI in TypeScript.
- **Repository: the same `skik4/cs2-casual-enjoyer`, rebuilt from scratch with a fresh history.** Its releases go on, so the 0.9 updater sees 1.0 (see [migration.md](migration.md)).
- **0.x is backed up**:
  - on GitHub, in the branch `legacy/electron` at `ce01fc7`, the last commit of the 0.x tree (moved there from `a5521de` on 2026-11-07, at the owner's word), and in 16 tags from `v0.3.0` to `v0.9.7` with 14 releases: there is no `v0.9.0`, and `v0.5.0` and `v0.5.1` are tags without a release;
  - on the owner's PC, in `D:\Repository\my_projects\backups\cs2-casual-enjoyer-electron\`: a git bundle of every branch and tag, made at `a5521de`, one documents-only commit before the last, and the local files git ignores, such as `dev-scripts` and the release helpers;
  - and in the old working folder `D:\Repository\my_projects\GitHub\cs2-casual-enjoyer-electron`, which stays.
- Only the Electron app matters. The Python versions of 2024 are not kept.
- The coplay players are a 1.0 feature and are not built into 0.9. Steam's "recently played with" list feeds the pool's seeds.
- The UI checklist of PR #16 becomes end-to-end tests of 1.0.

## Decided by the owner, later on 2026-11-07

- **Repository**: a fresh clone and a new branch `v1` with no history. `v1` becomes `master` at the 1.0 release, on the owner's word only, after checking `legacy/electron` and the tags on GitHub. Until then the repository's page keeps showing the working 0.9.7: the 0.9 updater reads releases, not branches, so replacing `master` early would gain nothing.
  - **Changed by the owner on 2026-11-27:** `v1` became `master` before the release, on 2026-11-28. Tools that start from the default branch, such as a subagent's own worktree, then start from 1.0, and 1.0 has a copy on GitHub. Checked first: `legacy/electron` and `master` were both at `ce01fc7`, the 16 tags were on GitHub, and neither 0.9.7 nor 1.0 reads files from `master`. The 0.9 updater reads releases, so installed copies see no change. The repository's page shows 1.0's README, which points to the releases for 0.9.7.
- **Name, identifier and folders**:
  - the product name is "Casual Enjoyer" wherever the user sees it, and the repository keeps its name: whether the 0.9 updater follows GitHub's redirect after a rename is not checked;
  - the app identifier is `io.github.skik4.cs2casualenjoyer`. It never changes after release, since Tauri names its data and WebView2 folders after it;
  - 1.0 installs per user, without administrator rights, in Tauri's default folder, never in 0.9's: by electron-builder's template, 0.9's uninstaller removes its own install folder whole (not tried);
  - the data stays in `%APPDATA%\cs2-casual-enjoyer`, set in code on purpose, so the GSI token and port, the pool and the journal stay where they are.
  - **Changed by the owner on 2026-11-08:** everything in one folder, `%LOCALAPPDATA%\Casual Enjoyer`: the program, `data` and `webview`. 1.0 brings 0.9's folder over on its first start, the GSI token and port unchanged, then removes it ([07](spec/07-ui-shell-security-and-updates. **Dropped 2026-12-15:** nothing comes over from 0.9.md), P13).
- **1.0 removes 0.9 by itself**, silently, through 0.9's own uninstaller, keeping the data folder and the GSI cfg, and only once 0.9's data has come over. Whether 1.0's installer or its first start does it is settled in the migration step, after a test on a spare Windows user. **Settled on 2026-11-08:** 1.0's installer does it, before its own shortcuts go in. The data then comes over at 1.0's first start, from where it stayed ([migration](migration.md), "Removing 0.9"). **Changed later that day:** not silently. The installer asks first, removes an install for all users too with administrator rights, and installs nothing while 0.9 stays.
- The plan of the work, [plan.md](plan.md), is approved.
- **The relaunch of 2026-11-07 waits** ([03 §4.6](spec/03-joining.md)): neither a 0.9.8 nor a fix in 1.0 for now. The rewrite comes first, and the owner decides later what to do about a connect sent while CS2 is closing. Until then the join engine keeps 0.9.7's check before a connect.

## First steps of the rewrite session, done on 2026-11-07

1. The decisions above were confirmed with the owner.
2. **Tools**, installed on 2026-11-07 at the owner's word and checked again the same evening. Nothing more was needed for Tauri.
   - Visual Studio 2022 Build Tools 17.14 with the C++ workload: MSVC 14.44, Windows SDK 10.0.26100. Installed with `winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"`. It asks for administrator rights.
   - Rust through rustup 1.29.3: rustc and cargo 1.99.1, default toolchain `stable-x86_64-pc-windows-msvc`, cargo in the user's PATH. Installed with `winget install --id Rustlang.Rustup -e`, after the Build Tools, so rustup did not offer its own Visual Studio.
   - Checked: a release build of a small program with a crates.io dependency linked and ran.
   - Already there before: WebView2 157, Node.js 24 with npm 11, Git, winget 1.29.
   - The Tauri CLI comes as a dev dependency of the project; nothing global is needed.
   - A shell opened before the install does not see the new PATH yet; open a new one, or call `%USERPROFILE%\.cargo\bin\cargo.exe` directly.
3. **Working tree**: a fresh clone of `skik4/cs2-casual-enjoyer` in `D:\Repository\my_projects\GitHub\cs2-casual-enjoyer`, on the branch `v1` with no history, renamed `master` on 2026-11-28. This folder came in as `docs/`, and `working-rules.md` as `CLAUDE.md`.

The work goes on by [plan.md](plan.md): the scaffold in the layout of [architecture.md](architecture.md), then the parts in the order below, each with its tests. The anonymised fixtures (see [test-plan.md](test-plan.md)) come with the parts that replay them.

1. settings model and stores;
2. the Steam Web API adapter;
3. user state: Steam's game log, GSI, the user's presence;
4. the join engine, with the replay tests;
5. the map finder and keeper;
6. the UI;
7. updates;
8. migration;
9. packaging.

Before release, run the in-game checks with the owner, and the whole 0.9.7 to 1.0 update path on a spare Windows user.

## Data that stays local

- The owner's real data in `%APPDATA%\cs2-casual-enjoyer` stays on the owner's PC: settings, the pool and the join journal from 2026-10-25 on. From 1.0's first start with P13 it is in `%LOCALAPPDATA%\Casual Enjoyer\data`.
  - A session may read it there with the owner's OK, for analysis or to make fixtures.
  - It must not be committed raw: the journal holds other players' ids and the owner's playing times. See [test-plan.md](test-plan.md) for anonymising.
- The tool that turned journal records into the replay fixture is `dev-scripts/journal-to-replays.cjs` in the old working folder. It is ignored by git and kept in the local backup.

## Environment of the owner's PC

As seen on 2026-11-07:

- Windows 11 Pro.
- PowerShell and Git Bash; Node.js 24.
- Steam in its default folder; CS2 in a Steam library on another drive.
- The owner often works over Remote Control. A session started from there cannot start other sessions.
