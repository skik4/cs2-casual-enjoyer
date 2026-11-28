# Plan of the 1.0 work

Approved by the owner on 2026-11-07. Each step ends with its tests passing and the tree's one check (`npm run check`) clean. Commits go to the local branch `master` (named `v1` until 2026-11-28) as the work goes, each after a clean check; pushes, installer builds and releases wait for the owner's word (`CLAUDE.md`).

## Across all steps

- **The core is pure.** Events and the current time come in; state and commands go out ("ask Steam about these ids", "hand Steam this join URL", "write this journal record"). Tokio, HTTP, files and the registry live only in the adapters and the shell. A replay test feeds recorded events with their times and compares the commands; no test waits on a real clock. `core/clippy.toml` refuses clocks, files, sockets, processes, threads and the environment in the core.
- **One owner per fact**, as `docs/architecture.md` lists them. The used join tokens have one owner, so two attempts never send the same token.
- **Every rule has a test that names it**: a rule ID such as `TF-1`, or the spec's section. A script lists the rules no test names yet. It comes with the first tests of step 1.
- **The real window is never opened** without the owner's word. Checks run the app with `CASUAL_ENJOYER_DATA_DIR` set to a folder of their own and `CASUAL_ENJOYER_HIDDEN=1`, with the network and `steam://` blocked.
- **Questions go to the owner with a recommendation** when a step reaches a decision the spec leaves open.

## Steps

0. **Scaffold and documents.**
   - Cargo workspace: `core/` (`casual-core`), `adapters/` (`casual-adapters`), `app/` (`casual-enjoyer`, Tauri 2); the page in `ui/` (TypeScript and Vite). Pinned versions, one code style (rustfmt, clippy with pedantic lints and warnings as errors, ESLint with type information, Prettier), `.gitattributes` with LF.
   - The data folder: `%APPDATA%\cs2-casual-enjoyer`, or a check run's own folder. The window shows only once its page has loaded, and never in a check run.
   - Documents: the owner's decisions of 2026-11-07, the corrections found against the 0.9.7 code, this plan.
   - Tests: the data folder and the run mode. The page has none until step 6.
1. **Settings model and stores** (02 §7, 07 §7, 04 §13, 03 §13, 05 §4.1).
   - The settings model with its checks: SteamID, key, token and its expiry; patches.
   - `auth` and `fof_api_key` encrypted with DPAPI; the Maps store, version 1; the join journal with rotation; `gsi.json`.
   - Writes are atomic, and a file that cannot be read is never written over (07 §12 lost settings that way).
   - Tests: patches, a write broken off, a broken file, encryption both ways, and the store and journal cases of the 0.9.7 suite.
   - Decided on 2026-11-07: 1.0 writes a settings file of its own and reads 0.9's `settings.json` only to bring it over, so going back to 0.9 keeps working.
2. **Steam Web API adapter** (06).
   - In the core: one rich presence parser and everything derived from it: CS2, mode, protected match, join token, official server, Prime sign, score, status key.
   - In the adapter: requests of at most 100 ids, sharing of requests in flight per credential (06 found it shared across credentials), a 10 s timeout, the rest of a batch held back after 401, 403, 429 or 5xx, the turned-down credential, friends lists, summaries, vanity links.
   - Tests: recorded, anonymised Steam answers; a fake HTTP server; every error class; the parsing tables of the 0.9.7 suite.
   - With the owner's OK: read-only checks with the owner's token for the open questions of 06.
3. **User state** (05).
   - Steam and CS2 found through the registry directly, with no `reg.exe`. Steam's game log: read-back, a look once a second, processes by PID, server changes. The GSI endpoint and the cfg, written only when its text changes.
   - In the core: one owner each for whether CS2 is open, what CS2 does and where the user is; both trust rules of the log in one module (05 S6).
   - The polling planner, which also decides who asks for the user's own Steam presence (02 smell 18, 04 smell 16).
   - Tests: log lines (a reused PID, Steam restarting, an exit and a start in one look, GSI contradicting the log), GSI payloads, freshness, the cfg's exact text, the endpoint's answers and its fallback port.
   - Done 2026-11-07, but for the shell's event loop that ties these owners to the adapters: it comes with the window in step 6, since its output is what the window shows.
