# 02 Account and friends

Behaviour specification for CS2 Casual Enjoyer 1.0.0: the Steam account the app runs on (SteamID, web token or API key), how it is checked, kept and refreshed, the friends list with its rows and states, manually added Steam IDs ("fake friends", 0.9.7 only: 1.0 has none, section 15), the account panel and bar, and the notifications these raise.

Written 2026-11-07 from the 0.9.7 tree (master at `4f1b311`), its Jest tests, `CHANGELOG.md`, the commit messages cited and the project's memory notes of measured facts and user decisions (`casual-map-finder-research.md`, `steam-token-automation.md`, `no-extra-setup.md`, `steam-ui-style.md`, `v1-rewrite-plan.md`, `one-answer-per-fact.md`). Where a note and the code differ, the code is described and the difference is said.

## How to read this

- Rules are requirements, independent of Electron or Tauri. "Now:" names the current mechanism as evidence only.
- Each rule has an ID (`TF-1`, `AR-4`, ...) for tests to cite.
- `path:line` points into the 0.9.7 tree. Tests are cited as `file` "test name".
- **Measured** marks an observation from live use, with its date. **Decision** marks the user's choice, with its date.
- Placeholders stand for real values: `<SteamID64>`, `<token>`, `<key>`. This document holds no real IDs or credentials.
- Out of scope, covered by other spec documents: what a join does once started (the join loop, the "missing" minute, the join bar), the encryption of stored credentials, the Maps tab, the tutorial, GSI and whether CS2 is open.

## Behaviour that must survive

Each of these looks like a workaround but answers a measured problem or a decision:

- A paste replaces the token field's whole value (TF-1): the masked field held the old token, and the paste landed beside it.
- A fresh token for the saved account is saved the moment it is pasted (SV-2): before, a restart brought back a token that had expired days earlier.
- The daily renewal needs no click on Load (ST-3): paste, and the list comes back by itself.
- A credential Steam turned down stops background polling until it is replaced or answered again (section 6): an expired token kept failing every 3 s overnight.
- A reload of the same account keeps running joins (LD-8): a reload once ended two attempts waiting on a full server.
- Minimize and restore come from the window system, not from page visibility (AR-7): the page stays "visible" because background throttling must stay off for joins.
- A friend whose join runs stays listed after leaving casual (FL-3), and a friend on the user's server is shown but blocked (RW-7, decision 2026-11-03).
- A token's 401 on the friends list means the token, a key's 401 means a private list (LD-7).

## Terms

- **SteamID64**: a Steam account id, 17 decimal digits.
- **Token**: the Steam Web API access token (a JWT) that Steam's store showed on its token page until 2026-12-01/02 ([research](../research/2026-12-steam-token-source.md)). **Key**: a Steam Web API key, 32 letters and digits. **Credential**: either.
- **Account in use**: the SteamID and the credential as the account fields hold them right now (trimmed, the token taken out of pasted JSON).
- **Saved account**: `steam_id` and `auth` in the settings file.
- **Friends list**: `friends_ids`, the confirmed Steam friends at the last successful load. In 1.0 it is kept with the saved account's `steam_id` in `friends.json`, beside the settings, so deleting the settings loses only the credentials and the choices ([07](07-ui-shell-security-and-updates.md) S11, 2026-12-15).
- **Fake friends**: SteamID64s the user tracks by hand, `fake_friend_ids`. 0.9.7 only.
- **Custom friends**: 1.0's SteamID64s the user adds by hand, `custom_friends_ids`; they count as friends everywhere (section 15, CF-4).
- **In casual**: rich presence `game:mode` is `casual` and `game:state` is neither empty nor `lobby` (`src/steam/rich-presence.js:144-149`).
- **Free slot / joinable**: in casual on one of Valve's servers (RW-10, 1.0) and rich presence `connect` matches `GC_CONNECT`, a single `+gcconnect` value with nothing riding along (`src/steam/rich-presence.js:124-128`, `156-160`).
- **Round**: one auto-refresh cycle of Steam requests and a redraw.

## Constants

| Name                                      | Value                                 | Code                                       | Reason given                                                                                             |
| ----------------------------------------- | ------------------------------------- | ------------------------------------------ | -------------------------------------------------------------------------------------------------------- |
| `AUTO_REFRESH_INTERVAL_MS`                | 3000 ms                               | `src/shared/constants.js:7`                | None recorded; present since the first commit (2025-05-28).                                              |
| `AUTO_REFRESH_START_MS`                   | 500 ms                                | `src/shared/constants.js:8-10`             | "No reason for the wait is recorded."                                                                    |
| `TUTORIAL_TIMING.AUTO_REFRESH_RESTORE_MS` | 500 ms                                | `src/ui/tutorial/tutorial-timing.js:12-14` | "ensure tutorial cleanup is complete"                                                                    |
| `EXPIRY_WARNING_MS`                       | 60 min                                | `src/ui/account-view.js:7-10`              | When the bar calls a token expiring.                                                                     |
| `CLOCK_MS`                                | 60 s                                  | `src/ui/account-view.js:12-15`             | How often the bar rechecks the time left.                                                                |
| `REMOVE_CONFIRM_MS`                       | 3000 ms                               | `src/ui/fake-friends-view.js:19-22`        | Window for the confirming second click.                                                                  |
| `REQUEST_TIMEOUT_MS`                      | 10 s                                  | `src/shared/constants.js:32-35`            | Steam answers in well under a second; this only ends a stuck request, which counts as failed.            |
| Ids per presence request                  | 100                                   | `src/steam/steam-api-client.js:58-65`      | URL length. **Measured** 2026-10-30: 101-200 ids return an empty answer, 250 or more HTTP 400, POST 405. |
| Batch window                              | 10 ms                                 | `src/steam/steam-api-client.js:52`         | Calls in one tick share a request, so the user's own presence rides with the friends'.                   |
| Presence cache                            | 100 ms                                | `src/steam/steam-api-client.js:53-56`      | Half the join loop's 200 ms pause.                                                                       |
| `STEAM_ID`                                | `/^\d{17}$/`                          | `src/shared/constants.js:150`              |                                                                                                          |
| `API_KEY`                                 | `/^[A-Z0-9]{32}$/i`                   | `src/shared/constants.js:151`              |                                                                                                          |
| `WEB_API_TOKEN`                           | `/^[\w-]+\.[\w-]+\.[\w-]+$/`          | `src/shared/constants.js:152`              | JWT shape only.                                                                                          |
| `GC_CONNECT`                              | `/^\+gcconnect[A-Za-z0-9:_-]{1,64}$/` | `src/shared/constants.js:153-155`          | Nothing else may ride into CS2's launch arguments.                                                       |

## 1. Credentials: token or API key

The user pastes one credential into one field. The panel and the help recommend the token.

**1.0 (owner, 2026-12-15): the key first.** Steam's pages have given no token since 2026-12-01/02, and every way to one left is a login cookie or a refresh token, which the app does not ask for ([research](../research/2026-12-steam-token-source.md)). The setup, its help and the notices lead to the key page; the field still takes a token, should Steam show one again.

