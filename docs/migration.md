# Moving users from 0.9 to 1.0

**Dropped by the owner on 2026-12-15:** 1.0 brings nothing over from 0.9. Few people have 0.9, and they set 1.0 up anew: the key, the SteamID, the friends list; the pool starts empty and GSI writes its own cfg. The data move (`adapters/src/data_move.rs`, `legacy_settings.rs`, `win/aes_gcm.rs`) is gone. 0.9's folder stays on disk untouched; the uninstaller still removes it with the data when "Delete app data" is ticked. Removing 0.9 itself and the updater path from 0.9 are not data and stay as they are. The sections on data below are history; those on the updater and on removing 0.9 still hold.

Users of 0.9.x should land on 1.0 by themselves, with their settings, their key, their friends and their pool, and without having to restart CS2 for GSI.

## What 0.9.x leaves on a machine

- **The app.** A per-user NSIS install with an uninstall entry under HKCU, made by electron-builder: product name `Casual-Enjoyer` (the program `Casual-Enjoyer.exe` and the uninstall entry), shortcuts "Casual Enjoyer", app id `cs2casualenjoyer` (`package.json`, `build`). It updates through electron-updater from the GitHub releases of `skik4/cs2-casual-enjoyer`. On each release it reads `latest.yml` and downloads the setup `.exe` with its `.blockmap`.
- **Data in `%APPDATA%\cs2-casual-enjoyer`**, kept on uninstall:
  - `settings.json`. The field list and its handling are in [02](spec/02-account-and-friends.md) and [07](spec/07-ui-shell-security-and-updates.md).
    - Two fields are credentials: `auth`, the token or key, and `fof_api_key`, the key kept for reading friends lists. On disk each is `{"encrypted": "<base64>"}`; a plain string is an older, unencrypted value.
    - The ciphertext is Electron's safeStorage. On Windows that is AES-256-GCM: the value starts with `v10`, then the nonce, the ciphertext and the tag.
    - The AES key is wrapped by DPAPI for the Windows user and stored in Electron's `Local State` file in the same folder.
    - Code outside Electron can read it: unwrap the key with DPAPI, then decrypt with AES-GCM. This was done read-only during research on 2026-11-04.
  - `gsi.json`: the GSI token and port. CS2 keeps using the cfg it read at its start, so these must stay the same, or a running CS2 stops posting until it is restarted.
  - `map-finder.json`: the pool, friends of pool players, friends of friends, Prime marks and friends lists checked, version 1. See [04](spec/04-maps.md).
  - `join-journal.log` and `join-journal.log.old`: the journal, rotated at 5 MB.
  - Chromium's own folders (cache, Local Storage and the rest). Local Storage holds one value, `app_language`; the code only ever removes `hide_privacy_warning`. Nothing there needs to come over: a language the user picked is in `settings.json` too.
- **In CS2's folder**: `game\csgo\cfg\gamestate_integration_casualenjoyer.cfg`, which names the endpoint and token.

## What 1.0 must do on its first start

1. Use the same data folder, or import from it once. Simplest: point 1.0's data directory at `%APPDATA%\cs2-casual-enjoyer`. In Tauri the default is a folder named after the app identifier, so this has to be set on purpose.
   - **Changed by the owner on 2026-11-08:** 1.0 keeps everything in one folder, `%LOCALAPPDATA%\Casual Enjoyer`. On its first start it moves its files over from 0.9's folder into `data`, brings 0.9's settings over when it has none, then removes 0.9's folder ([07](spec/07-ui-shell-security-and-updates.md), P13). The GSI token and port move unchanged, so the cfg keeps its text. Going back to 0.9 then starts from nothing.
2. Read `settings.json`.
   - Decrypt `auth` and `fof_api_key` the 0.x way.
   - A token in `auth` may be skipped, since it expires within a day anyway. A key in either field must come over.
   - Re-save everything in 1.0's own format.
   - **Built 2026-11-08** (`adapters/src/legacy_settings.rs`): on the first start, when 1.0's own `settings-v1.json` is missing, 0.9's `settings.json` is read once and written in 1.0's file; 0.9's file stays as it was. `Local State` keeps safeStorage's key sealed by DPAPI with no entropy, behind the prefix `DPAPI`; each value is `v10`, a 12-byte nonce, then AES-256-GCM ciphertext and tag, opened through Windows' own cryptography with no new library. A token comes over too, since it may still be good for hours. The tutorial counts as done, as 0.9 showed it on its own first start. `virtual_friend_ids` stays behind until the owner decides.
   - Checked read-only on the owner's data on 2026-11-08, printing shapes only: the token opened, was not expired and named the saved account; 58 friends, "Prime only" and the language came over.
   - **Changed by the owner later on 2026-11-08:** 1.0 has no fake friends, so `fake_friend_ids` stays behind too ([02](spec/02-account-and-friends.md), 15).
   - **Renamed by the owner the same evening:** 1.0's file is `settings.json` too, in 1.0's own folder. 0.9's file of that name is brought over when 0.9's folder is (step 1), and never moved or read as 1.0's ([07](spec/07-ui-shell-security-and-updates.md), P13).
