# Releasing

How a release of 1.x is made, checked and published. The rules are in [07](spec/07-ui-shell-security-and-updates.md), 10 and 11. Building, publishing and every step that installs something wait for the owner's word ([CLAUDE.md](../CLAUDE.md)).

## Before 1.0.0

- The in-game checks with the owner ([plan](plan.md), "In-game checks along the way").
- The whole path from 0.9.7 on a spare Windows user, with the files of the release candidate and a local feed ("The spare Windows user", below).
- Then the owner's word to publish.

## 1. Build

The owner builds, at the computer: the update signing key and its password never leave the owner's hands.

At the repository's root, in PowerShell:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\casual-enjoyer-updater.key"; npm run tauri build
```

- The key file is where `tauri signer generate` wrote it on 2026-11-08, `.tauri\casual-enjoyer-updater.key` in the owner's profile, with its public half `.pub` beside it.
- Tauri asks for the key's password itself (`Password:`), typed hidden.
- `tauri build` builds the page and the program, then the setup, and signs the setup. For a key that does not match the public key in `app/tauri.conf.json`, the CLI has a message that allows for changing keys, so it may not stop. Step 2 refuses such a setup either way.
- The first build downloads NSIS and Tauri's NSIS plugin from GitHub.
- Out come `target/release/bundle/nsis/Casual Enjoyer_<version>_x64-setup.exe` and its `.sig`.

## 2. The release's files

```bash
node scripts/release-files.mjs
```

This writes `target/release-files/v<version>/`, with three files ([07](spec/07-ui-shell-security-and-updates.md), P12):

- `Casual-Enjoyer-Setup-<version>.exe`, the setup under 0.9's name;
- `latest.json`, for 1.0's own updater;
- `latest.yml`, for 0.9's updater.

Before writing anything, it checks the setup as Tauri's updater will: signed by the key in the config, for this version. After writing, it checks the folder as it will be uploaded. A folder holding anything else is refused: clear it, and run the script again.

The version is the workspace's (`Cargo.toml`, `[workspace.package]`). It goes up there before a build.

## 3. The spare Windows user

The release candidate is tried without publishing it: 0.9.7's updater is pointed at a local feed that serves the folder of step 2. The owner ran it on their own account on 2026-11-08 instead, and again on 2026-12-15 for 1.0.0, without item 6: the owner skipped the install for all users ([migration](migration.md), "Removing 0.9"). The edited `app-update.yml` goes with 0.9's folder.

1. As the spare user, install 0.9.7 from its release, for this user only. Set it up, and let CS2 run once with it, so that GSI posts.
2. Close 0.9.7. In `%LOCALAPPDATA%\Programs\Casual-Enjoyer\resources\app-update.yml`, put:

   ```yaml
   provider: generic
   url: http://127.0.0.1:8765/
   updaterCacheDirName: cs2-casual-enjoyer-updater
   ```

   0.9's updater reads this file when it starts, since its code names no feed of its own.

3. Serve the folder of step 2 there, from any account on the same computer: `node scripts/serve-feed.mjs target/release-files/v<version>`. It answers this computer only, and serves the folder's files and nothing else.
4. Start 0.9.7, take the update it offers, and go through the list in [migration](migration.md), "Getting users from the old updater to 1.0":
   - the switch;
   - 0.9 gone, with its entry and shortcuts;
   - the shortcuts starting 1.0;
   - the data and the cfg kept;
   - 1.0's first start, empty (nothing comes over from 0.9 since 2026-12-15), and a running CS2 asked to restart once.
5. The uninstaller, with "Delete app data" unticked: the data folder stays. Then ticked, on a second install: the data folder goes, and the GSI cfg stays (P5).
6. Once more with 0.9.7 installed for all users (P10). The question says Windows will ask for administrator rights, and Windows does.
   - With the rights given, 0.9 goes, its shortcuts on the shared desktop and Start menu too, and 1.0 installs.
   - With the rights declined, 1.0 does not install, and the setup says why.

What this cannot reach: 1.0's own updates (U8, U9) need a second 1.x behind Tauri's endpoint on GitHub. They are first met with 1.0.1. Until then they rest on what `tauri-plugin-updater` 2.14.0's code does.

## 4. Publish

On the owner's word only: a release is public at once, and installed copies of 0.9 and 1.x pick it up.

- A GitHub release of `skik4/cs2-casual-enjoyer` with the tag `v<version>` on the commit that was built.
- Its files are the three of step 2, and nothing else.
- Published: not a draft and not a pre-release. 0.9's updater reads published releases only (U2), and Tauri's endpoint is the latest release's `latest.json`.
- Every 1.x release carries `latest.yml` too, so a 0.9 that skipped releases still moves to the newest 1.x.

## 5. After 1.0.0

- `v1` became `master` early, on 2026-11-28, after checking that the branch `legacy/electron` and the tags are on GitHub ([README](README.md)). 0.9's updater reads releases, not branches, so the switch moved no installed copy.