4. **Join engine** (03), with the replay tests.
   - The attempt as a state machine in the order of 03 §4.2; the token rule; the user's own arrival from Steam's log and its self-check; the budgets for "no answer" and "target missing"; protected matches; the check of CS2 right before each connect; the journal in 0.9.7's record shapes, with a format version added.
   - Telling CS2's processes apart by the PIDs in Steam's log, so an attempt ends with the CS2 it worked with (03 §4.6), is still open.
   - The relaunch of 2026-11-07 (03 §4.6) waited, by the owner's word on 2026-11-07, until the move to Rust was done. Decided by the owner on 2026-11-08, after Steam's records were measured to come about 2 s after CS2's process ends: right before each connect, CS2's process is checked by its PID, and one that has ended stops the connect. Holding connects on an overdue GSI heartbeat was turned down. Built the same day; not yet met in game.
   - Tests: every loop case of the 0.9.7 catalogue; both replay suites, the 2 inline recordings and the 6 of the fixture, with the same outcomes and exactly the same connects.
   - Decisions here (03 §16): whether used tokens survive the daily token renewal of the same account; whether credentials are checked before the launch offer; whether the loop stops at once for a turned-down credential; whether the join bar lists every attempt.
   - Done 2026-11-07 in `core/src/join/`: the engine, the launch wait, and every case above, the six recordings and the two inline ones included, with exactly the recorded connects.
   - Decided by the owner on 2026-11-07, as recommended: a renewal for the same account keeps the attempts and the used tokens; credentials are checked before the launch offer; a turned-down credential ends its attempts at once; the bar lists every attempt.
5. **Map finder, keeper and coplay candidates** (04, 08).
   - Sources and round order, caps and TTLs, the pool rule, servers, Prime and "Prime only", the friend check, lists read only on a click, the keeper and its polling needs, the store.
   - New: the binary coplay file, its entries tied to the user's casual matches through GSI's history, candidates for a day.
   - Tests: the map-finder and map-keeper cases of the 0.9.7 suite; the coplay parser on a synthetic file. The time tolerance for tying entries to matches is set from measurements after the owner plays, not guessed.
   - Decisions: whether pins are kept across restarts; a request budget on a key; where candidates go in the round.
   - Done 2026-11-07 in `core/src/maps/`: the finder, the friend check, the list reads, the keeper and the join targets, with the cases of 0.9.7's map-finder and map-keeper suites; the coplay file is read when it changes (checked read-only on the owner's file: 5200 bytes, 100 entries) and each read goes to the journal with how far its entries lie from the user's match ends. Tying entries to matches, and so the candidates, waits for that measurement; until then [`TIE_TOLERANCE_MS`] is none. Decided by the owner on 2026-11-07: pins last the run, as in 0.9.7; each day's requests are counted into the journal, with no limit yet; candidates go right after the seeds, before the pool.
   - Decided by the owner on 2026-11-08, after the first evening in game showed that Steam writes the coplay file during play: the players whose entries change while CS2 shows the user's casual match become seeds, each checked once. This replaced the tie by time and the day of candidates, so `TIE_TOLERANCE_MS` and the store's candidates are gone. Built the same day (08, "In 1.0").
