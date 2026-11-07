# Moving users from 0.9 to 1.0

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
2. Read `settings.json`.
   - Decrypt `auth` and `fof_api_key` the 0.x way.
   - A token in `auth` may be skipped, since it expires within a day anyway. A key in either field must come over.
   - Re-save everything in 1.0's own format.
   - **Built 2026-11-08** (`adapters/src/legacy_settings.rs`): on the first start, when 1.0's own `settings-v1.json` is missing, 0.9's `settings.json` is read once and written in 1.0's file; 0.9's file stays as it was. `Local State` keeps safeStorage's key sealed by DPAPI with no entropy, behind the prefix `DPAPI`; each value is `v10`, a 12-byte nonce, then AES-256-GCM ciphertext and tag, opened through Windows' own cryptography with no new library. A token comes over too, since it may still be good for hours. The tutorial counts as done, as 0.9 showed it on its own first start. `virtual_friend_ids` stays behind until the owner decides.
   - Checked read-only on the owner's data on 2026-11-08, printing shapes only: the token opened, was not expired and named the saved account; 58 friends, "Prime only" and the language came over.
3. Keep `gsi.json`'s token and port, and write the cfg only if its content differs. With the same token and port the content is the same, so a running CS2 keeps posting.
4. Import `map-finder.json` version 1.
5. Start a new journal, or keep appending to the old one: the record format should stay readable by the same analysis.

## Getting users from the old updater to 1.0

electron-updater in 0.9.x only knows the releases of `skik4/cs2-casual-enjoyer` and runs the `.exe` named in `latest.yml`. The owner decided on 2026-11-07 to keep this repository and rebuild it from scratch (see [README](README.md)), so 1.0 is published there as the next release, and 0.9.x sees it.

- The 1.0 release carries a `latest.yml` the old updater understands, next to Tauri's own update files. Its `.exe` is the new installer.
- What has to be checked is what happens when electron-updater runs a Tauri NSIS installer. It passes its own silent-install arguments and restarts the app.
- Expect the new app to be installed beside the old one, since the product registry keys differ. 1.0 should then remove 0.9 through its uninstall entry, keeping the data folder.
- If running Tauri's installer from electron-updater does not work, a last 0.9.x release can bring users over instead: a bridging updater, or at least a footer notice with a link.
- Test the whole path on a spare Windows user before publishing:
  - a 0.9.7 install;
  - its update offer;
  - the switch;
  - the first start of 1.0 with the imported data;
  - CS2 still posting without a restart.

## Decided by the owner, 2026-11-07

- The same repository, rebuilt from scratch with a fresh history; 0.x is kept in the branch `legacy/electron` and its tags.
- 1.0 is "Casual Enjoyer", app identifier `io.github.skik4.cs2casualenjoyer`, installed per user in Tauri's default folder, never in 0.9's, with its data in `%APPDATA%\cs2-casual-enjoyer` ([README](README.md)).
- 1.0 removes 0.9 by itself, silently, through 0.9's own uninstaller, keeping the data folder and the GSI cfg, and only once 0.9's data has come over. Whether 1.0's installer or its first start does it is settled after the test on a spare Windows user.

- 1.0 writes a settings file of its own and reads 0.9's `settings.json` only to bring it over, so that going back to 0.9 still works: 0.9 could not read 1.0's encrypted values and would lose the token and the key.

## Still open

- Whether 0.9's `virtual_friend_ids`, which no code has read since `8d028f6`, comes over as fake friends ([02](spec/02-account-and-friends.md), question 35). **Decided by the owner on 2026-11-08:** it does not.