- **CR-1 Accepted forms.** The field may hold everything Steam's token page shows (JSON with `data.webapi_token`), a bare token, or a key. Extraction, in order: JSON with `data.webapi_token` gives that token; anything else is taken as it is, trimmed (`src/utils/validators.js:49-85`). Tests: `validators.test.js` "takes the token out of the JSON Steam shows", "passes a bare token or key through".
  - **1.0 (owner, 2026-12-15): the key page whole.** After the JSON, text with a space in it that holds exactly one run of 32 hex digits standing alone gives that key. A run stands alone when it is bounded by anything but ASCII letters, ASCII digits, `_`, `-` and `.`; the same key twice counts once. Ctrl+A and Ctrl+C on `steamcommunity.com/dev/apikey` copy the page with its one key after "Key:" (**measured** on the client's cached page, 2026-12-15). Text with no space, or with two different such runs, is taken as it is. A login cookie, `<steamid>||<jwt>`, is neither a key nor a token, so it is not taken: the app asks for no web session. The Maps tab's list key (04 §9.3) is read by the same extraction, so the key page copied whole works there too. _Test_: `core/src/credential.rs` "takes the one key out of the key page copied whole", "takes no key out of a page with two keys, a run in a word or text with no space", "a login cookie is no credential".
- **CR-2 Kinds.** A key is 32 letters and digits, case-insensitive. A token is three dot-separated runs of word characters and dashes. The field is valid when it holds a key, a token, or JSON around a token (`src/utils/validators.js:122-133`). Tests: "isApiKey and isWebApiToken tell keys and tokens apart", "validateApiAuth accepts a key, a token or the JSON around a token".
- **CR-3 Token contents.** The middle part is base64url JSON: `sub` is the account's SteamID64, `exp` the expiry in Unix seconds. Signature and audience are not checked. A token-shaped string whose middle part does not decode has no token info (`src/utils/validators.js:94-113`). Tests: "reads the SteamID and expiry", "decodes base64url payloads that plain base64 cannot", "returns null for anything that is not a token".
- **CR-4 Endpoints by kind** (`src/steam/api-config.js:19-56`, `84-89`). A token goes as `access_token`, a key as `key`.
  - Friends list: token `IFriendsListService/GetFriendsList/v1`; key `ISteamUser/GetFriendList/v1` with `relationship=friend`.
  - Names and avatars: token `ISteamUserOAuth/GetUserSummaries/v1`; key `ISteamUser/GetPlayerSummaries/v2`.
    - **1.0:** neither is called; `GetPlayerLinkDetails` carries the name and the picture of every account ([06 §9](06-steam-web-api.md)).
  - Presence: `IPlayerService/GetPlayerLinkDetails/v1` for both. Profile links: `ISteamUser/ResolveVanityURL/v1` for both.
- **CR-5 No Steam login.** The app never signs in to Steam and never handles a password or Steam Guard code. The credential arrives only by paste or typing. **Decision** 2026-11-06: the user declined both researched ways to avoid the daily paste ("нет, не надо"): QR login through the Steam mobile app, and automating Ctrl+A/Ctrl+C on Steam's page. Ruled out earlier: login in an embedded browser (its cookie jar sits in plain text), password login, and lifting the local Steam client's credentials. Do not build these unless the user brings the daily paste up (`steam-token-automation.md`).
- **CR-6 The only setup.** The credential (and, for a key, the SteamID) is all a player sets up: no launch options, nothing else. **Decision** 2026-10-26/30 (`no-extra-setup.md`): some players already balk at getting a token or key.
- **CR-7 Never logged.** Request URLs are logged with `key=***` and `access_token=***` (`src/steam/steam-api-utils.js:49-51`, `src/steam/api-logger.js:18-41`). The settings store logs field names, never values (`src/main/settings-store.js:131-139`).

Why, **measured** 2026-11-04 ("Token against key" in `casual-map-finder-research.md`):

- The token is a JWT for the audiences client and web, lives 24.2 h, and carries the user's IP address.
- The token read the user's own friends list while it was private (67 friends); the key got HTTP 401 on the same list. A token user may keep the list private; a key user must make it public for every load.
- `GetPlayerLinkDetails` answered the key exactly as it answered the token.
- The key is limited to 100,000 calls a day by Steam's terms.
- With the token, `GetPlayerSummaries` answered HTTP 400; the app uses `ISteamUserOAuth/GetUserSummaries` with a token instead (CR-4).

Texts: `account.panelIntro` ("Needed about once a day: a Steam token lives for about 24 hours. Your friends load by themselves."), `help.apiKey.*` (section 17).

## 2. The token field and the paste rule

The user sees one masked field in step 2 of the panel: password type, no autocomplete, no spellcheck (`index.html:126-133`). At start it holds the saved credential, which the mask hides.

**Decision (owner, 2026-11-07), 1.0:** the saved token or key stays in the core and never comes back to the page. The field starts empty, and its placeholder names the credential saved: its kind, and a token's expiry. What the user types or pastes goes to the core, which extracts, checks and keeps it; an empty field leaves the saved credential in use.

- **TF-1 A paste replaces.** A paste whose text, trimmed, is not empty replaces the field's whole value with that trimmed text, then runs TF-3. A paste with no text, only whitespace, or no clipboard text is left to the default behaviour (`src/core/app-input-manager.js:158-173`). Tests: `app-input-manager.test.js` "a paste replaces the saved token instead of joining it", "pasting the saved credential again changes nothing", "a paste without text is left to the browser".
  - Why: commit `7654b39` (2026-11-07, shipped in 0.9.6). The field keeps the saved token, expired ones included, and masks it, so the old value cannot be seen. Ctrl+V put the new token at the caret beside the old one, and the user had to delete the old one by hand before every paste. The field only ever holds one credential, pasted whole.
- **TF-2 The keyboard waits in the field.** "Open in Steam" (step 1) moves the keyboard focus to the token field, so Ctrl+V works the moment the user comes back from Steam (`src/ui/account-view.js:62-66`). The Account button opens the panel and does the same (`src/ui/account-view.js:55-61`). Test: `account-view.test.js` "Open in Steam leaves the keyboard in the token field for the paste".
- **TF-3 On every change** of the field, typed or pasted, in this order (`src/core/app-input-manager.js:129-156`):
  1. Extract the credential (CR-1).
  2. Compare it with the previous one: the last value this handler saw or, before the first change of the run, the saved `auth` (extracted). Only a different value ends all running join attempts. Reformatted JSON, the bare token of the same JSON, and surrounding spaces count as the same. Why (code comment): the handler runs on every keystroke, and at startup the field is filled from settings without a change event while running joins use that value. Tests: "first edit that keeps the saved key does not reset joins", "changing the key resets joins once", "typing that leaves the extracted value unchanged does not reset", "typing into an empty field compares against saved settings".
  3. If the credential is a token that names a SteamID, write that SteamID into the SteamID field ("a token carries its SteamID: fill it in rather than ask for it").
  4. Validate the inputs (section 4).
  5. Save the token if it is a fresh token for the saved account (SV-2). Nothing waits for the save.
  6. **1.0:** save the key if Steam has answered it and the account in use is the saved one (SV-6). This step also runs on every change of the SteamID field.
- **TF-4** A join attempt keeps the account and credential it started with; only step 2 above ends it when the credential changes (`src/game/join-manager.js:401-408`).
- **TF-5 (1.0)** A new credential ends running joins only when it is for another account. A token renewed for the same account, or a key for the same SteamID, keeps them and the tokens they sent, and they go on with the new credential ([03](03-joining.md), 9). **Decision** 2026-11-07: the daily renewal had made new attempts send again tokens CS2 refused minutes before.

Edge cases:

- Pasting the saved credential again changes nothing: no reset, no save.
- Pasting the JSON of an expired token: the field turns yellow, nothing is saved, Load stays disabled (section 5).
- Typing a key character by character: each keystroke is a new value, so each resets joins (harmless after the first) and the background refresh asks Steam with the partial text (see Smells).

Texts: `account.step1`, `account.openInSteam`, `account.step1Hint` ("The page may look black, that is fine."), `account.step2`, `account.step2Hint` ("Ctrl+A, Ctrl+C on the Steam page, then Ctrl+V in the field.").

## 3. The SteamID

Step 3 of the panel. Its title says where the SteamID comes from; the input row is visible only for a key.

- **SI-1** The SteamID in use is the SteamID field's trimmed value (`src/core/app-input-manager.js:53-56`). With a token the field is filled from the token's `sub` (TF-3 step 3) and stays hidden; with a key the user enters it.
- **SI-2** Valid means exactly 17 digits (`src/utils/validators.js:16-19`). Test: `validators.test.js` "validateSteamId accepts 17 digits only".
- **SI-3 Step title** (`src/ui/account-view.js:227-247`): a token with a SteamID gives `account.steamIdFromToken` ("SteamID taken from the token: {steamid}"); otherwise a key gives `account.steamIdForKey`; otherwise `account.steamIdPending`. The input row shows only for a key. The step's number "3" becomes a drawn check once the SteamID is valid. Test: `account-view.test.js` "the SteamID step: read from a token, typed in for an API key".
- **SI-4 Pasting a profile link** into the SteamID field (`src/core/app-input-manager.js:71-124`). Only text containing `steamcommunity.com` is handled; any other paste behaves as usual.
  - `/profiles/<17 digits>` puts those digits in the field and validates.
  - `/id/<name>` needs a credential in the token field, else error `validation.vanityNeedsAuth`. While Steam resolves the name the field shows `validation.vanityResolving` and is disabled. A SteamID found replaces the field and hides the notification. No SteamID restores the previous value and shows `validation.vanityNotResolved`. The field is re-enabled and validated in every case.
  - Any other `steamcommunity.com` link gives `validation.unrecognizedSteamUrl`.
  - Tests: `validators.test.js` "reads a SteamID64 profile link", "reads a vanity profile link", "rejects other links".
- **SI-5** The "SteamID64" link beside the field opens the SteamID help card (section 17) instead of its own target (`src/core/app.js:126-133`).
- **SI-6 Who reads the SteamID in use:** the friends load (LD-1), the user's own presence (UL-1), the account bar's profile (AP-8), a join attempt at its start (`src/core/app.js:192-198`), GSI's "CS2 on another account" check (`src/core/app.js:228-232`), the Maps tab (`src/core/app.js:236-246`) and the fake friends' own-ID check (FF-1). A change of the SteamID field alone does not end running joins; only a credential change (TF-3) or a load for another account (LD-8) does.
- **SI-7 The SteamID from Steam on this computer** (1.0, owner, 2026-12-15).
  - **When:** the field holds a key, the SteamID field is empty, and no account is saved, so the account in use has no SteamID.
  - **Then:** the core asks the shell for the account Steam last signed in with on this computer. If an account comes back while the field is still empty and still holds a key, the SteamID field takes it, as a resolved profile link does (SI-4). The user may change it.
  - **The source:** Steam's `config/loginusers.vdf`, a file Steam writes on its own. Its one account; of several, the one marked `MostRecent` "1"; else the one with the latest `Timestamp`; else none. The owner's file (**measured** 2026-12-15) holds one account and no `MostRecent` key. The file is read when asked, not at the start, so an account switched since then counts.
  - **One answer:** GSI's `provider.steamid` is not used here. It exists only while CS2 runs, and the setup comes before; it stays the source of "CS2 on another account" ([05](05-cs2-gsi-and-local-steam.md)). The token's `sub` still names the account of a token (SI-1).
  - **Why:** a key does not name its account, and asking players for a SteamID64 was the step they found hardest after the key itself.
  - _Test_: `core/src/app/tests.rs` "a pasted key with no saved account takes the account steam last signed in with", "steams account fills nothing the user typed, a token or a saved account already names"; `core/src/keyvalues/tests.rs` "the account steam last signed in with is the only one, else the most recent, else the latest"; `ui/src/tests/account.test.ts` "puts the steamid the core fills into the field".

## 4. Validating the inputs

Runs at startup once the fields are filled, on every SteamID input, after every token-field change, after a profile link resolves, and after a successful load (`src/core/app.js:105-124`, `346-349`; `src/core/app-input-manager.js:90`, `121`, `154`; `src/core/app-friends-manager.js:328`).

In this order (`src/core/app-input-manager.js:211-303`):

- **VA-1** Compute: the SteamID is valid (SI-2); the credential is valid (CR-2); the saved account is complete (saved settings hold both `steam_id` and `auth`).
- **VA-2** The token whose expiry counts: the token in the field (bare or in JSON); only when the field holds no token, the saved `auth` if that is a token. Expired means `exp * 1000 < now`.
- **VA-3** Load is enabled when ((SteamID valid and credential valid) or saved account complete) and the token of VA-2 has not expired.
- **VA-4** SteamID field: valid is green, non-empty and invalid is red, empty is neutral.
- **VA-5** Token field, only when not empty: invalid is red; valid but expired is yellow; valid is green (`css/forms.css:35-79`).
- **VA-6** Hand the account view its facts: `steamId`, `validSteamId`, `auth`, `validAuth`, `isKey`, `tokenInfo`, `tokenExpired`, `hasFriends` (a friends list is loaded) (`src/shared/types.js:40-50`).
- **VA-7** Offer the startup refresh (ST-2); after it has started once this does nothing.

## 5. Token expiry

The user sees the expiry in the account bar: "Token valid until DD.MM, HH:MM", in the last hour a yellow "Token expires in N min", afterwards a red "Token expired, get a new one". The last two are clickable and open the panel. An expired token found at validation forces the panel open with a yellow field and Load disabled.

- **EX-1** Expiry comes from the token's `exp` alone; nothing asks Steam about it. A key has none: the bar shows `account.apiKey` in the ok state.
- **EX-2 Bar text** by time left (`src/ui/account-view.js:190-221`):
  - a credential Steam turned down overrides everything (RJ-3);
  - no time left (`<= 0`): state expired, `account.tokenExpired`;
  - under 60 minutes: state warn, `account.tokenExpiresIn` with minutes = max(1, round(left / 60,000));
  - otherwise: state ok, `account.tokenValidUntil` with the expiry as "DD.MM, HH:MM", two digits each, local time, the same format in both languages (`src/ui/account-view.js:17-27`).
  - Tests: `account-view.test.js` "a working account shows the bar: name, avatar and the token's expiry", "the token is called out in its last hour and once it has expired".
  - **1.0, variant 1 (stage 6 of design/plan.md):** the line is the Account tab's token line (AP-7). Its state is the core's answer alone (`core/src/app/account.rs`, `Expiry`), sent as the snapshot's `state`; the page words it and never decides it. The Account tab's dot and the expiry's notices (NT-2) read the same answer. _Test_: `core/src/app/account/tests.rs` "a tokens time is fresh then its last hour then expired and changes at two moments"; `ui/src/tests/views.test.ts` "words the core's state of the token, and colours its dot green, yellow or red".
- **EX-3** The bar re-evaluates every 60 s from the last facts; the clock starts with the first facts that carry a token and runs for the rest of the run (`src/ui/account-view.js:90-92`). It changes the bar only. The forced panel, the Load button and the field colour change at the next validation (section 4).
  - **1.0, variant 1 (stage 6):** the core wakes at the two moments the state changes, the first millisecond with under an hour left and the expiry, so no snapshot carries a stale state; the page's 60 s re-evaluation only counts the last hour's minutes again, on the token line and in `notice.tokenSoon`. 1.0 had woken at exactly an hour before the expiry, when the state was still ok, so the core's own state turned yellow only at the next wake for something else. _Test_: `core/src/app/tests.rs` "a tokens last hour is told once as it begins and its expiry takes its place"; `ui/src/tests/account.test.ts` "counts the last hour's minutes down every minute, the state the core's".
- **EX-4** An expired token at validation: the panel is open with no Close (AP-1), Load is disabled (VA-3), the field is yellow (VA-5), the startup refresh does not start (ST-2), the profile is not asked for (AP-8), and the token is not saved (SV-2).
- **EX-5** When the token expires while the app runs, the bar says so within a minute. The next background round gets a 401 or 403 from Steam, which marks the token turned down (section 6), so the bar soon reads `account.tokenRejected` instead and polling pauses until a new token is pasted. While the window is minimized no round runs, so the bar keeps saying expired.

Why: the token is the daily event (**measured** lifetime 24.2 h, 2026-11-04); the panel is built around renewing it.

Texts: `account.tokenValidUntil`, `account.tokenExpiresIn` ("Token expires in {minutes} min"), `account.tokenExpired`, `account.apiKey`.

## 6. Credentials Steam turned down

- **RJ-1** A 401 or 403 answer to a call that any valid token or key may make, presence (`GetPlayerLinkDetails`) or names and avatars (`GetPlayerSummaries`/`GetUserSummaries`), marks that exact credential as turned down. An OK answer to such a call made with it clears the mark (`src/steam/steam-api-client.js:13-20`, `382-390`; `src/steam/credential-state.js:22-48`).
  - **1.0:** presence is the one such call, since 1.0 calls no summaries method ([06 §8, §9](06-steam-web-api.md)).
- **RJ-2** The friends list call does not mark: there a 401 with a key means a private list, not a bad key (LD-7).
- **RJ-3** While the credential in the field is marked: background rounds skip (AR-4); the bar shows `account.tokenRejected` or `account.keyRejected` in the expired look, clickable (`src/ui/account-view.js:191-198`); the Maps tab skips too (Maps spec). The bar redraws the moment a mark is set or cleared (`src/ui/account-view.js:79`).
- **RJ-4** The mark ends when another credential is entered (a different string is not marked) or when a call made with the marked one is answered: the reload the user asks for (its presence request is always sent), the immediate fetch of any auto-refresh start (AR-1), or a profile request. Tests: `steam-api-batching.test.js` "a 401 marks the credential turned down, and an answer takes it back", "another credential is not held back by one Steam turned down"; `app-friends-refresh.test.js` "pauses while Steam turns the credential down, and goes on with a new one"; `account-view.test.js` "a token or key Steam turned down is called out until Steam takes it again".
- **RJ-5** Marks live in memory for the run; a restart forgets them and costs one failing request.
- **RJ-6** A 401, 403, 429 or 5xx on one chunk of a presence batch leaves the chunks after it unsent; their ids stay unanswered and the next round asks again (`src/steam/steam-api-client.js:22-30`, `343-353`). Test: `steam-api-batching.test.js` "an HTTP %s stops the rest of the batch, its ids left unanswered".

Why: commit `d31a083` (2026-11-03). A token that expired overnight kept the friends refresh sending a failing request every 3 seconds, and the Maps tab 30 every 30 seconds, until a new one was pasted; polling on with it only spends Steam's daily allowance on failures (`src/steam/credential-state.js:4-11`).

Texts: `account.tokenRejected` ("Steam turned the token down, get a new one"), `account.keyRejected`.

## 7. Saving and checking the account

- **SV-1 Checked by use.** The account and credential are saved when Steam has answered the friends list request for that SteamID with that credential (LD-6). The only local checks are the formats (CR-2, SI-2) and the token's expiry. **1.0:** SV-2, SV-5 and SV-6 save a credential with no load.
- **SV-2 A fresh token for the saved account is saved at once**, when all of these hold, in order (`src/core/app-input-manager.js:175-206`): the field holds a token with token info; the saved settings have a `steam_id` and it equals the token's SteamID; the token has not expired (`exp * 1000 > now`); it differs from the saved `auth` (extracted). Then `{auth: <token>}` is written and the merged settings become the saved account. A failed write is logged only.
  - Tests: `app-input-manager.test.js` "a fresh token for the saved account is kept at once", "a token for another account waits for that account's friends list", "neither an expired token nor the one already saved is written".
  - Why: commit `68b063d` (2026-11-03). A new token used to be kept only by the next friends reload, so the settings file held a token that had expired days before (the research note names one that expired on 2026-10-30), and a restart brought it back.
- **SV-3** A token for another account is not saved until that account's friends list loads, so the saved account and its friends list always belong together. A key is no account's own: while another SteamID is in use it is not saved, and it is saved once the saved SteamID is in use again (SV-6) or by the other account's load.
- **SV-4** Never saved: an expired token, a credential that only passed the format check, a key Steam has not shown it knows (SV-5, SV-6).
- **SV-5 A key Steam knows is saved even when the list is private** (owner, 2026-12-15).
  - **When:** the load of LD-6 asked with a key, and Steam answered `PRIVATE_FRIENDS_LIST`.
  - **Why the 401 proves the key:** it means Steam knows the key; a made-up key gets 403 (LD-7, **measured** 2026-11-03). So the key counts as checked by use (SV-1), and the load ends as LD-6's success, with these differences:
    - **The friends list.** It stays as it was when the SteamID is the saved one. For another SteamID it is empty, since a key cannot read a private list.
    - **The privacy notice** (NT-6) stays, so the user knows the list was not read.
  - **Why the rule changed:** until then such a key was never saved. It worked for the run, and a restart asked for the credential again (the owner's app log, 2026-12-14). Steam's token page has given no token since 2026-12-01/02, which left the key as the only credential that lasts.
- **SV-6 A key Steam answers for the saved account is saved at once** (owner, 2026-12-15).
  - **When**, all of these:
    - the field holds a key;
    - the account in use (SI-1) is the saved one;
    - the key differs from the saved `auth`;
    - Steam has answered a request made with that key with a 2xx: any method, the presence of friends or servers included;
    - Steam has not turned the key down since (06 §8).
  - **Then** `auth` becomes the key and the settings are written, as SV-2 does for a token. The saved SteamID and friends list stay.
  - **Why a 2xx proves the key:** Steam answers a made-up key with 401 on `GetPlayerLinkDetails` and 403 on `ResolveVanityURL` and the friends lists, never with a 2xx (**measured** 2026-12-15, [06](06-steam-web-api.md) §1). So any 2xx proves the key, as a friends list does (SV-1). The client tells the core of each credential's first 2xx of the run (06 §8).
  - **While another SteamID is in use** the key waits (SV-3), so the saved account and its friends list belong together.
  - **Why:** a key pasted for the saved account worked at once, for presence, servers and the profile, with no load needed. Until a load, though, nothing saved it, and a restart brought back the token that had expired (the owner's app log and join journal, 2026-12-15: two runs with 2 and 58 requests on the key, then one on the old token, which Steam turned down).

**Stored.** `%APPDATA%\cs2-casual-enjoyer\settings.json` (Electron's userData; `src/main/main.js:15`), one JSON object owned by the main process.

- The UI sends patches. A key set to null is removed, any other value replaces the stored one, keys not in the patch stay. Patches apply one at a time on top of the file. The answer is the merged settings, or null when the write failed. Reading a missing or broken file gives null (`src/main/settings-store.js:50-91`). Tests: `main-settings.test.js` "merges a patch into what is stored", "a null field removes it", "patches sent at the same time all land", "a failed write reports null and does not block later patches", "a broken file reads as no settings and is reported", "reads nothing when there is no file yet, without an error".
- Fields of this part:

| Field             | Shape                                                          | Written by               | Read by                                     |
| ----------------- | -------------------------------------------------------------- | ------------------------ | ------------------------------------------- |
| `steam_id`        | string, SteamID64                                              | a load (LD-6)            | startup, SV-2, FF-1, UL-1                   |
| `auth`            | string: a bare token or a key, never the JSON                  | a load, SV-2, SV-5, SV-6 | startup (fills the field), VA-1, VA-2, TF-3 |
| `friends_ids`     | array of SteamID64 strings, confirmed friends in Steam's order | a load                   | startup, AR, AP-1                           |
| `fake_friend_ids` | array of SteamID64 strings in the order added                  | FF-1, FF-8               | AR, FF-5, FF-6, the Maps tab                |

- `auth` is encrypted at rest, as is the Maps key `fof_api_key`. A value that cannot be decrypted reads as absent, and the app asks for the credential again (`src/main/settings-store.js:4-33`); the settings spec owns the details. Test: "are the only fields touched".
- The same file holds other features' fields: `language`, `fof_api_key`, `maps_prime_only`.
- Not stored: friends' statuses, names and avatars, the account's profile, the turned-down marks, join states. Both lists are drawn from Steam's answers in every run.
- **Dropped 2026-12-15 (owner, [07](07-ui-shell-security-and-updates.md) P13):** 1.0 imports nothing from 0.9. Before that: 1.0 is to import settings, key, friends and pool from 0.9 (`v1-rewrite-plan.md`, 2026-11-07): take `steam_id`, `auth`, `friends_ids` and `fake_friend_ids` as they are.
  - **1.0 (owner, 2026-11-08):** `fake_friend_ids` stays behind, since 1.0 has no fake friends (section 15).

## 8. Loading the friends list

The user clicks "Load friends" in the panel or the refresh icon in the bar; both run the same load (`src/core/app.js:75-79`, `src/ui/account-view.js:74-77`).

In this order (`src/core/app-friends-manager.js:232-351`):

- **LD-1** Account to load: the fields' SteamID and credential; a field that is empty falls back to the saved value. The credential is extracted (CR-1).
- **LD-2** Either still missing: error `errors.pleaseEnterSteamIdAndApiKey`; stop.
- **LD-3** Either invalid: one error that joins `validation.validSteamIdRequired` and `validation.validAuthRequired` with ". "; stop. Tests: `validators.test.js` "passes with a SteamID and a credential", "lists every missing field".
- **LD-4** Same account means the saved `steam_id` and `auth` equal the ones to load. When settings exist and it is not the same account, the saved friends list is marked not in use, so background rounds pause until a load succeeds (AR-4).
- **LD-5** While loading, Load is disabled and reads `index.updateFriendsButtonUpdating`, and the bar's refresh icon spins (`css/unified-buttons.css:165-167`).
- **LD-6** Ask Steam for the friends list (CR-4) and keep confirmed friends only: token entries with `efriendrelationship` 3, key entries with `relationship` "friend" (`src/steam/steam-api-utils.js:59-92`). Pending and blocked friends have not been listed since 0.3.1.
  - On success: hide the notification; enable Load again; the result becomes the friends list in use; ask Steam for the presence of friends and fake friends; save `{steam_id, auth, friends_ids}` and take the merged settings as the saved account; if it is not the same account, end all running joins; build the list keeping friends whose join runs (FL-3); draw both tabs; close the panel (AP-2); validate; start the auto-refresh unless the tutorial runs (AR-1).
  - On failure of the list request: show the error (LD-7, section 17), enable Load, stop. The friends list, the running auto-refresh and running joins stay as they were.
  - **The exception is a key with a private list.** It counts as a success with the old list, and the privacy notice stays (SV-5).
- **LD-7 Errors of the list request** (`src/steam/steam-api-utils.js:16-37`, `src/steam/http-client.js:31-47`). Tests: `steam-friends-list-errors.test.js` "with %s, Steam's %i reads as %s", "a friends list Steam cannot be reached for is a network error".

| Steam's answer                      | With a key                                         | With a token                             |
| ----------------------------------- | -------------------------------------------------- | ---------------------------------------- |
| 401                                 | `PRIVATE_FRIENDS_LIST`: the privacy warning (NT-6) | `TOKEN_REJECTED`: `errors.tokenRejected` |
| 403                                 | `KEY_REJECTED`: `errors.keyRejected`               | `TOKEN_REJECTED`                         |
| 429                                 | `RATE_LIMITED`: `errors.rateLimited`               | same                                     |
| 5xx                                 | `STEAM_UNAVAILABLE`: `errors.steamUnavailable`     | same                                     |
| any other HTTP error                | `STEAM_ERROR`: `errors.steamError` with `{status}` | same                                     |
| no connection, or no answer in 10 s | `NETWORK_ERROR`: `errors.noConnection`             | same                                     |
| answered, no confirmed friend       | `EMPTY_FRIENDS_LIST`: `errors.noFriendsFound`      | same                                     |
| anything else                       | `errors.unexpected` with the error's own message   | same                                     |

- **1.0, variant 1:** a 429 reads `notice.rateLimited` and no connection `notice.noConnection`, the design's notices; a private list is the privacy notice (NT-2, NT-6).
  - Since the design session's review of stage 4 (2026-11-27), the notice offers the way out: New token for `errors.tokenRejected`, Enter key for `errors.keyRejected`, Retry for `errors.steamUnavailable`, `errors.steamError` and `notice.noConnection`; none for the rate limit, an empty list or `errors.unexpected` (NT-2).

- Why 401 differs: a key meets a private list with 401, while a token reads its owner's own list, so a 401 there is Steam turning the token down; Steam answers a made-up token the same way (**measured** 2026-11-03, `src/steam/steam-api-utils.js:10-15`).
- **LD-8 Running joins across a reload.** A reload of the same account keeps running join attempts and their rows; another account or another credential ends them, since each attempt goes on with the ones it started with. Tests: `friends-reload-joins.test.js` "a reload of the same account keeps the running join and its row", "a reload for another account ends the running joins", "a reload with another credential ends the running joins".
  - Why: commit `dbf1c6b` (2026-11-04). **Measured** that night: a reload ended two attempts that were waiting for a slot on a friend's full server, and each new attempt resent the refused token at once.
- **LD-9** The friends list changes only by a load, and in 1.0 by adding and removing custom friends (CF-3, CF-7): new Steam friends appear after the user reloads. With a key and a private list a reload shows the privacy warning, the old list stays, and the key is saved (SV-5); the help tells key users to make the list public for a load and private again afterwards (`help.apiKey.option1Bullet3` since 2026-12-15, `notifications.privacy.note`).

## 9. Startup

Sequence (`src/core/app.js:146-375`):

1. Read the settings, apply the saved `language`.
2. Disable Load.
3. Wire the fields, buttons and both lists.
4. Point joins, GSI and the Maps tab at the account in use.
5. Read the settings again; they become the saved account.
6. No settings at all: first run, the tutorial starts by itself (tutorial spec).
7. Fill the SteamID and token fields from the saved account, without a change event (so TF-3 does not run), and take `friends_ids` as the friends list in use.
8. Validate (section 4), which updates the account view and offers the startup refresh.

- **ST-1** Neither list is drawn from storage. Both tabs stay empty until the first round answers.
- **ST-2 Startup refresh**, at most once per run, decided at each validation until it has started (`src/core/app-friends-manager.js:58-99`), in this order: not while the tutorial runs; not once it has started; only with a complete saved account, a token (VA-2) that has not expired, and a friends list that is not empty. Then, 500 ms later (`AUTO_REFRESH_START_MS`, no reason recorded), it counts as started and the auto-refresh starts (AR-1). Tests: `startup-auto-refresh.test.js` "starts once per run, however often the inputs are validated", "does not start with an expired token", "starts with a token that is still good", "does not start while the tutorial is active", "does not start without saved friends", "does not start on a first run, with nothing saved".
  - **1.0, since 2026-12-15:** the saved account needs no saved credential; the one in use, the field's or the saved one, is enough. With `friends.json` kept and `settings.json` lost ([07](07-ui-shell-security-and-updates.md), S11), the saved account and its friends come back with no credential, and the tutorial starts by itself (07 T2). A key pasted then starts the refresh at once, as a token pasted over an expired one does (ST-3), instead of waiting for a restart once SV-6 has saved it. For the same case AR-1 starts nothing with no credential in use: before, the tutorial's end started a refresh whose first round could not go out, never ended, held up every later round and used up the run's startup refresh. Found by the owner in the real window on 2026-12-15.
- **ST-3 The daily flow** these rules produce, which must survive:
  1. The app opens with yesterday's token expired: the panel is forced open, the field is yellow, Load is disabled, nothing polls.
  2. "Open in Steam" opens the token page in the Steam client and leaves the keyboard in the field (TF-2).
  3. Ctrl+A and Ctrl+C on Steam's page; back in the app, Ctrl+V.
  4. The paste replaces the old token (TF-1), running joins end, the SteamID is filled in, and validation passes.
  5. The panel closes by itself, the list starts 500 ms later with the new token, and the token is saved (SV-2). No click on Load is needed.
  - **1.0, variant 1 (stage 6 of design/plan.md):** the app opens on the Account tab with its setup, as a start whose account cannot work yet does (AP-1; [07](07-ui-shell-security-and-updates.md) L4), and the state block says "Steam token needed". Step 5's panel closing is the Account tab turning from its setup to the profile; the tab stays open.
  - **1.0 (2026-12-15):** Steam has given no token since 2026-12-01/02, so this daily flow no longer runs. A key does not expire, so the flow with a key happens once: Open in Steam opens the key page, Ctrl+A, Ctrl+C, Ctrl+V take the key (CR-1), the SteamID fills itself (SI-7), and Load friends saves both.

## 10. Auto-refresh of the friends

States: stopped (no timer) and running (a 3 s timer), plus a flag for a round still out.

- **AR-1 Start** (`src/core/app-friends-manager.js:356-410`). Refused while the tutorial runs. The ids to ask about are the friends list plus the fake friends; none means no start. A start fetches once at once with the current credential, outside the checks of AR-4, then replaces any running timer with a new 3 s one and clears the round-out flag ("a round of the old one that never ends must not hold up the new one"). Starts come from: the startup (ST-2), a successful load (LD-6), adding a fake friend (FF-1), and the end of the tutorial, 500 ms later, when a friends list and settings exist (`src/core/app-friends-manager.js:493-508`).
  - **1.0, since 2026-12-15:** no credential in use, no start (ST-2's 1.0 note).
  - **1.0:** no 500 ms waits, at the run's start or after the tutorial: they carry no recorded reason, and the core waits for nothing that no signal backs (`core/src/planner.rs`).
- **AR-2 Stop**: only when the tutorial starts (`src/core/app.js:55-59`). Otherwise it runs while the app is open.
- **AR-3** A round comes every 3 s, and once at once when the window returns from a minimize (AR-7).
- **AR-4 Checks before a round**, in order (`src/core/app-friends-manager.js:417-453`): the tutorial runs, skip; the window is minimized, skip; the previous round is still out, skip; the credential in the field is turned down (section 6), skip; the friends list is in use (LD-4) and there are ids, ask; otherwise nothing.
- **AR-5 What a round asks** (`src/core/app-friends-manager.js:108-158`): the presence of every friend and fake friend and the user's own presence, in one batch (10 ms window, chunks of 100 ids; `src/steam/steam-api-client.js:174-357`); then names and avatars for players in casual whose avatar this run has not fetched yet, as avatars are kept for the run (`src/steam/steam-api-response-processor.js:414-459`). A failed avatar fetch keeps the statuses. Then both tabs are drawn (sections 12 to 15).
  - **1.0:** the round asks for the friends and the user in one call, with no 10 ms window, and names and pictures come with that answer ([06 §5.2, §9](06-steam-web-api.md)). The user comes first, so a batch Steam stops early (06 §7.3) still says where the user is.
  - The credential is the field's at the moment of the round (`src/core/app-friends-manager.js:455-463`). Why: a token pasted later must replace the old one, which expires after a day. Test: `app-friends-refresh.test.js` "asks with the credential entered at the time of each round".
- **AR-6** A failed round is logged and shows no notification (`src/core/app-friends-manager.js:446-448`). Ids Steam did not answer are left out of the answer, and the round draws as if those players were not in CS2 (see Smells).
- **AR-7 Paused while minimized.** No round goes out while the window is minimized. The moment it is restored, one round goes out at once if the auto-refresh runs, then every 3 s as before; a restore while it is stopped asks nothing. A window that is only covered, by CS2 for one, or only unfocused keeps refreshing: it may be watched on a second screen. Tests: `app-friends-refresh.test.js` "no round goes out, and the list catches up the moment the window is back", "a restore while the auto-refresh is stopped asks nothing".
  - **1.0 (09 LB-15, 2026-11-28):** while the lobby's search runs and is not quiet, rounds go on in a minimized window too: the lobby server comes from the members' presence (09 LB-2). _Test_: `core/src/planner/tests.rs` "a lobby searching keeps the rounds going in a minimized window".
  - The app must learn of minimize and restore from the window system. Now: the main process sends each minimize and restore to the page and answers a question about the current state, asked once when the page starts following, for a page reloaded while minimized; a report heard first wins over that older answer (`src/main/main.js:168-182`, `src/main/preload.cjs:11-35`, `src/core/window-state.js:20-47`). Following begins with the first auto-refresh start (`src/core/app-friends-manager.js:465-480`). Tests: `window-minimized-bridge.test.js`.
  - Why: commit `c455162` (2026-11-07, 0.9.7 "Fewer requests to Steam"): nobody sees the list in a minimized window, and a running join asks Steam about its target itself.
  - Why the window system: the page cannot see a minimize. With background throttling off, Electron keeps the page's visibility "visible" when minimized (`src/core/window-state.js:4-11`; commit `bea74c9`, 2026-11-06). Throttling must stay off for the join loop: **measured** 2026-11-03, a covered window counts as hidden and its 200 ms pauses took 1000 ms, and after 5 minutes hidden it woke about once a minute (`src/main/main.js:106-109`). The join spec owns that; this rule must not rely on page visibility.
- **AR-8 No pile-up.** A round still out makes the next ticks skip until it ends (test: "a slow round is not overlapped by the next ones"). A stuck request ends after 10 s and counts as failed (`src/steam/http-client.js:10-17`).
- **AR-9 Tutorial.** Rounds skip and starts are refused while it runs; the refresh stops when it starts and restarts 500 ms after it ends, if a friends list exists. Tests: `startup-auto-refresh.test.js` "the refresh stops with the tutorial and resumes after its wait", "nothing resumes without saved friends".

Request budget, derived from the rules rather than measured: a round costs ceil((friends + fake friends + 1) / 100) presence requests, plus name and avatar requests for players newly seen in casual. A day of uptime has 28,800 rounds, so from 301 ids (four requests a round) the friends refresh alone passes the key's 100,000 calls a day. The Maps tab adds its own. The 3 s interval has no recorded reason; on 2026-10-30 the user postponed cutting API usage, and on 2026-11-07 decided the pause while minimized. **1.0:** names and pictures cost no request ([06 §9](06-steam-web-api.md)), and with no fake friends (section 15) a round costs ceil((friends + 1) / 100).

## 11. The user's own location

Feeds "вы вместе" (RW-7).

- **UL-1** Each round also asks for the user's own presence, in the same request; a failed answer makes the user's Steam presence unknown (`src/core/app-friends-manager.js:160-180`). Test: `app-friends-refresh.test.js` "asks where the user is in the same round, to spot friends beside them".
- **UL-2** The user's server: none while CS2 reports, through fresh GSI, that the user is not in a match, whatever Steam still shows; otherwise the server Steam shows while it shows the user in CS2 (`src/game/user-location.js:44-52`). Why: Steam's copy lags; it keeps showing a server after the user leaves it (`src/game/user-location.js:14-20`).
- **UL-3** A player's server comes from rich presence `game_server_steam_id`, else from the account's private `game_server_steam_id`. **Measured** 2026-11-03: rich presence seldom carries it (`src/steam/steam-api-response-processor.js:507-509`).
- **UL-4** This is the only feed of the user's Steam presence, and other features read it (see Smells).

## 12. The Friends tab

The user sees the "Friends" tab with a count, a nickname filter beside the tabs, the rows, or an empty message.

- **FL-1 Who is listed:** friends in casual, plus friends whose join attempt runs (FL-3), without fake friends, which have a tab of their own (FF-6). While the tutorial runs, its made-up friend leads the list (`src/ui/friends-renderer.js:64-78`). **1.0:** every friend in casual is listed here, custom friends among them (section 15, CF-4).
  - Not listed: friends in CS2 in another mode, in the menu or in a lobby, and friends outside CS2.
  - **1.0 (owner, 2026-12-15):** friends in CS2 outside casual are listed too (in another mode, in the menu, in a lobby), so they can be put into the lobby before they reach casual ([09](09-lobby.md) LB-10). Their row shows Steam's status line, and Join is off with "not in casual" ("вне casual"), shown but blocked; the in-lobby square works. Friends outside CS2 are still not listed. _Test_: `core/src/app/tests.rs` "friends in cs2 outside casual are listed not joinable and can join the lobby"; `ui/src/tests/rows.test.ts` "lists friends in CS2 outside casual after those in casual, Join off with the reason, the square on".
  - History: 0.4.0 listed deathmatch too; casual only since commit `8d028f6` (2026-10-25: "Casual only from here on - deathmatch is no longer supported"). No CHANGELOG entry records the drop; the code wins.
- **FL-2 Order:** by name, ignoring case and accents (`src/ui/friends-renderer.js:24-27`). **1.0 (2026-12-15):** friends in casual first, then those outside casual (FL-1), each by name, so the joinable rows stay on top. The tab's count is of the friends in casual.
- **FL-3 Kept while a join runs.** A friend whose attempt is running (waiting, connecting or missing, and not cancelled) stays listed after leaving casual, so the row and its Cancel stay while the loop can still join. Map and server attempts are not friends and are left out. The entry is Steam's fresh presence when Steam still shows the friend in CS2; otherwise the last listed entry, or a placeholder named after the attempt or by the SteamID, always marked not in casual and not joinable. The previous list is read before it is replaced (`src/core/app-friends-manager.js:193-227`, `src/ui/fake-friends-manager.js:41-78`). Tests: `fake-friends-manager.test.js` "keeps an entry that left casual, marked not in casual", "fresh status wins over the kept entry", "does not duplicate supported friends or fake IDs", "applies the keep list when there are no fake IDs", "without a keep list returns only friends in casual", "leaves out map and server attempts", "returns previous entries or placeholders for active joins only", "placeholder keeps the Steam ID as name when none is known", "refresh keeps a friend who left casual while the join is running".
- **FL-4 Filter:** a trimmed, case-insensitive substring of the name. It narrows the rows, not the count. Typing redraws from the last list with the current join states (`src/ui/friends-view.js:21-34`, `src/ui/friends-renderer.js:80-89`).
- **FL-5 Count:** listed entries before the filter; blank for none (`src/ui/view-tabs.js:63-65`).
- **FL-6 Empty message** `views.friendsEmpty` ("None of your friends is in casual right now. Try the Maps tab.") shows only when nothing is listed and a friends list is loaded; before a load an empty list says nothing (`src/ui/friends-renderer.js:98-105`). Test: `friend-rows.test.js` "tabs count their rows; with no friend in casual the empty message shows". **1.0, variant 1:** the message names the Servers tab, the Maps tab renamed ([04](04-maps.md) 10.1): "…Try the Servers tab." ("…Серверы casual — на вкладке «Серверы».", impersonal), until the design's own empty text comes with the lobby (design/texts.md, `views.friendsEmpty`).
- **FL-7** A language switch redraws both lists in the new language (`src/core/app.js:255-264`).

## 13. Friend rows

A row holds the avatar, the name, a game line (where the friend plays, then a status label) and the join button; fake friends' rows add a remove button (`src/ui/friend-row-template.js:25-50`).

**1.0, variant 1 (owner, 2026-11-26; design/components.md, "Friend row"):** the parts are the avatar, 34 px with no status frame; the name; the second line; one long button. The lobby's square joins them with the lobby (design/plan.md, stage 8). The second line is where the friend plays, then at most one word after a middle dot, the reason Join is off; there is no status label. A running join's status is in the state block ([03](03-joining.md), 11).

**1.0, the side rail (owner, 2026-12-15; design/components.md, "Friend row"):** a row is one line, 40 px high, 4 apart: the avatar 28 px; the name, 14.5 medium, cut with an ellipsis past 230 px; 10 after it, where the friend plays, 13 px in the secondary grey, the map and the score with a middle dot in `text-3` between them ("Mirage · 5 : 6"), cut with an ellipsis when the room runs out; after it, 10 apart and with no dot, at most one word, 12.5 px ("same server" or "lobby server" in Steam's online blue, "out of casual" or "community server" (RW-10) in the secondary grey); then the in-lobby square and the button. The map is no longer in the `text` colour. The Settings page's credential and SteamID rows take the same line: the name, then its sentence. _Test_: `ui/src/tests/style.test.ts` "draws every list row on one line, 40 high, the name cut past 230 and the line after it"; `ui/src/tests/rows.test.ts` "has one button: Join, Cancel while its join runs, Join off with the reason".

Content:

- **RW-1 Avatar:** Steam's full-size avatar, else the small or medium one; a placeholder shows a drawn silhouette (`src/ui/friends-renderer.js:198-199`, `src/ui/fake-friends-manager.js:7-11`). Pictures load only from the app itself, `data:` and Steam's avatar hosts (`*.steamstatic.com`, `steamcdn-a.akamaihd.net`) (`index.html:6-16`).
- **RW-2 Name:** the Steam persona name; a placeholder shows its SteamID64.
- **RW-3 Where:** in casual with a map, the map's display name ("de_dust2" reads "Dust II"; an unknown code loses its prefix and gains a capital) and the score without brackets ("[ 3 : 1 ]" reads "3 : 1"); otherwise Steam's rich presence status text as Steam gives it, or `join.notInCS2` when there is none (`src/ui/friends-renderer.js:183-194`, `src/ui/join-status.js:22-25`, `src/shared/map-labels.js:26-32`). Tests: `friend-rows.test.js` "a row shows the map, the score, whether a slot is free and the fitting button", "someone out of casual shows where they are, with no slot label".
  - **1.0:** the map's name comes from CS2's files, and is the tidied code until they are read or without CS2 (04 §10.4, 05 §2.1): "de_dust2" reads "Dust II" from CS2, "Dust2" tidied.
- **RW-4 Text only.** Every value from Steam (names, statuses, maps, scores, avatar URLs, ids) is shown as text, never parsed as markup: names, statuses and scores come from other Steam users (`src/utils/dom-utils.js:40-59`). Tests: `html-escaping.test.js` "renders a hostile name, label and avatar as text", "keeps the id inside the attributes that name the row", "adds the remove button only for manually added IDs", "escapes where a friend plays, whatever Steam says".

Slot facts of a friend row (`src/ui/friends-renderer.js:170-181`):

- free: the friend is joinable (Terms);
- casual: the friend is in casual;
- here: in casual, the user's server is known (UL-2) and equals the friend's server;
- over: never set for friends (map rows use it);
- note: `join.together` when here, nothing otherwise.
- **1.0, variant 1:** the snapshot carries casual and here; free went with the Wait button, and the note with the labels. The table below is 0.9.7's.

Label and button (`src/ui/join-status.js:80-129`). A running or just-finished join decides first:

| Join status / slot               | Label                                         | Button                                |
| -------------------------------- | --------------------------------------------- | ------------------------------------- |
| connecting                       | `join.connecting`                             | Cancel (`common.cancel`)              |
| waiting                          | `join.waitingForSlot`                         | Cancel                                |
| missing                          | `join.missing`                                | Cancel                                |
| joined                           | `join.joined` with a drawn check              | the idle button below, disabled       |
| none or cancelled, not in casual | hidden                                        | Join (`common.join`)                  |
| none, here                       | `join.together` ("вы вместе")                 | Join, disabled                        |
| none, free                       | `join.freeSlot` (hidden in friend rows, RW-6) | Join                                  |
| none, in casual, not free        | `join.noSlot` (hidden in friend rows)         | `join.waitButton` ("Wait for a slot") |

- **1.0, variant 1:** the row's look by state, as [03](03-joining.md) 11 has it for every row:

  | Row                                                      | Button    | Second line ends with           |
  | -------------------------------------------------------- | --------- | ------------------------------- |
  | joinable                                                 | Join      | nothing                         |
  | a join to this friend runs: waiting, connecting, missing | Cancel    | nothing                         |
  | its join shows that it landed                            | Join, off | "same server" ("тот же сервер") |
  | the user is on this friend's server                      | Join, off | "same server" ("тот же сервер") |

  | in casual on a community server (RW-10, 2026-12-16) | Join, off | "community server" ("кастомный сервер") |

  The lobby adds "сервер лобби" and a lobby member outside casual, with "вне casual" (stage 8).

- **RW-5 Status between refreshes.** A row keeps its slot facts on its label and button, so a join status change, and the end of an attempt, redraws the row from them without waiting for a round; after an attempt the row shows its slot again (`src/ui/status-manager.js:17-40`, `src/ui/join-status.js:40-71`). Tests: `friend-rows.test.js` "a status update shows the join, then falls back to the row's slot", "after an attempt the row goes back to showing the user beside the friend".
- **RW-6 Look.** Friend rows do not show the words for a free or a full slot: the avatar frame and the game line in Steam's in-game green say a slot is free, and the Wait button says the server is full; a note of its own, such as "вы вместе", stays (`css/status.css:54-58`). The avatar frame is green when free or joined, Steam's online blue while joining or when here, purple when missing (`css/friends.css:43-57`). Since commit `4d45e9c` (2026-11-03, the Steam look). **1.0, variant 1:** RW-6 goes: no free-slot words, no Wait button and no frame colour. The row's one word, "same server", is in Steam's online blue, the rest of the line in the secondary grey and the map in plain text; a row with Join off has its name in the secondary grey. Status colours live only in the state block's steps. _Test_: `ui/src/tests/rows.test.ts` "never shows a free-slot word, a status word or Wait for a slot"; `ui/src/tests/style.test.ts` "turns nothing else a status colour: not the title, the names, the avatars or the rows".
- **RW-7 "вы вместе": show but block.** A friend on the user's own server is listed, labelled `join.together`, and cannot be joined; once the user leaves that server the friend is joinable again. The row follows the user's location at its next redraw (a round, the filter, a language switch). **Decision** 2026-11-03: show but block, not hide (`casual-map-finder-research.md`; commit `0d1bdd3`). Tests: `friend-rows.test.js` "is shown together with the user and cannot be joined", "can be joined again once the user leaves the server". **1.0, variant 1:** Join is off, and the second line ends with "same server" ("тот же сервер"). _Test_: `ui/src/tests/rows.test.ts` "has one button: Join, Cancel while its join runs, Join off with the reason".
- **RW-8 Updated in place.** Rows are matched by SteamID: rows of entries no longer listed go, new ones are created, the order follows the list, and only changed parts are touched. A refresh never touches the remove button, so a removal waiting for its second click survives it (`src/ui/friends-renderer.js:117-160`, `220-265`). Test: `friend-rows.test.js` "a refresh updates a row in place, keeping a remove waiting for its second click".
- **RW-9 What "free" means.** Free is Steam showing the friend's `connect` link, the signal behind Steam's own Join Game. It lags the server: **measured** 2026-11-04, a link stayed at least 68 s on a full server through four refusals; on 2026-11-06 the labels were found right apart from that lag. The join spec owns how links are followed. **1.0, variant 1:** rows no longer say whether a slot is free; the join still follows the links ([03](03-joining.md)).
- **RW-10 A community server: show but block (owner, 2026-12-16).** A friend in casual on a server that is not Valve's is listed with Join off and "community server" ("кастомный сервер") as the line's last word. Until then the row was joinable: "in casual" read only the mode in Steam's presence, and nothing had decided community servers for friend joins. Whether such a join could work was never checked; the community presences seen hold no `+gcconnect` link, so it would have waited without a connect. "Not Valve's" is the one official test of [04](04-maps.md) §3.2 (`Presence::official`), the one the Servers tab, the pool and the lobby use. Checked on 2026-12-16 against the owner's join journal: all 31 friend targets and 443 map, server and lobby targets in a casual match passed signs 2 to 4 (`kv`, a known map's display, no Addon); the journal keeps no server SteamID, so sign 5 rests on the friends' presence coming from the same `GetPlayerLinkDetails` field as the Servers tab's players. No friend on a community server is in the journal. Known gap as in 04: a community server without a login token, on a stock map, reporting `kv`, would pass. The block is the row's, as RW-7's is: a join already running when the friend moves to a community server is not ended by it and keeps Cancel, and such a row is counted and sorted with those in casual (FL-2). _Test_: `core/src/app/tests.rs` "a friend in casual on a community server is marked and one on valves is not"; `ui/src/tests/rows.test.ts` "shows a friend on a community server with Join off and the reason".

## 14. Join and Cancel on a row

- **JC-1** One click handler per list (Friends, Fake Friends) serves every row, whatever drew it; redraws add no handlers (`src/ui/friends-view.js:43-87`). Test: `friends-view-clicks.test.js` "one listener serves the rows however many refreshes render them".
- **JC-2** The button of a row whose attempt runs (Cancel) cancels that attempt and starts nothing. Otherwise (Join, Wait for a slot) it first lets go of any kept map, then starts a join for that SteamID (`src/ui/friends-view.js:79-85`, `src/ui/fake-friends-view.js:87-96`). Tests: "Join on a row lets go of the kept map, then starts the join", "Cancel on a row cancels its attempt and starts nothing", "the Fake Friends tab joins and cancels the same way".
  - **1.0, variant 1 (design/components.md, "Friend row"):** a row has Join or Cancel. "Wait for a slot" goes: Join waits for a slot by itself, as "Wait for a slot" did, since both started the same join. A row whose attempt runs shows Cancel in place of Join, with no status word (a join on the lobby maps, JC-4, adds "waiting for a map" while it waits for one). A row whose attempt has joined shows Join off with "same server" ("тот же сервер") while the JOINED display lasts. _Test_: `ui/src/tests/rows.test.ts` "is updated in place: the same row and button as its join starts, runs and lands".
- **JC-3 Tutorial.** On the tutorial's join step a click in the Friends tab moves the tutorial on and joins nothing; on its friends-list, connection and done steps a click does nothing (`src/ui/friends-view.js:54-77`). Tests: "on the tutorial's join step a click moves it on and joins nothing", "on tutorial step index %i a click does nothing".
- **JC-4 Join on the lobby maps (owner, 2026-12-16).** For a friend who does not run the app, where the lobby cannot help (09 LB-2): a one-time join that goes only once the friend plays one of the lobby's maps.
  - **The map square.** A friend's row has a second square, 32 by 32, between the in-lobby square and Join, with the drawn map (`map.svg`, the rail's Maps icon). Its title names the maps: "Join once on a lobby map: Dust II" ("Подключиться, когда будет на карте лобби: Dust II").
  - **A click** starts a join of that friend whose target counts only while the friend is in casual on one of Valve's servers (04 §3.2) on one of the lobby's maps, those checked in the lobby's maps window and in the rotation (09 LB-14), taken at the click, before any CS2 check or launch. A later change of the lobby's maps does not touch a running join. The names are listed as the lobby lists them, "Dust II and Mirage".
  - **Until then it waits for a map**, with no time limit: the row shows Cancel, the square lit as the in-lobby square is, and the word "waiting for a map" ("ждёт карту") in the grey of "out of casual"; the state block reads `joinState.waitingMap`. While it waits for a map it asks Steam once a friends round (`FRIENDS_ROUND_MS`, 3 s) rather than at the join's pace, through a silence of Steam's too: a wait of a whole match at 0.2 s would spend thousands of requests of the key's day.
  - **On a lobby map** it is the usual friend join (03): a slot, the connect, "joined", the end. A friend who leaves the lobby's maps before the user arrives sends it back to waiting for a map, never to "missing" and its minute.
  - **It ends** as any join does: Cancel, or a click on the lit square; CS2 closing; a match not to leave; joined. One join per friend: while either kind runs, the row's Join shows Cancel.
  - **Off**, with the reason in its title: no lobby map checked ("No lobby map is checked" / "Карты лобби не выбраны"); the lobby's search runs (09 LB-9); the friend is on the user's own server; a join to this friend runs, or has just landed ("A join to this friend runs" / "Подключение к этому другу уже идёт"). Else on in every row, out of casual, on another map or on a community server included: that is what it is for.
  - **The journal**: its `attempt-start` has `maps`, the codes it waits for; its snapshots' `targetSupported` means on one of them.
  - **A wait that may last a match** holds what any running join holds, now for longer (seen in review, 2026-12-16; the owner keeps it so, 2026-12-16): a downloaded update waits to install (07 U10); the lobby's Start search stays off (09 LB-9); every GSI post is journalled while an attempt runs (03 §13), up to two a second.
  - **The user's own server:** a friend who comes to the user's server while the join waits for a map ends it as joined, as any friend join (03 §4.4); the rule "is joined" comes before the maps.
  - _Tests_: `core/src/app/tests.rs` "a join on the lobby maps waits for a map with no time limit and joins once the friend is on one"; `ui/src/tests/rows.test.ts` "has the map square: on, lit while its join runs, off with the reason".
- What a started join does belongs to the join spec.

## 15. Fake friends, and 1.0's custom friends

**1.0: custom friends (owner, 2026-12-15).** 0.9's fake friends were removed on 2026-11-08 and come back in another shape, for a player whose Steam friends list is private: a Web API key cannot read a private list (LD-7, SV-5), and Steam writes no file that tells the user's friends from former ones (research of 2026-12-15: `localconfig.vdf`'s `friends` block caches names of friends and of people who removed the user alike; Steam's log counts friends but names none). The user adds the people they want by SteamID64 or profile link, and from then on they are friends in every respect.

- **CF-1 Where.** On Settings, a section "Custom friends" ("Свои друзья") after Account: a field, Add and Edit (long buttons), a line under them for the last add's outcome. Before an account is saved the field and both buttons are shown off, with the reason "Friends are added once the account has loaded." (show but block). Edit is off while the list is empty.
- **CF-2 What the field takes.** One entry or many, split at white space, commas and semicolons. An entry is a SteamID64 (17 digits), a `steamcommunity.com/profiles/<SteamID64>` link, or a `steamcommunity.com/id/<name>` link. A `/id/` name is resolved with a key: the account's own key, else the key for the player sources; with neither it is not added (`ResolveVanityURL` answers a token 400, [06](06-steam-web-api.md) §3.5).
- **CF-3 What an add does**, entry by entry: the user's own SteamID, a Steam friend already listed, or an id already in the custom list are skipped; any other id joins the end of the custom list. Entries that were not added for a reason the user can fix (not an id or link, a name that did not resolve, a name with no key, Steam not answering) go back into the field; the rest of the field is emptied. The outcome line counts what was added and what was not, by reason. The list is saved at once and the friends refresh asks about the new ids at once (AR-1), unless a load for another account is out or failed: its rounds wait for a load that works (LD-4). An add while names of the last one are still being read joins it: the counts add up, and what goes back goes back once every name is read. An answer for an earlier add, or one that comes after another account loaded, is dropped.
- **CF-4 They are friends.** The friends list in use is the Steam friends followed by the custom ones, without duplicates. Everything that reads the friends list reads that: the rounds (AR-5), the Friends tab's rows (FL-1), joins, the lobby's members (09), the Servers tab's player sources ([04](04-maps.md)). Their rows carry no mark of their own.
- **CF-5 Stored** in `friends.json` as `custom_friends_ids`, SteamID64 strings in the order added, beside `friends_ids` and under the same `steam_id`: the list belongs to the account. A load for another account empties it, as it replaces `friends_ids` (LD-6). Entries that are not 17 digits are dropped when read.
- **CF-6 A custom friend who becomes a Steam friend** leaves the custom list at the next load that reads the Steam list, so a user who opens the list and reloads keeps each person once, among the Steam friends. A load that meets a private list (SV-5) keeps the custom list whole.
- **CF-7 Edit** opens a window over the page, built like the lobby's maps window (09 LB-16): the title "Custom friends", one row per custom friend (a check box, the avatar, the name Steam gave, or the SteamID until Steam answers), Select all (Clear selection while every row is checked), Remove (off while nothing is checked) and Done. Remove takes the checked ones out of the list at once and saves it; a join running for one of them stops, and the outcome line goes back to the section's sentence. The window closes with Done, Esc or a click on the shade; focus stays inside it while open and returns to Edit. It closes by itself when the list empties.
- **CF-8** While the tutorial runs, Add and Remove do nothing.

What stays of 0.9's fake friends: nothing else. No tab, no two-click remove, no placeholder rows outside casual (a custom friend outside casual is not listed, like any friend), and 0.9's `fake_friend_ids` and `virtual_friend_ids` are not brought over; a `fake_friend_ids` an earlier 1.0 build wrote into its settings file is still dropped at the next save (`adapters/src/settings_store.rs`, `RETIRED`). The rest of this section describes 0.9.7.

Purpose: follow and join a SteamID that is not on the user's Steam friends list, a stranger seen on an official casual server for one. **Measured** 2026-10-25: the user added two strangers on official Dust II casual by SteamID, and Join got them into that match; the game coordinator lets a non-friend join through `+gcconnect` (`casual-map-finder-research.md`).

History: commit `9125852` (2026-09-07) tracked manual IDs beside the friends as "virtual friends" (`virtual_friend_ids`); commit `8d028f6` (2026-10-25) renamed them, gave them their own tab and the two-click remove, without moving stored IDs. No release before 0.9.x had either; 0.9.0 lists "Fake friends" as added.

The user sees the "Fake Friends" tab (after Maps) with a count, an add box (input, Add button, an inline error), rows like friend rows with a remove button, or `views.fakeFriendsEmpty` (`index.html:211-242`).

- **FF-1 Add** (`src/ui/fake-friends-view.js:178-217`), in order: the tutorial runs, nothing; trim; not 17 digits, inline error `friends.invalidSteamId`; equal to the user's own SteamID (the field's, else the saved one), `friends.alreadyInList`; already tracked, as stored on disk, `friends.alreadyInList`; the save fails, an error notification; success clears the error and the input, shows the info notification `friends.fakeFriendAdded`, and starts the auto-refresh at once (AR-1), so the new ID's status shows.
- **FF-2** The inline error sits under the input and turns it red; the next input clears it (`src/ui/fake-friends-view.js:55-57`, `168-172`).
- **FF-3 Stored** as `fake_friend_ids`. Each change starts from the list stored on disk and writes that field alone; a failed write is an error, never a silent success (`src/ui/fake-friends-manager.js:116-161`). Stored entries that are not 17 digits are ignored when read (`src/ui/fake-friends-manager.js:24-28`). Tests: `fake-friends-manager.test.js` "sends only the changed list and keeps the merged settings", "reports an ID that was not tracked", "a failed save is an error, not a silent success", "appends the ID to what is stored", "does not add an ID twice".
- **FF-4 Polled with the friends.** Every round asks about the friends list plus the fake friends, without duplicates (`src/ui/fake-friends-manager.js:30-39`). The Maps tab gets them too (`src/core/app.js:239-242`).
- **FF-5 Always listed, joinable out of casual.** A fake friend Steam shows no CS2 presence for appears as a placeholder: its SteamID as name, the silhouette, "Not in CS2", not in casual, not joinable (`src/ui/fake-friends-manager.js:96-114`). Rows use the slot facts, labels and buttons of section 13, so Join stays enabled while the fake friend is outside casual; the join loop then waits (join spec).
- **FF-6 Own tab only.** A tracked ID shows in the Fake Friends tab alone, even when it is also a Steam friend (`src/ui/fake-friends-manager.js:80-94`). Test: `fake-friends-manager.test.js` "puts manually tracked IDs in their own list".
- **FF-7** Rows are ordered by name; the tab counts its rows; `views.fakeFriendsEmpty` shows when there are none (`src/ui/friends-renderer.js:44-57`). This tab has no filter.
- **FF-8 Remove takes two clicks** (`src/ui/fake-friends-view.js:63-161`). The first click on the cross turns the button into `friends.confirmRemove` ("Remove?") for 3 s; a second click within that time removes; after 3 s the cross returns and a later click asks again. A removal: the tutorial runs, nothing; remove from storage (from the list on disk); not tracked, nothing; a failure, an error notification; then cancel the ID's running join, since an attempt for an ID no longer listed would be invisible, and drop its row and its entry at once, before the next round. Tests: `fake-friend-remove.test.js` "the first click only asks for confirmation", "a second click removes the ID and cancels its join", "the confirmation lapses, and a later click asks again".
  - Why: the cross looks like a close button, and a removal cannot be undone (`src/ui/fake-friends-view.js:74-75`); built with the tab on 2026-10-25 (`8d028f6`).

Texts: `views.fakeFriends`, `views.fakeFriendsEmpty`, `friends.addFakeFriend`, `friends.fakeFriendSteamIdPlaceholder`, `friends.addButton`, `friends.invalidSteamId`, `friends.alreadyInList`, `friends.fakeFriendAdded`, `friends.removeFakeFriend` (the remove button's tooltip), `friends.confirmRemove`.

## 16. The account panel and the account bar

One of the two shows above the join bar and the tabs (`index.html:77-165`). Since commit `15ef378` (2026-10-25), which replaced a credentials block that took a third of the window on every tab.

**1.0, the side rail (owner, 2026-12-15; design/components.md, "Settings page"):** the Account tab becomes the **Settings page** ("Настройки"), with a cog on the rail ([07](07-ui-shell-security-and-updates.md) L4). Its head "Settings", then four sections, each under its head, 22 px apart:

- "Account" ("Аккаунт"): the profile, the credential row and the SteamID row, or the setup in their place;
- "Custom friends" ("Свои друзья"): the field, Add and Edit of section 15 (CF-1; owner, 2026-12-15);
- "Search" ("Поиск"): AP-8's three check boxes, as they are;
- "Player sources" ("Источники игроков"): the sources block and the key's rows, moved from the Servers page ([04](04-maps.md) 10.3).

The state block is not on Settings, so the page fits the window. Every start that needs the setup opens Settings, where the Account tab opened before (AP-1). A notice's or a blocked join's "Account" action reads "Settings" ("Настройки") and opens Settings (NT-2). _Test_: `ui/src/tests/account.test.ts` "puts the account, the search and the player sources on Settings, each under its head".

**1.0, variant 1 (owner, 2026-11-26; design/components.md, "Account tab" and "Setup"; stage 6 of design/plan.md):** both become the **Account tab** ("Аккаунт"), the third after Friends and Servers, with no tool beside the tabs ([07](07-ui-shell-security-and-updates.md) L4, L6). Nothing of the account stays above the tabs. The tab shows:

- the **profile**: the picture, 56 px; the name, 20 px medium; the token line after a 7 px drawn dot (AP-7); "Refresh friends" ("Обновить друзей"), a grey long button that runs the load of section 8;
- under it, three **rows**, each a title over a sentence with one long button or none:
  - "Steam token" / "Lasts about a day. A new one comes from the token page in Steam.", with "New token" ("Новый токен");
  - "SteamID" / "Taken from the token" ("Берётся из токена"), with no button; with a key, the SteamID64 entered;
    - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** with a key the sentence names the SteamID64 entered and says how it came: "{steamid}, entered by hand" ("{steamid}, введён вручную"), `account.steamIdEntered`. _Test_: `ui/src/tests/account.test.ts` "lists the credential and the SteamID, each with its sentence and one long button or none", "speaks Russian, impersonally".
  - "Steam Web API key instead of a token" / "Does not expire; SteamID64 is then entered by hand.", with "Enter key" ("Ввести ключ");
  - New token and Enter key open the setup for editing with the keyboard in the token field, which takes a token or a key (section 2);
  - **1.0 (owner, 2026-12-15): two rows, the credential's and the SteamID's.** The key row and the token row became one row that names the credential in use:
    - with a key, or none: "Steam Web API key" / "Does not expire. It comes from the key page in Steam.", with "New key" ("Новый ключ");
    - with a token: "Steam token" / "Lasts about a day. A Steam Web API key does not expire.", with "Enter key" ("Ввести ключ");
    - the SteamID row with a key names the SteamID64 alone, `{steamid}`: SI-7 may have filled it, so "entered by hand" no longer holds;
    - the button opens the setup for editing with the keyboard in the field, as New token and Enter key did.
    - _Test_: `ui/src/tests/account.test.ts` "lists the credential and the SteamID, each with its sentence and one long button or none".
- or the **setup**: three numbered steps 18 px apart (AP-3), then the help link at the left and Load friends at the right; Close beside Load friends while editing.
- **AP-8 Settings (owner, 2026-11-29).** Under the profile or the setup, whichever shows, the head "Settings" ("Настройки") over the app's three check boxes, each a row with the check box at the left and a short sentence under its label. A click on the row asks the core to turn it over; the core's snapshot says how it is checked:
  - "Pause in the menu" ("Пауза в меню"), off by default ([09](09-lobby.md) LB-8); on by default since 2026-12-16 (owner, 2026-12-16);
  - "Prime only" ("Только Prime"), which left the Servers tab ([04](04-maps.md) 8.4); on by default since 2026-12-16 (owner, 2026-12-16);
  - Every check box is on by default (owner, 2026-12-16). A user who had one of the two off before has it on after the update: a file of before keeps nothing for an off box, so an off box chosen by hand cannot be told from one never touched. _Test_: `core/src/app/tests.rs` "prime_only_and_pause_in_the_menu_are_on_by_default"; `adapters/src/settings_store.rs` "prime_only_and_pause_in_the_menu_on_and_an_unknown_account_are_left_out_of_the_file".
  - "Wait on another server" ("Ждать на другом сервере"), on by default, which left the lobby's block and shows always ([09](09-lobby.md) LB-6).

_Test_: `ui/src/tests/page.test.ts` "has three tabs, Friends, Servers and Account, and no fake friends anywhere"; `ui/src/tests/account.test.ts` "lists the credential and the SteamID, each with its sentence and one long button or none".

States, recomputed at each validation:

- setup: the panel, with no Close, whenever the app cannot work yet;
- working: the bar, its status ok, warn, expired (section 5) or turned down (section 6);
- editing: the panel with Close, entered from working.
- **1.0, variant 1:** setup is the Account tab with its setup and no Close; working, the Account tab with the profile; editing, the Account tab with its setup and Close.

Rules:

- **AP-1 When the panel is forced.** No facts yet, no valid credential, no valid SteamID, an expired token at validation, or no friends list loaded (`src/ui/account-view.js:95-108`). Otherwise the bar shows, and the panel opens only for editing: the Account button, a click on a warn, expired or turned-down status, or the tutorial's start (`src/ui/tutorial/tutorial-manager.js:54-56`). Close, the tutorial's end, or a successful load leave editing (`src/ui/account-view.js:110-138`). Tests: `account-view.test.js` "%s keeps the panel open with no way to close it" (no valid token or key, no SteamID, an expired token, no friends loaded yet), "editing a working account opens the panel; closing brings the bar back".
  - **1.0, variant 1:** the same conditions force the setup on the Account tab; the core decides them and sends `setup`, `working` or `editing` (`core/src/app/account.rs`, `Panel`).
    - The setup opens for editing from the rows' New token and Enter key, from a notice's New token, Enter key and Account (NT-2), which open the Account tab first, and from the tutorial's start. The Account button and the clickable status line are gone.
    - The keyboard goes to the token field, or to the SteamID64 field for Account, as soon as the core's next snapshot shows the setup (TF-2).
    - The tab itself is not forced open during the run: a start whose account cannot work yet opens it ([07](07-ui-shell-security-and-updates.md) L4). An account that stops working during the run says so by a notice (NT-2) and by the state block.
    - The state block says "Steam token needed" ("Нужен токен Steam") while the setup is forced and no join or CS2 launch runs ([03](03-joining.md) 11). The design's "Start search", off, under it belongs to the lobby (design/plan.md, stage 8): until then the block has no button there.
      - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** until stage 8 the block names no lobby. Its capital line is "Account" ("Аккаунт"), not "Lobby"; the title stays; its sentence is "Joins work once the friends list has loaded." ("Подключение доступно после загрузки списка друзей."), `lobby.noTokenCapBefore8` and `lobby.noTokenSubBefore8`. No steps show under it: nothing waits for anything. Stage 8 brings back the capital line "Lobby", the lobby's sentence "The lobby and joins work once the friends list has loaded." ("Лобби и подключение доступны после загрузки списка друзей."; `lobby.cap`, `lobby.noTokenSub` of design/texts.md) and the three steps, none reached.
    - _Test_: `core/src/app/account/tests.rs` "the panel is forced until the account works and opens from the bar after"; `core/src/app/tests.rs` "the account tab asks steam for nothing of its own"; `ui/src/tests/account.test.ts` "opens its setup for editing from a row, the keyboard in the token field, and Close brings the profile back", "opens from a notice's New token, Enter key or Account on the Account tab, the keyboard in the token or SteamID64 field", "opens at a start whose account cannot work yet, the first start and yesterday's token; Friends at every other start"; `ui/src/tests/state.test.ts` "says Steam token needed under Account while the account cannot work, with no steps and no button until the lobby".
- **AP-2** A successful load closes the panel (`src/core/app-friends-manager.js:326-327`).
  - **1.0, variant 1:** the Account tab turns from its setup to the profile, and stays open.
- **AP-3 Panel content:** title `account.panelTitle` and `account.panelIntro`; step 1 `account.step1` with the Open in Steam button and `account.step1Hint`; step 2, the token field (section 2); step 3, the SteamID (section 3); at the foot the `account.help` link, which opens the token and key help, and Load (`index.updateFriendsButton`, tooltip `index.updateFriendsButtonTitle`). Open in Steam is `steam://openurl/https://store.steampowered.com/pointssummary/ajaxgetasyncconfig`: Steam's client shows the token as JSON, already signed in.
  - **1.0, variant 1 (design/components.md, "Setup"; design/texts.md, "Setup"):** no title or intro. Each step has its number in a 26 px circle outlined in the edge grey, a title (14.5 px medium) and a hint (12.5 px, secondary grey), impersonal:
    1. "The token page in Steam" / "The page may open black; that is not an error.", with Open in Steam in Join's look at the right;
    2. "Everything on the page goes into this field" / "Ctrl+A and Ctrl+C on the page, then Ctrl+V here.", with the token field across the column; with nothing saved, its placeholder is "The token page's contents" (section 2);
    3. "SteamID" / "Taken from the token. With an API key, SteamID64 is entered by hand.", with the SteamID64 field and its link for a key alone (SI-3).
    - **1.0 (owner, 2026-12-15): the key page.** Open in Steam opens `steam://openurl/https://steamcommunity.com/dev/apikey`. Step 1 reads "The API key page in Steam" / "Once: a key is registered there, with any name as its domain, such as localhost." ("Страница ключа API в Steam" / "Один раз: там регистрируется ключ, домен — любое имя, например localhost."); the owner, 2026-12-15: the domain may be any name, localhost is only an example. Step 2 keeps its words; its placeholder is "The API key page's contents" ("Содержимое страницы ключа API"). Step 3's hint is "Taken from Steam on this computer or from a token. Another SteamID64 is entered by hand." ("Берётся из Steam на этом компьютере или из токена. Другой SteamID64 вводится вручную.") (SI-7). Step 1 is done once Open in Steam was pressed or a credential works, as before. The state block says "Steam API key needed" ("Нужен ключ Steam API") where it said "Steam token needed". _Test_: `ui/src/tests/account.test.ts` "draws the setup's three steps: the current one blue, the done ones green with a check, Load friends off until valid", "speaks Russian, impersonally"; `ui/src/tests/page.test.ts` "sends every link through the shell, never navigating"; `ui/src/tests/state.test.ts` (the state block's words).
  - The first step not done is outlined blue. A step done is outlined green, with the design's drawn check in place of its number: the token page once Open in Steam was pressed or a credential works; the field once the credential in use is a token or key that has not expired; the SteamID once it is valid (SI-3).
  - Under the steps, level with their titles: the help link (13.5 px medium, blue) at the left; Load friends at the right, off until the inputs are valid (VA-3), in Join's look once on.
  - _Test_: `ui/src/tests/account.test.ts` "draws the setup's three steps: the current one blue, the done ones green with a check, Load friends off until valid", "speaks Russian, impersonally"; `ui/src/tests/views.test.ts` "marks the setup's steps done, current or ahead"; `ui/src/tests/style.test.ts` "numbers the setup's steps in 26 circles: edge, blue for the current, green with the drawn check once done; titles 14.5 medium, hints 12.5 grey".
- **AP-4 Bar content:** avatar, name, status line, the refresh icon (`account.refreshTitle`) and the Account button (`account.edit`).
  - **1.0, variant 1:** the profile of the Account tab: picture, name, token line and Refresh friends (`account.refresh`), which is off and reads "Loading..." while a load runs (LD-5); then the rows. The refresh icon, the Account button and their texts are gone.
    - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** "Loading…" ("Загрузка…"), with the ellipsis sign U+2026 as `update.checking` writes it, where 0.9 wrote three dots. Refresh friends and the setup's Load friends read the same `index.updateFriendsButtonUpdating`. The sign is in every Motiva face (07 V12). _Test_: `ui/src/tests/account.test.ts` "lists the credential and the SteamID, each with its sentence and one long button or none", "speaks Russian, impersonally"; `ui/src/tests/fonts.test.ts` "hold every character the app shows, Cyrillic aside".
- **AP-5 Name:** the Steam persona name once known, the SteamID64 until then.
- **AP-6 Avatar:** Steam's medium avatar, sharp enough at that size; until it is known, or when it fails to load, the first letter of the name in capitals, "?" without a name (`src/ui/account-view.js:156-182`). Test: "the avatar shows the first letter until Steam names a picture, and if it fails to load".
  - **1.0, variant 1:** 56 px with the controls' 2 px corners; Steam's medium picture is 64 px. _Test_: `ui/src/tests/page.test.ts` "fits the account's picture to the profile's frame".
  - **1.0, the side rail (owner, 2026-12-15; design/components.md, "Settings page"):** 48 px, still with the 2 px corners; the name 17 px medium; the profile 10 px above the credential's row. The credential's row and the SteamID's are one line, 40 px high, the name then its sentence (13). _Test_: `ui/src/tests/style.test.ts` "draws the profile: a 48 picture, the name 17 medium, a 7 dot green, yellow or red before the line in grey".
- **AP-7 Status line:** the texts of sections 5 and 6 after a drawn dot, green for ok, yellow for warn, red for expired and turned down, no dot without text. A click opens the panel only when the state is not ok (`src/ui/account-view.js:67-69`, `css/account.css:57-93`).
  - **1.0, variant 1:** the token line, 13 px in the secondary grey after a 7 px dot; the dot alone carries the state, and the words stay grey. The state is the core's (EX-2). The line is no longer clickable: New token is the row under it. An expired token forces the setup (AP-1), so in the app a red dot on the profile means a credential Steam turned down. _Test_: `ui/src/tests/account.test.ts` "shows the profile while the account works: picture, name, the token line with its dot, Refresh friends".
- **AP-8 Profile:** asked once per SteamID per run, only with a valid SteamID, a valid credential and an unexpired token, never while a request for it is out; a failed or empty answer is asked again at the next validation (`src/ui/account-view.js:249-281`). Test: "the Steam profile is asked for once per account, and not without one".
  - **1.0:** nothing is asked for the profile: the user's own account comes first in every friends round, with its name and picture ([06 §9](06-steam-web-api.md); AR-5).
- **AP-9 Style.** Modelled on Steam's own dialogs, colours from Steam's CSS, one fixed size for long buttons and one for square ones, Steam's font stack, no emoji (**Decision** 2026-11-03 to 11-06, `steam-ui-style.md`). Signs the app's fonts lack are drawn: the status dot is a drawn circle and the done step a check icon (font audit of 2026-11-07, commit `d421caf`, 0.9.6). Help cards are flat cards like the panel.
  - **1.0, variant 1:** the tab is on the window's ground with no box (design/README.md, "One surface"); the done step's check is the design's drawn check (`ui/public/assets/icons-svg/check.svg`).

Texts of this part, **1.0, variant 1 (stage 6):**

- New: `views.account`; `account.refresh`, `account.tokenRow`, `account.tokenRowSub`, `account.newToken`, `account.steamIdRow`, `account.steamIdFromTokenShort`, `account.keyRow`, `account.keyRowSub`, `account.enterKey`, `account.step3`, `account.step3Hint`, `account.fieldPlaceholder`; `lobby.cap`, `lobby.noToken` and `lobby.noTokenSub` for the state block.
- Worded anew: `account.step1`, `account.step1Hint`, `account.step2`, `account.step2Hint`, and `account.help` in Russian.
- Gone: `account.edit`, `account.refreshTitle`, `account.panelTitle`, `account.panelIntro`, `account.steamIdFromToken`, `account.steamIdPending`, `account.steamIdForKey`.
- The Russian of the kept status lines and placeholders no longer speaks to the user: "Токен истёк, нужен новый", "Steam отклонил токен, нужен новый", "Steam отклонил ключ, его нужно проверить"; "…Новый токен заменит его.", "Сохранённый токен истёк. Нужен новый.", "Ключ API сохранён. Другой ключ заменит его." (the token's two changed on 2026-12-15 to "…Ключ API или новый токен заменит его." and "Сохранённый токен истёк. Ключ API заменит его.", NT-2's 1.0 note); "Загрузка..." while loading; "Открыть профиль в Steam" as the SteamID64 link's tooltip.

**1.0, variant 1 (the design session's review of stage 6, 2026-11-27):**

- New: `account.steamIdEntered` (the SteamID row with a key); `lobby.noTokenCapBefore8` and `lobby.noTokenSubBefore8` (the no-token state block until stage 8).
- Gone until stage 8, which brings the lobby: `lobby.cap` and `lobby.noTokenSub`. `lobby.noToken` stays.
- `index.updateFriendsButtonUpdating` reads "Loading…" / "Загрузка…", with the ellipsis sign.
- The Russian status lines and placeholders stay as stage 6 built them.

## 17. Notifications: errors, privacy warning, help

One notification area sits above the account panel; a new notification replaces the one shown (`src/ui/notification-manager.js:26-45`).

**1.0, variant 1 (owner, 2026-11-26 and 11-27; design/components.md, "Notice"; design/texts.md, "Notices"):** each card becomes a notice on the window's ground, above the state block: a drawn icon, a line, a sentence, its action and a square close ([07](07-ui-shell-security-and-updates.md) 6, N1 to N5). One shows at a time, and the next replaces it.

- **NT-1** Each notification has the app's square close button (`notifications.closeButtonTitle`), which hides it. Test: `notification-help.test.js` "the close button is the app's square button and hides the help".
  - **1.0, variant 1:** the close is the notice's last part, after its action. Closing one of the core's tells the core (`dismissNotification`); closing a help tells nothing (_Test_: `ui/src/tests/notices.test.ts` "is hidden while there is none, and its close hides it, telling the core of its own").
- **NT-2** Errors are told by their code in the current language. An error without a known code shows `errors.unexpected` with its own message, for a bug report. Text already written for the user shows as it is (`src/utils/error-handler.js:10-53`). Tests: `notification-error-text.test.js` "a turned-down token reads in Russian, not as Steam's technical answer", "a text written for the user is shown as it is".
  - **1.0, variant 1:** four errors are the design's notices; the core sends the notice's key where it sent the error's:
    - `notice.noConnection` for `errors.noConnection` (LD-7), with Retry, which loads the friends list again (LD-1);
    - `notice.tokenExpired` for `joinBlocked.expired` (a join kept from starting), with New token in Join's look;
      - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** while the setup is on screen, the Account tab showing it, forced or for editing, `notice.tokenExpired` shows no action, only its close: New token would open what is already open. Elsewhere, on Friends, on Servers or over the Account tab's profile, it keeps New token. The page draws the notice again as the setup comes or goes under it: a switch of tab, or a snapshot that turns the panel. The other notices keep their actions. _Test_: `ui/src/tests/account.test.ts` "tells the expiry with no New token while the setup is on screen, its close alone, and with New token elsewhere".
      - **1.0, variant 1 (owner, 2026-11-28):** every notice whose action is New token drops it the same way: `notice.tokenSoon`, `notice.tokenRejected`, `errors.tokenRejected`, `joinBlocked.turnedDown`. _Test_: `ui/src/tests/account.test.ts` "drops New token from %s while the setup is on screen, and keeps it elsewhere".
    - `notice.tokenRejected` for `joinStopped.tokenRejected` (joins a turned-down token ended), with New token in Join's look;
    - `notice.rateLimited` for `errors.rateLimited` (LD-7), with no action.
    - New token opens the account for editing with the keyboard in the token field, as the Account button does (AP-1, TF-2).
    - Tests: `core/src/app/tests.rs` "a failed load names its notice", "a token Steam turns down ends its joins with the design's notice", "a join without a usable credential says what is missing and offers no launch".
    - Every other error keeps its key, in red with the warning sign. A text of two parts is a line over a sentence: `errors.tokenRejected`, `errors.keyRejected`, `errors.steamUnavailable`, `errors.steamError`, `errors.unexpected` (its message is the sentence), `validation.vanityNotResolved`, `joinBlocked.steamId` and `joinBlocked.turnedDown` hold a `line` and a `sentence`. Several keys make one line, with no action (LD-3).
    - **1.0, variant 1 (the design session's review of stage 4, 2026-11-27):** the texts are worded anew, and six errors get an action, its label the text's `action`:
      - `errors.tokenRejected` ("Steam turned the token down" / "A new token is needed.") and `joinBlocked.turnedDown` ("Steam turned the token or key down" / "A new one is needed first."): New token, in Join's look;
      - `errors.keyRejected` ("Steam turned the key down" / "The key needs checking."): Enter key, grey;
      - `joinBlocked.steamId` ("SteamID64 needed" / "An API key does not name the account."): Account, grey;
      - `errors.steamUnavailable` ("Steam is unavailable right now") and `errors.steamError` ("Steam answered with error {status}"), both over "The friends list did not load.": Retry, grey, which loads as `notice.noConnection`'s does.
      - New token, Enter key and Account open the account for editing. New token and Enter key put the keyboard in the token field; Account, asked for when the SteamID64 is missing, puts it in the SteamID64 field, as New token did before. The panel has one field, for a token or a key (section 2), so Enter key takes the keyboard there too.
      - One line each, with no sentence and no action: `joinBlocked.credential` ("A Steam token or API key is needed first."), `errors.pleaseEnterSteamIdAndApiKey` ("SteamID64 and API key needed"), `validation.vanityNeedsAuth` ("Profile links are read with a token or key"), `validation.validSteamIdRequired` ("A valid SteamID64 is needed"), `validation.validAuthRequired` ("A valid API key or token is needed"), `errors.noFriendsFound` ("The friends list is empty."). `validation.vanityNotResolved` reads "The profile link did not resolve" / "The SteamID64 is entered by hand then.", with no action. `errors.unexpected` keeps its words.
      - The validation texts still show as notices, where they showed before; none moved beside its field.
    - _Test_: `ui/src/tests/notices.test.ts` "draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close", "tells every other error by its key: two parts as a line over a sentence, one part as a line, red with the warning sign", "says the other errors in Russian, their actions with them", "retries the friends list, and opens the account for a new token, the key or the SteamID64".
    - **1.0, variant 1, stage 6 (the design session's review of stage 4):** `notice.tokenSoon`, "Token expires in {minutes} min" / "A new token comes from the token page in Steam." ("Токен истекает через {minutes} мин" / "Новый токен — со страницы токена в Steam."), a warning: yellow, with the warning sign, and New token in Join's look.
      - The core raises it, as it owns the token's state (EX-2): when the token in use enters its last hour, the threshold of EX-2's warn state. The core wakes at that moment (EX-3), so the notice comes at once, not at the next minute's re-evaluation. A token met in its last hour, at the start or pasted, raises it at once.
      - It names the expiry, and the page counts the minutes down at its 60 s redraw (EX-3).
      - Once per token: its close hides it for that token (NT-1).
      - At the expiry `notice.tokenExpired` takes its place, once per token, closed or not; a token met already expired raises neither, as the setup says it (EX-4).
      - Either goes once the token in use no longer says so: a new token, or a key. So does `notice.tokenExpired` raised by a join kept from starting.
      - It replaces the account bar's yellow line, which left the main view with stage 6.
      - _Test_: `core/src/app/tests.rs` "a tokens last hour is told once as it begins and its expiry takes its place", "a token met in its last hour is told at once its expiry replaces that and a new token ends both"; `core/src/app/account/tests.rs` "the time of each token is told once per stage and an expired one met is not"; `ui/src/tests/account.test.ts` "is a yellow notice whose minutes count down, New token in Join's look, and the expiry's notice takes its place", "opens the Account tab for a new token, and its close tells the core".
  - **1.0 (owner, 2026-12-15): the way out is the key.** A token can no longer be had from Steam's pages, so the notices that named a new token name the key, and their action reads "Enter key" ("Ввести ключ"); the action keeps its kind, look and place:
    - `notice.tokenExpired`: "Joins and the lobby are off until an API key or a new token." ("Подключение и лобби недоступны до ключа API или нового токена.");
    - `notice.tokenRejected` and `errors.tokenRejected`: "Joins stopped. An API key or a new token is needed." ("Подключение остановлено. Нужен ключ API или новый токен.") and "An API key or a new token is needed." ("Нужен ключ API или новый токен.");
    - `notice.tokenSoon`: "A Steam Web API key does not expire." ("Ключ Steam Web API не истекает.");
    - `joinBlocked.turnedDown` keeps its words; its action reads "Enter key" too.
    - The Account tab's token line drops its "get a new one": "Token expired" ("Токен истёк"), "Steam turned the token down" ("Steam отклонил токен").
    - The field's placeholders for a saved token: "Token saved, valid until {date}. An API key or a new token replaces it." ("Токен сохранён, действует до {date}. Ключ API или новый токен заменит его.") and "The saved token has expired. An API key replaces it." ("Сохранённый токен истёк. Ключ API заменит его.").
    - _Test_: `ui/src/tests/notices.test.ts` "draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close", "says each kind in Russian as the design words it", "says the other errors in Russian, their actions with them"; `ui/src/tests/account.test.ts` "speaks Russian, impersonally".
- **NT-3** A language switch redraws the error, privacy warning or help card shown, in the new language (`src/ui/notification-manager.js:124-194`). Tests: "a language switch tells the shown error again", `notification-help.test.js` "a language switch re-renders the help that is open".
  - **1.0, variant 1:** the notice, its action and the close's tooltip with it (_Test_: `ui/src/tests/notices.test.ts` "is told again in the new language at a switch, its action and close with it").
- **NT-4** The notification is hidden when a friends list request succeeds and when a profile link resolves (`src/core/app-friends-manager.js:279`, `src/core/app-input-manager.js:109`); otherwise it stays until closed or replaced.
- **NT-5** Background rounds never notify (AR-6). There, the bar's status line is the only sign of a turned-down credential.
  - **1.0, variant 1:** the Account tab's token line (AP-7). The clock, not a round, raises the token's last hour and its expiry (NT-2).
- **NT-6 Privacy warning** (`src/ui/notification-manager.js:66-87`, `src/ui/notification-templates.js:59-72`). Shown when the friends list call reports a private list (key and 401), and today also for any error whose message mentions "private" (see Smells). Content: `notifications.privacy.warningMain`; a link `notifications.privacy.linkText` (tooltip `notifications.privacy.linkTitle`) to `steam://openurl/https://steamcommunity.com/profiles/<SteamID64>/edit/settings/`; then `notifications.privacy.note`. The SteamID is the one the load used, else the field's; the link appears only for a valid SteamID64. Tests: `notification-privacy-link.test.js` "links to the privacy settings of a SteamID64", "reads the id from the input when none is given", "makes no link out of anything but a SteamID64"; `notification-error-text.test.js` "a private friends list still shows the privacy warning".
  - **1.0, variant 1:** the notice `notice.privacy`, for information, in grey with the information icon: "Steam returned no friends list" over "The list may be hidden by privacy settings.". Its action Privacy, a grey long button, opens the same settings page through the shell, and shows only for a valid SteamID64. The closing note and its "Update Friend List" go (smell 27). 1.0 shows the warning for a private list alone: the core reports it as its own kind, so no message text decides it (smell 14). _Test_: `ui/src/tests/notices.test.ts` "opens the user's privacy settings only for a SteamID64, through the shell".
  - **1.0 (owner, 2026-12-15):** the sentence says the list needs to be open only for the load: "The list is hidden. It only has to be open for the load; then it can be hidden again." ("Список закрыт. Открыть его нужно только на время загрузки, потом можно снова закрыть."). The key's help says the same in one point: "The friends list has to be open only while it loads; then it can be hidden again until the next refresh" ("Список друзей нужно открыть только на время загрузки, потом его можно снова закрыть до следующего обновления"); its two points on a public list became this one. Why: with the key as the only credential, a private list is common, and the owner wanted it said briefly that opening it once is enough (SV-5 keeps the list a private load cannot read). _Test_: `ui/src/tests/notices.test.ts` "draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close", "says each kind in Russian as the design words it".
- **NT-7 Help cards** (`src/ui/notification-templates.js:132-181`). The SteamID help (`help.steamId.*`) opens from the SteamID64 link and links `steam://url/SteamIDMyProfile`. The token and key help (`help.apiKey.*`) opens from `account.help`: first the token, recommended, with the token page link; then the key, with `steam://openurl/https://steamcommunity.com/dev/apikey`. Both are headed by a title in words with no picture; every link has the app's one link look; no template sets an inline style. Tests: `notification-help.test.js` "the SteamID help opens in the same call, headed by its title alone", "the token help shows the token link, styled as the app's links", "every link in the help texts carries the app's one link look", "no notification sets its own look inline: notifications.css alone does".
  - **1.0, variant 1:** a help is a notice for information: its title is the line, with no sentence and no action, and its ways and closing note follow under the line in the sentence's size and grey ([07](07-ui-shell-security-and-updates.md) N4). The design does not draw the helps; the design session worded their texts in its review of stage 4 (2026-11-27), keeping their form and their keys: "Steam token or API key: how to get one", its ways "Token (recommended)" and "Steam Web API key"; "SteamID64: where to find it", its ways "From the profile link (recommended)" and "By hand". The key's way now says the «SteamID64» link explains where to find the SteamID64 (smell 28). The token page link, the target of the tutorial's step 3, stays. _Test_: `ui/src/tests/notices.test.ts` "draws a help as an info notice: its title the line, its ways under it, its links the app's one link look", "words the helps as the design session did, in both languages".
  - **1.0 (owner, 2026-12-15): the key first.** "Steam Web API key: how to get one" ("Ключ Steam Web API: как получить"), opened from "API key: how to get one" ("Ключ API: как получить"). First the key, recommended, with the key page link: registered once, with any name as its domain, **localhost** given as an example (owner, 2026-12-15), and Steam may require the Steam Guard mobile authenticator (06 §1.1); the key page copied whole goes into the field; the key and the token are kept on this computer only, encrypted by Windows (DPAPI) for this Windows user (07 S4); the SteamID64 comes from Steam on this computer (SI-7), or by hand, with the «SteamID64» link's help. Then the token, with no link: Steam's pages stopped showing it in December 2026, and the field still takes one. The token page link goes. _Test_: `ui/src/tests/notices.test.ts` "draws a help as an info notice: its title the line, its ways under it, its links the app's one link look", "words the helps as the design session did, in both languages".
- **NT-8 Only the app's own Steam commands open.** `steam://openurl/` only for https pages on `steamcommunity.com` or `steampowered.com`, `steam://url/` only for client pages such as SteamIDMyProfile (`src/main/external-links.js:39-83`). Tests: `main-settings.test.js` "isAllowedExternalUrl" and "isAllowedExternalUrl: steam:// commands".

Texts of this part: `errors.pleaseEnterSteamIdAndApiKey`, `errors.noFriendsFound`, `errors.tokenRejected`, `errors.keyRejected`, `errors.rateLimited`, `errors.steamUnavailable`, `errors.steamError`, `errors.noConnection`, `errors.unexpected`, `validation.validSteamIdRequired`, `validation.validAuthRequired`, `validation.unrecognizedSteamUrl`, `validation.vanityNeedsAuth`, `validation.vanityResolving`, `validation.vanityNotResolved`, `validation.vanityError`, `notifications.closeButtonTitle`, `notifications.privacy.*`, `help.steamId.*`, `help.apiKey.*`.

**1.0, variant 1:** `notice.noConnection`, `notice.tokenExpired`, `notice.tokenRejected`, `notice.rateLimited` and `notice.privacy`, each a `line`, a `sentence` and, but for the rate limit, an `action`. They replace `errors.noConnection`, `errors.rateLimited`, `joinBlocked.expired`, `joinStopped.tokenRejected` and `notifications.privacy.*`, which are gone from the locales and from the core. Stage 6 adds `notice.tokenSoon`, with the same three parts (NT-2).

**1.0, variant 1 (the design session's review of stage 4, 2026-11-27):**

- `errors.tokenRejected`, `errors.keyRejected`, `errors.steamUnavailable`, `errors.steamError`, `joinBlocked.steamId` and `joinBlocked.turnedDown` each hold an `action` too (NT-2).
- The other errors' texts and `help.*` are worded anew, with the same keys (NT-2, NT-7). No text of this part says «ты» any more.
- `notice.tokenExpired` reads "Joins are off until a new token." until stage 8 of design/plan.md, which brings the lobby back into it: "Joins and the lobby are off until a new token."
- `notice.rateLimited` reads "Too many requests at once. The friends list did not load.", with no action: the core does not load the list again by itself, so the text promises no retry.

## Smells and open questions

Behaviour that looks accidental:

1. **Background rounds use the field's credential, valid or not.** While the user types or edits, each round sends the partial or empty text to Steam; the failure empties the list, and a 401/403 marks that partial value turned down (`src/core/app-friends-manager.js:430`, `440-444`, `455-463`). AR-5 meant a freshly pasted token. 1.0 should poll with the last credential that passed the format check, or that Steam answered.
2. **"Steam did not answer" reads as "nobody in casual".** The presence call leaves unanswered ids out, and the friends code builds the list from what is left (`src/steam/steam-api-client.js:668-676`). A failed round empties the Friends tab, shows `views.friendsEmpty`, turns fake friends into placeholders and forgets the user's server. The join loop and the Maps tab tell "could not ask" from "no account"; the friends list does not.
3. **Fake friends lose their name and avatar outside CS2.** Only CS2 players are kept from Steam's answer (`src/steam/steam-api-response-processor.js:125-128`), so a fake friend outside CS2 shows its SteamID and a silhouette, though the answer carried the persona name. Avatars are fetched only for players in casual, and when nobody in the answer is in casual the run's avatar cache is not applied at all (`src/steam/steam-api-response-processor.js:419-420`, `456-458`), so a row in CS2 but out of casual may have an empty picture. This contradicts the module's own promise ("their name, avatar and status come from Steam like everyone else", `src/ui/fake-friends-manager.js:13-18`). **1.0:** every account of a presence answer carries its name and its picture ([06 §9](06-steam-web-api.md)), and there are no fake friends (section 15).
4. **An expired saved token blocks a key.** With no token in the field, VA-2 takes the saved token's expiry (`src/core/app-input-manager.js:228-238`). A user who types a valid key after the saved token expired gets Load disabled, the key drawn yellow as an expired token, and the bar and step 3 describing the old token. Only a fresh token gets them out.
5. **A token for another account closes the panel on the old friends.** `hasFriends` and ST-2 do not compare the token's SteamID with the saved account, so the panel closes (unless editing) and rounds poll the previous account's friends with the new token until the user reloads. SV-3 deliberately does not save that token.
6. **The once-only start is marked late.** ST-2 marks the start when its 500 ms timer fires, not when it is set (`src/core/app-friends-manager.js:85-90`); validations within those 500 ms set more timers and each starts the refresh (two immediate fetches; the timer stays single, as each start replaces it).
7. **A failed first fetch of a start leaves no timer.** `startAutoRefresh` throws before creating the timer (`src/core/app-friends-manager.js:379-409`). Steam failures do not throw (item 2), so only an unexpected exception gets here; then the startup refresh is lost for the run.
8. **A failed load for another account stops the rounds.** LD-4 marks the friends list not in use before asking Steam, and only a successful list request marks it in use again (`src/core/app-friends-manager.js:263-266`, `291-294`). A failed load with a new credential freezes the list until a load succeeds.
9. **A kept friend who left CS2 shows a stale game line.** The kept snapshot keeps its old `status` text and only loses casual and joinable (`src/ui/fake-friends-manager.js:64-75`), so the row shows the last casual status instead of "Not in CS2".
10. **The panel does not open when the token expires mid-session.** EX-3 changes the bar only; the forced panel waits for the next validation. Is that wanted, or should expiry force the panel as at startup? **1.0, variant 1 (stage 6):** the core forces the setup on the Account tab at the expiry itself, and raises `notice.tokenExpired` with New token (NT-2); the tab is not switched to under the user. **1.0, variant 1 (the design session's review of stage 6):** New token shows only while the setup is not on screen (NT-2).
11. **A loose token check.** Any three dot-separated word runs pass CR-2. One that does not decode has no SteamID, so step 3 says the SteamID is read from the token while its input row stays hidden; with an empty SteamID field the user is stuck in the panel. **1.0:** a token counts only when its payload names a SteamID64 (`sub`) and an expiry (`exp`); anything else is no credential (`core/src/credential.rs`).
12. **No guard against concurrent loads.** The bar's refresh icon stays clickable during a load, and Load is enabled again as soon as the list request returns, before the presence request and the save (`src/core/app-friends-manager.js:283-288`). A load and a round may also overlap; the last to draw wins.
13. **A failed save on load is silent.** A null answer to the settings write is ignored (`src/core/app-friends-manager.js:302-310`), while the fake friends treat the same failure as an error (FF-3).
14. **Privacy by message text.** `isPrivacyError` also matches any error whose message contains "private" (`src/utils/error-handler.js:71-79`); an exception about `private_data` would show the privacy warning.
15. **Stale notification memory.** `hideNotification` keeps the last notification's kind and `showNotification` (the fake-friend-added info) does not set it (`src/ui/notification-manager.js:26-45`, `101-106`). A language switch while that info shows brings back the previous error or help. Errors passed as already-translated strings (LD-2, LD-3, SI-4) keep their old language after a switch.
16. **Fake friend changes are read-modify-write in the UI.** The store applies patches one at a time, but the list is computed before the patch (`src/ui/fake-friends-manager.js:121-161`), so two changes in flight can lose one.
17. **Lists only from rounds.** At startup with an expired token, or before the first answer, the Fake Friends tab says `views.fakeFriendsEmpty` although IDs are stored (ST-1).
18. **The user's own presence pauses with the friends.** UL-1 is its only feed, and the Maps tab reads it ("вы здесь", and a map join skipping the user's server: `src/game/map-finder.js:678`, `689`). While the window is minimized it is frozen, softened only by GSI's menu override (UL-2). The Maps spec should settle who asks for the user's presence. **1.0:** the polling planner owns who asks (`core/src/planner.rs`); the friends round asks for the user first. What asks while no friends round runs is settled with the map finder (step 5).
19. **Small ones.** The expired boundary is `<` in VA-2 and `<=` in EX-2 and SV-2. `validateSteamUrl` takes the first 17 digits after `/profiles/` even if more follow, and keeps any query string in a vanity name (`src/utils/validators.js:150-166`). `restoreAutoRefresh` ignores expiry and turned-down marks and costs one failing request (`src/core/app-friends-manager.js:493-508`). The bar's date format is the same in both languages. **1.0:** a token is expired from the millisecond of its `exp` on, everywhere; a profile link's id must be exactly 17 digits, and a custom name ends at the next `/`, `?` or `#` (`core/src/credential.rs`, `core/src/profile_link.rs`).

Duplication and dead code:

20. A load re-implements a round (presence, the keep list, the list in state, the draw) without the user's own presence, then AR-1 fetches the same presence again at once, perhaps partly from the 100 ms cache (`src/core/app-friends-manager.js:296-338` against `108-158`).
21. The settings are read twice at startup (`src/core/app.js:156`, `285`).
22. `localStorage.removeItem("hide_privacy_warning")`: nothing has set that key since the first commit (`src/core/app-friends-manager.js:264`).
23. `fetchAndRenderFriendsByIds` with `keepStates` false (draw without join states, notify on error) has no caller (`src/core/app-friends-manager.js:136`, `155`). `hasValidCurrentInputs` is only logged (`src/core/app-friends-manager.js:75`). `validation.vanityError` is unreachable, as `resolveVanityUrl` never throws (`src/steam/steam-api-client.js:707-722`); `validation.urlMustBeString` and `validation.notSteamCommunityUrl` are unreachable from the paste.
24. Unused texts: `friends.temporarilyNotSupported`, `index.apiTokenKeyLabel`, `index.apiTokenKeyTitle`. The `AppSettings` type lacks `fake_friend_ids` (`src/shared/types.js:137-142`).
25. "Does the account work" is decided in several places: VA-2's expiry, the account view's own clock and `needsSetup`, the turned-down marks, ST-2 and `restoreAutoRefresh`. Under the one-answer-per-fact rule (**Decision** 2026-11-07), 1.0 should have one module answer which account is in use and whether it works.
26. `AUTO_REFRESH_START_MS` and `AUTO_REFRESH_RESTORE_MS` are waits without a recorded reason. Under the event-signals rule, 1.0 should start on the event itself (settings loaded and validated; the tutorial ended).

Inconsistent texts:

27. `notifications.privacy.note` tells the user to click "Update Friend List"; no control has that label in English (the panel button reads "Load friends", the icon's tooltip "Update the friends list"). **1.0, variant 1:** closed: the note goes with the privacy card, which becomes a notice of one sentence (NT-6; design/spec-changes.md, "02 Account and friends" §17).
28. `help.apiKey.option2Body2` says clicking the SteamID64 label opens the profile; the click opens the SteamID help instead (SI-5). **1.0, variant 1:** closed: the text now says a key does not name the account, so the SteamID64 is entered too, and that the «SteamID64» link next to its field explains where to find it (the design session's review of stage 4, 2026-11-27; NT-7; _Test_: `ui/src/tests/notices.test.ts` "words the helps as the design session did, in both languages").
29. Adding one's own SteamID says `friends.alreadyInList` ("already in your friends list"), while adding a real Steam friend is accepted and moves the row to the Fake Friends tab (FF-6).
30. The tutorial's connection step names the labels "free slot" and "no free slot", which friend rows hide (RW-6).

Open questions:

31. **A friendless account cannot finish setup.** No confirmed friend is an error (LD-7), and the panel needs a friends list to close (AP-1), although fake friends and the Maps tab would work. Fake friends are also polled only while a friends list is in use (AR-4), apart from the fetch right after an add.
32. **Request rate.** Keep 3 s for 1.0? No reason is recorded, and with a key a large list passes Steam's daily limit from the friends refresh alone (section 10).
33. **Finished matches.** Friend rows never mark a match as over, though map rows block finished matches since 2026-11-03 (`CASUAL_ROUNDS_TO_WIN`). Should a friend at gameover be joinable?
34. **The tutorial and the Fake Friends tab.** Only the Friends tab guards Join clicks during the tutorial; on steps other than the four of JC-3 a click on the made-up friend's Join falls through to a real join. Whether the tutorial's overlay blocks such clicks was not checked.
35. **Old manual IDs.** The note on the 2026-11-07 cleanup of the user's own data names a `virtual_friend_ids` list; no code reads it since `8d028f6`. Should the 1.0 import merge it into the fake friends? Not checked: this document's rules forbid opening the user's data. **Decision (owner, 2026-11-08):** it does not come over; nobody has seen those ids since 0.9.0, and they would come back as forgotten rows. Later the same day the owner removed fake friends from 1.0 altogether (section 15).
36. **The token's names and avatars.** With a token they come from `ISteamUserOAuth/GetUserSummaries`, an old interface; `GetPlayerSummaries` answered the token with HTTP 400 (2026-11-04). Its future was not checked. **1.0:** `GetUserSummaries` still answered the token on 2026-11-07, and 1.0 calls no summaries method: names and pictures come with presence ([06 §9](06-steam-web-api.md)).
37. **First run detection.** A first run is "no settings file". A language switch on a first run writes a file holding only `language`, so the next start skips the tutorial; a broken file reads as none and starts it again (`src/core/app.js:305-314`). The tutorial spec should settle this.