6. **UI** (02, 03 §11, 04 §10, 05 §6 and §10, 07).
   - The window, CSP, permissions, the link allow-list, every view, English and Russian with plurals, Steam's look, the tutorial, the CS2 launch overlay. Templates escape by default.
   - Tests: views on a mocked core in both languages; both locales hold the same keys; no emoji, and every character shown is in the fonts; end-to-end tests of the PR #16 checklist.
   - Decided: Motiva Sans ships, as the owner chose on 2026-11-06 (07, V10). By the owner on 2026-11-07: the token stays in the core only; the tutorial is remembered once finished or skipped; one instance; a rotating `app.log` with redaction.
   - Built 2026-11-08:
     - `core/src/app/`: one state machine over every owner (the account, the friends and fake friends, the join starts with the credentials checked first and the launch overlay, GSI, the log, the finder and the keeper), and the snapshot the page draws, which never carries a token or a key;
     - `app/src/`: the event loop that carries the app's effects out through the adapters, the page's calls, one instance, `app.log`, the allow-list for every URL, and a check run (`CASUAL_ENJOYER_HIDDEN=1`) that writes nothing outside its folder and opens no link;
     - `ui/src/`: the 0.9.7 page in TypeScript, every view and the tutorial, with tests on a fake shell in both languages, the PR #16 checklist among them.
   - Done on 2026-11-08, what was left: the hidden run of the built app; the end-to-end run of the PR #16 checklist on the built app, 3 of 3, through `tauri-driver` and `msedgedriver`; the test that every character shown is in the fonts (V12); the launch offer's "CS2 is already running" text. The owner ran the first build that night, found four faults (Maps empty, the avatar, the footer, the overlay drawn again and again), and they were fixed the same night.
   - Decided by the owner later on 2026-11-08: 1.0 has no fake friends ([02](spec/02-account-and-friends.md), 15). Removed the same day:
     - the tab, the add box, the remove button, their texts and styles, and the bridge's commands;
     - the ids polled beside the friends, in the friends rounds and the Maps tab's alike;
     - the settings field: 0.9's list is not brought over, and 1.0's settings file loses the field at its next save.
7. **Updates** (07 §10).
   - Tauri's updater with its signed manifest, and the footer flow of 0.9.7. The update signing key is not code signing: it is made once, kept by the owner outside the repository, and must not be lost, or installed copies refuse further updates.
   - Tests: the updater's states on a fake updater; the footer flow.
   - Decision: what happens when the user says Yes during a join. **Decided by the owner on 2026-11-08:** the restart waits for the joins to end, and the notice says so.
   - The signing key: the owner makes it on 2026-11-08 or later with `npx tauri signer generate`, typing its password, and keeps it and a copy outside the repository; only its public half goes into `app/tauri.conf.json`.
   - Built 2026-11-08: the updater as a state machine in the core (`core/src/update.rs`), with every rule of 07 §10 tested, the Yes during a join included; the shell's half through `tauri-plugin-updater` 2.14.0 (`app/src/updates.rs`), registered only when `plugins.updater.pubkey` in `app/tauri.conf.json` is set, so until the key exists updates are off, as in a development run (U1); the footer's notice and the version's click, in both languages.
   - The owner made the signing key on 2026-11-08 and keeps it, with its password, outside the repository; its public half is in `app/tauri.conf.json`, checked by a test to be a minisign public key, and `bundle.createUpdaterArtifacts` is on, so an installer build signs its files.
   - Left: the release's `latest.json` with its signature (step 9); and, on the spare Windows user, whether the quiet install starts the app again after a Yes, and does not after a quit (U8, U9): Tauri's installer is not 0.9's.
   - Read in the plugin's code on 2026-11-08, in step 9: Tauri's updater adds `/R`, the restart, unless told not to, so an install at a quit would have started the app again. It is now told not to (U9). The first real meeting is the update to 1.0.1.