3. Keep `gsi.json`'s token and port, and write the cfg only if its content differs. With the same token and port the content is the same, so a running CS2 keeps posting.
4. Import `map-finder.json` version 1.
5. Start a new journal, or keep appending to the old one: the record format should stay readable by the same analysis.

## Getting users from the old updater to 1.0

electron-updater in 0.9.x only knows the releases of `skik4/cs2-casual-enjoyer` and runs the `.exe` named in `latest.yml`. The owner decided on 2026-11-07 to keep this repository and rebuild it from scratch (see [README](README.md)), so 1.0 is published there as the next release, and 0.9.x sees it.

- The 1.0 release carries a `latest.yml` the old updater understands, next to Tauri's own update files. Its `.exe` is the new installer.
- What has to be checked is what happens when electron-updater runs a Tauri NSIS installer. It passes its own silent-install arguments and restarts the app.
  - **Read in the code on 2026-11-08** (electron-updater, `NsisUpdater.doInstall`): after the user's Yes, 0.9 runs the setup as `--updated /S --force-run`. When it installs at 0.9's quit, it runs it as `--updated /S`.
  - Tauri's installer takes `/S` and ignores the other two flags. After a silent install it starts the app only for `/R`, so 1.0's installer hooks start 1.0 for `--force-run` ([07](spec/07-ui-shell-security-and-updates.md), P11).
- Expect the new app to be installed beside the old one, since the product registry keys differ. 1.0 should then remove 0.9 through its uninstall entry, keeping the data folder.
  - **Built on 2026-11-08:** 1.0's installer does it, before its own files and shortcuts go in (07 P10, below).
- If running Tauri's installer from electron-updater does not work, a last 0.9.x release can bring users over instead: a bridging updater, or at least a footer notice with a link.
- Test the whole path on a spare Windows user before publishing, with 0.9.7's updater pointed at a local feed ([release](release.md), 3):
  - a 0.9.7 install;
  - its update offer;
  - the switch:
    - the setup asks whether to remove 0.9, in the system's language, though 0.9's updater runs it silently;
    - No: nothing of 1.0 is installed, and 0.9 stays as it was;
    - Yes: 1.0 starts once installed;
    - after an install at 0.9's quit, 1.0 does not start;
    - an install of 0.9 for all users: Windows asks for administrator rights, and declining them stops the install with its message;
  - after the switch:
    - 0.9's folder, its uninstall entry and electron-builder's key beside it are gone;
    - "Casual Enjoyer" on the desktop and in the Start menu starts 1.0;
    - the data folder and the GSI cfg are still there;
  - the first start of 1.0, empty: the first-start setup, an empty pool; a running CS2 is asked to restart once, for 1.0's own GSI cfg (since 2026-12-15).
  - Also worth a try: installing 1.0 by hand while 0.9 is open. 0.9 should close and go, and 1.0 should start from the finish page.

## Removing 0.9

Decided by the owner on 2026-11-08: **1.0's installer removes 0.9**, through 0.9's own uninstaller, before 1.0's files and shortcuts go in. Later the same day: **it asks first**, for an install for this user and for one for all users alike. No, or a removal that leaves 0.9 in place, stops the install, so 1.0 is never installed beside 0.9.

- **Why not 1.0's first start.** electron-builder's uninstaller, read in the templates 0.9.7 was built with, does two things that hurt once 1.0 is installed:
  - It deletes the shortcuts "Casual Enjoyer" on the desktop and in the Start menu. 1.0's installer puts its own at the same paths.
  - When a program named exactly `Casual-Enjoyer.exe` runs for the user, it closes every program of that name, and `taskkill` ignores case. 1.0's program is `casual-enjoyer.exe`, Tauri's default from the crate's name.
- **What the hooks do** is specified in [07](spec/07-ui-shell-security-and-updates.md), P10, and written in `app/windows/installer-hooks.nsh`. In short:
  - The hooks find 0.9 by its uninstall entry, in HKCU or in HKLM. Its name is the same on every machine: a UUID that electron-builder derives from the app id.
  - They ask, in Russian or in English. The question shows even in the silent install 0.9's updater runs.
  - On a Yes they run a copy of 0.9's uninstaller as `/S /currentuser --updated _?=<folder>`, or for an install for all users as `/S /allusers --updated _?=<folder>` with administrator rights, and wait for it to end.
  - When 0.9's entry is still there afterwards, they stop the install with a message.
- **Why not "remove it by hand, then install".** The owner asked about it. In the move from 0.9's updater, the setup it downloaded sits in a hidden cache, and 0.9's removal takes the updater with it, so the user would have to fetch 1.0 from GitHub.
- **The data.** The data folder and the GSI cfg stay. 0.9 is gone before 1.0 starts. Since 2026-12-15 1.0 brings no data over at all; before that, the move came after the removal, which changed the decision of 2026-11-07, "only once 0.9's data has come over": the data is still in place when 1.0 first starts. Going back to 0.9 means installing 0.9.7 again, and it finds its data where it was.
- **Checked:**
  - On the owner's 0.9.7, read-only on 2026-11-08: the entry's name matches the derived UUID.
  - Both hooks compile with makensis, inside the headers and macros of Tauri's template (NSIS 3.0.4.1 from electron-builder's cache, in a scratch harness). For that, the one call into Tauri's own plugin, the start after a Yes, was swapped for a stand-in, since the plugin comes only with the NSIS Tauri downloads. That line is the one Tauri's own finish page uses.
  - The harness runs the quoted-path parsing on sample entries.
  - Rust tests pin the key, the question and its stops, the flags and the start after a Yes (`app/src/installer.rs`).
  - The rest waits for the spare Windows user. Nothing was installed or removed on the owner's machine, and no message box was shown on it.