8. **Migration** (`docs/migration.md`).
   - 0.9's credentials decrypted (the key from `Local State` through DPAPI, then AES-256-GCM); `map-finder.json` imported; the same `gsi.json` and cfg, so CS2 keeps posting; the journal continued; 0.9 removed.
   - Tests on synthetic values encrypted with a test key, never the owner's. Then the whole path on a spare Windows user: a 0.9.7 install, its update offer, the switch, 1.0's first start with the data, CS2 still posting.
   - Decisions: how 0.9 is removed; whether `virtual_friend_ids` comes over.
   - Built 2026-11-08: 0.9's settings come over on the first start, credentials opened, tested on synthetic values and checked read-only on the owner's data. `gsi.json`, `map-finder.json` and the journal are 0.9's own files in the same folder, read as they are. Left: removing 0.9, and the whole path on a spare Windows user.
   - Decided by the owner on 2026-11-08: 1.0's installer removes 0.9, before its own files and shortcuts go in. 0.9's uninstaller deletes the shortcuts at the paths 1.0's take, and closes programs named like 1.0's, so the first start was the worse place.
   - Built the same day: the installer's hooks (`app/windows/installer-hooks.nsh`, 07 P10 and P11).
     - They remove 0.9 through a copy of its own uninstaller, with the data folder and the GSI cfg kept.
     - They start 1.0 after a Yes in 0.9's update offer.
     - Rust tests pin the key and the flags. The hooks compile with makensis in a scratch harness, with Tauri's own plugin call swapped for a stand-in.
   - Left: the whole path on a spare Windows user, with the installer of step 9.
   - Changed by the owner later on 2026-11-08: the installer asks before it removes 0.9, and removes an install for all users too, with administrator rights. No, or a removal that leaves 0.9 in place, stops the install, so 1.0 is never installed beside 0.9 (07 P10). Built the same day, with the tests updated. The hooks compile in the harness. No message box was shown on the owner's machine.
9. **Packaging and release** (07 §11).
   - A per-user NSIS installer with the decided name, identifier and folders; shortcuts; uninstalling keeps the data.
   - Release files: the installer, a `latest.yml` for 0.9's updater, Tauri's manifest and signature.
   - Checks: the installer builds, the manifests match the files, nothing unexpected is packed.
   - Before the release: the in-game checks with the owner and the whole path from 0.9.7. `v1` already became `master` on 2026-11-28 ([README](README.md)).
   - Decided by the owner on 2026-11-08:
     - Tauri's own installer pages, with the desktop shortcut chosen on the finish page and the Start menu shortcut always made (07 P1);
     - the uninstaller's "Delete app data" also deletes the app's data folder (07 P5).
   - Built the same day, without building an installer:
     - the bundle's settings: one NSIS setup, for the current user, in English or Russian by the system's language (07 P1, P2);
     - the uninstall hook for the data folder (07 P5);
     - `requireSignedVersion` for the updater (07 U2);
     - the restart left out after an install at a quit (07 U9);
     - `scripts/release-files.mjs`, which writes the three release files and checks them, signature included, as Tauri's updater will (07 P12);
     - `scripts/serve-feed.mjs`, a local feed for the spare user;
     - the procedure, [release.md](release.md).
   - Tested:
     - the config and the hooks by Rust tests;
     - the release files and the feed by script tests, now part of `npm run check`;
     - the signature check against a real signature of the Tauri CLI, made with a throwaway key.
   - Left, each on the owner's word: the first build with the signing key; the spare Windows user; the release.
   - The owner built 1.0.0 with the signing key on 2026-11-08, at commit `b7050a3`. The setup weighs 3.7 MB. `scripts/release-files.mjs` checked its signature against the config's key and version, and wrote and checked the three release files.
   - The same day the switch from 0.9.7 went through on the owner's own account, through a local feed, in place of a spare Windows user ([migration](migration.md), "Removing 0.9"). It left 0.9's empty install folder and its updater cache of about 120 MB. Still to try: the answer No, an install of 0.9 for all users, CS2 posting across the switch, and the install at 0.9's quit.
   - Decided by the owner later that day: everything in one folder, `%LOCALAPPDATA%\Casual Enjoyer`, with `data` and `webview` beside the program. 0.9's folder is brought over on the first start and then removed (07 P13). Built the same day, with tests on folders of their own. Met that evening on the owner's account, with a new signed build installed over 1.0.0:
     - the app's log says 0.9's folder came over and is gone, `settings-v1.json`, `gsi.json`, `map-finder.json`, `join-journal.log` and `app.log` moved;
     - the GSI cfg kept its text, untouched since 2026-10-25;
     - the webview's data is in `webview`. The old folder named after the identifier went to the Recycle Bin by hand, since the owner's copy had used it.
   - Decided by the owner the same evening: 1.0's settings file is `settings.json`, without `-v1`. 0.9's file of that name is brought over with 0.9's folder and never moved or read as 1.0's, and a start reads 1.0's file alone (07 P13). No copy of 1.0 was out yet, so the one file under the old name, the owner's, is renamed by hand at the next install rather than by app code.
     - Done that evening: the owner closed the app, renamed the file and installed a build of `247abc6`. Its first start read `settings.json`: the app's log names no settings problem, and the journal shows the coplay file read for the saved account and 42 requests on the saved token in the 20 s it ran. The empty `fake_friend_ids` leaves the file at its next save.

10. **The design of variant 1** ([design/plan.md](../design/plan.md)).
    - Chosen by the owner on 2026-11-26 and corrected on 11-27, after the design round of 2026-11-24 to 11-27 ([design/README.md](../design/README.md)).
    - Decided by the owner on 2026-11-27: all nine stages of that plan, the lobby included, come before the 1.0 release; the design's open questions go as it recommended.
    - Stages 1 to 6 built, reviewed against the design and committed by 2026-11-28 (`acd348a`).
    - Stage 7 built on 2026-11-28: casual's maps and their names come out of CS2's package (05 §2.1). Read on the owner's CS2 by an ignored test: 13 maps, named as the design lists them. Nothing shows the rotation yet; the lobby's chips of stage 8 will.
    - Stage 8 built on 2026-11-28: the lobby, [spec/09-lobby.md](spec/09-lobby.md). The owner answered its open points that day: a lobby attempt with nothing to join keeps the search waiting; an end by CS2 closed, a protected match, the token or Steam stops it; leaving a match for the menu makes it quiet until the next casual match. The pins and the keeper went. Tests: the lobby's rules in `core/src/lobby/tests.rs`, scenarios through the app in `core/src/app/tests.rs`, the page in `ui/src/tests/lobby.test.ts`. The journal of 0.9 and 1.0 has no lobby, so there are no replay tests over recorded data yet. Unverified in game: see 09, "Unverified in game".
    - Stage 9 built on 2026-11-28: the tutorial's eleven steps (07 §5), the lobby's controls telling the core nothing while it runs. Tests: `ui/src/tests/tutorial.test.ts`.
    - The end-to-end run of the PR #16 checklist, updated for the lobby's block and the eleven steps, passed 3 of 3 on 2026-11-28 on a hidden build of `28d7dc9` (`npm run e2e`, msedgedriver 158.0.4370.45 for WebView2 158, fetched from Microsoft at the owner's word).
    - The owner built 1.0.0 with the signing key on 2026-11-28 at `222e029`, the first build with the redesign and the lobby. The setup weighs 3.57 MiB; `scripts/release-files.mjs` checked its signature against the config's key and version, and wrote and checked the three release files. Not published; for the in-game checks.

## In-game checks along the way

After steps 3 to 5, when the owner plays: the token rule and the user's own arrival; `cs2-closed`; the team scores in casual GSI; when Steam writes the coplay file (answered 2026-11-08: during play, 08).

Read on 2026-11-25 from 1.0's journal of 2026-11-08 to 11-24, against Steam's own log:

- the token rule and the user's own arrival (03 §16). The wrong skips it showed led to the change of 03 §5.2 that day, which waits for the owner's next games;
- `cs2-closed`: met once, and it held;
- how many coplay seeds Steam gives (08).

The team scores stay open: the journal does not record them.