- **Not tried anywhere yet:** removing an install for all users started with administrator rights (`ExecShellWait "runas"`). It compiles, and the spare Windows user will show whether 0.9's uninstaller behaves so. **Skipped by the owner on 2026-12-15** for 1.0.0: few people have 0.9, and none is known to have installed it for all users. It stays unverified.
- **Tried on 2026-11-08 on the owner's own account**, with the signed 1.0.0 setup. The owner chose this over a spare Windows user. 0.9.7's `app-update.yml` pointed at the local feed (`scripts/serve-feed.mjs`).
  - 0.9.7's updater fetched `latest.yml`, then asked for the setup's `.blockmap`, got 404 and fell back to the whole setup, 3,712,462 bytes, as electron-updater does.
  - The question came, and the owner said Yes. 0.9's uninstall entry and electron-builder's key went, and so did its files.
  - 1.0.0 installed in `%LOCALAPPDATA%\Casual Enjoyer` and started by itself 16 s after the download.
  - Both "Casual Enjoyer" shortcuts start 1.0.
  - The data folder and the GSI cfg stayed. 1.0 went on with its settings, pool and journal.
  - Left behind:
    - 0.9's install folder, empty;
    - 0.9's updater cache, `%LOCALAPPDATA%\cs2-casual-enjoyer-updater`, about 120 MB with 0.9.7's own setup in it.
  - Not tried that day: the answer No; an install of 0.9 for all users; CS2 posting across the switch, since CS2 was closed; the install at 0.9's quit.
- **Tried again on 2026-12-15 on the owner's own account**, after the data move was dropped, with the owner's signed 1.0.0 setup built from `39c888e`. The owner's 1.0 data was copied aside first, and 1.0 was removed with "Delete app data" ticked, so that 0.9.7 met a machine without 1.0.
  - The owner installed 0.9.7 from its release, for this user, and started it once. Its `app-update.yml` pointed at the local feed.
  - 0.9.7's updater fetched `latest.yml`, asked for the `.blockmap`, got 404 and took the whole setup, 3,773,515 bytes.
  - The owner took the update and the install went through. Whether the question showed the new wording on data was not confirmed: the window was not seen.
  - 0.9's uninstall entry went. Both "Casual Enjoyer" shortcuts start 1.0.
  - 1.0.0 started by itself, empty: its settings held only the version and the tutorial flag, and there was no `friends.json`.
  - The GSI cfg in CS2's folder stayed.
  - Left behind, as on 2026-11-08: 0.9's install folder, empty; 0.9's updater cache, about 116 MB; 0.9's data folder.
  - 1.0's uninstaller with "Delete app data" ticked removed 1.0's folder, the data in it and 0.9's data folder, `%APPDATA%\cs2-casual-enjoyer`. The GSI cfg stayed.
  - The owner's data was then put back in a fresh install, and the uninstaller with the box unticked left all seven files with their sizes. A third install started on that data.
  - Not tried: the answer No; an install of 0.9 for all users (skipped by the owner); CS2 posting across the switch, since CS2 was closed; the install at 0.9's quit.

## Decided by the owner, 2026-11-07

- The same repository, rebuilt from scratch with a fresh history; 0.x is kept in the branch `legacy/electron` and its tags.
- 1.0 is "Casual Enjoyer", app identifier `io.github.skik4.cs2casualenjoyer`, installed per user in Tauri's default folder, never in 0.9's, with its data in `%APPDATA%\cs2-casual-enjoyer` ([README](README.md)). **Changed on 2026-11-08:** the data is in that same default folder, under `data` (step 1 above).
- 1.0 removes 0.9 by itself, silently, through 0.9's own uninstaller, keeping the data folder and the GSI cfg, and only once 0.9's data has come over. Whether 1.0's installer or its first start does it is settled after the test on a spare Windows user. **Settled by the owner on 2026-11-08, before that test:** the installer does it ("Removing 0.9", above).

- 1.0 writes a settings file of its own and reads 0.9's `settings.json` only to bring it over, so that going back to 0.9 still works: 0.9 could not read 1.0's encrypted values and would lose the token and the key.
  - **Changed on 2026-11-08:** the two files sit in different folders, so 1.0's is named `settings.json` as well (step 2).

## Still open

- Whether 0.9's `virtual_friend_ids`, which no code has read since `8d028f6`, comes over as fake friends ([02](spec/02-account-and-friends.md), question 35). **Decided by the owner on 2026-11-08:** it does not. Later that day fake friends left 1.0 altogether, and `fake_friend_ids` does not come over either.
