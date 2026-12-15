# Where the app can get a Steam web token, December 2026

Research of 2026-12-15, at the owner's request: is there now a convenient, safe and, if possible, automatic way for the app to get the user's Steam Web API access token? No code was changed. This note is uncommitted.

**Tags.** Each claim carries one:

- **[measured]**: measured on 2026-12-15 on the owner's PC. How is given in §3. No credential, id, name or session value was printed or written.
- **[src]**: read in a dated source, listed in §9. Where the main session opened the source itself, the tag says **checked**. The others were read by two research helpers and not opened again.
- **[guess]**: an inference.

## 1. The answer

- **Valve took the token out of its web pages on purpose, in steps, between 2026-11-25 and 2026-12-03** (§2). Steam's own pages no longer get a Web API token at all. They call `/um/<Service>/<Method>/` on their own host, signed in by the login cookie.
- **No page, file or endpoint the app may use gives a token now.** Every remaining way to a JWT goes through one of two things:
  - the login cookie `steamLoginSecure`, a full web session on its host;
  - a refresh token: the client's remembered sign-in, or the browser's `steamRefresh_steam` cookie.

  Both are sign-in material, and both sit outside the limits the owner set (§5).

- **Recommendation:** make the Web API key the app's credential, and make its flow as easy as the token's was. The details are in §6. The key already works and is saved on Steam's first answer (02 SV-6, commit 8df964a, checked by the owner).

## 2. What Valve changed, and when

| When (UTC)           | What                                                                                                                                                                                                                                        | Tag                                                            |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| 2026-10-02           | `/um/` routes first appear in Steam's JS                                                                                                                                                                                                    | [src] SteamTracking 4d26858ae591                               |
| by 2026-11-14        | Signed-in pages in the Steam client set `window.g_wapitExpiry` only, never `window.g_wapit`                                                                                                                                                 | [measured] §3.2                                                |
| 2026-11-25           | steamcommunity.com HTML no longer carries `data-loyalty_webapi_token`                                                                                                                                                                       | [src] csfloat/extension#422                                    |
| 2026-11-25 and 11-26 | Last captures in which community `main.js` builds its API transport from `window.g_wapit` (11-25), store `main.js` from `g_wapit` (11-26), and the Points Shop's `loyalty.js` sends `access_token` from `data-loyaltystore` (11-25)         | [src] SteamTracking eadba96ce7eb, e8bb6c2f9c1f, aa601f0f0690   |
| 2026-12-01 to 12-02  | `pointssummary/ajaxgetasyncconfig` stops answering JSON. The first user report is 2026-12-02 00:42Z. Achievement-Watcher-Next's fix, 02:37Z: "connect the Steam account without a web API token"                                            | [src, checked] AW-Next 9e446db9b2; [src] FamilyBot#39, SL2.0#7 |
| 2026-12-03 18:36     | SteamTracking 7d1eaaf0c5: store `main.js` drops `webapi_token` from its user info; `loyalty.js` moves to `/um/Player/GetPlayerLinkDetails`; community `main.js` drops the `g_wapit` transport; `auth_refresh.js` no longer receives a token | [src, checked] date and file list                              |
| 2026-12-03           | xPaw's Web API documentation: "Accept steamLoginSecure cookie as access token". The `ajaxgetasyncconfig` and `loyalty_webapi_token` recipes are removed                                                                                     | [src, checked] eb3c93a747                                      |
| 2026-12-04           | SteamDB's extension: "use /um/ endpoints now that steam pages no longer expose a webapi token"                                                                                                                                              | [src, checked] BrowserExtension#293                            |
| 2026-12-11 18:15     | In the owner's Steam client, signed in, the old URL answered `200 text/html`: an account page (title "&lt;persona&gt;'s Account", `youraccount.js`), with no JSON and no token                                                              | [measured] §3.2                                                |

The app's spec dated the break "early December 2026" and the project memory said 2026-12-05. The first failure is 2026-12-01/02.

## 3. Measured on 2026-12-15

### 3.1 Steam's endpoints, signed out

Requests: plain GETs from Node, with its own user agent, no cookies and no credential.

| URL                                                         | Answer                                                                                           |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `store…/pointssummary/ajaxgetasyncconfig`, plain and as XHR | 302 to `/`                                                                                       |
| `store…/pointssummary/`                                     | 302 to `/`                                                                                       |
| `store…/points/ajaxgetasyncconfig`                          | 200, the Points Shop page                                                                        |
| Store, checkout and community pages                         | `data-config` names `TOKEN_URL` = `…/chat/clientjstoken`. No `webapi_token` anywhere in the HTML |
| Store `data-store_user_config`                              | keys `shoppingcart`, `originating_navdata`, `wishlist_item_count`                                |
| Points Shop `data-loyaltystore`                             | keys `points_conversion`, `eligible_apps`, `profile_customizations_config`, `golden_profiles`    |
| `steamcommunity.com/chat/clientjstoken`                     | JSON `logged_in`, `steamid`, `accountid`, `account_name`, `token`, all empty                     |

### 3.2 The Steam client's own browser cache

- **Where:** `%LOCALAPPDATA%\Steam\htmlcache\Default\Cache\Cache_Data`. Chromium's blockfile format: `index`, `data_0` to `data_3`, `f_*`.
- **How:** read-only. A scratch reader parsed the entries, decoded gzip, br and zstd bodies, and printed only:
  - host and path, with ids masked;
  - status, type and attribute names;
  - for a JWT: only its claim names, `aud` and lifetime.
- **Entries:** 4,838 with a URL.
- **Token endpoints in the cache:**
  - one `ajaxgetasyncconfig` entry of 2026-12-11, described in §2;
  - one `pointssummary/ajaxgettokenhistory/` request;
  - no `clientjstoken` entry.
- **37 Steam HTML pages, 2026-11-14 to 12-15:**
  - None sets `window.g_wapit`.
  - Every signed-in one sets only `window.g_wapitExpiry`, a number.
  - None contains the words `webapi_token` or `access_token`.
  - Community pages carry no `data-loyalty_webapi_token`.
- **No JWT** in any cached body.
- **Steam's cached JS**, which is public Valve code:
  - `auth_refresh.js` of 2026-11-05/06 decoded `window.g_wapit` to time its refresh.
  - The one of 2026-12-11 reads only `g_wapitExpiry`, and refreshes the cookie with `POST https://login.steampowered.com/jwt/ajaxrefresh`.
  - Community chunks of 2026-11-29 still read these from `application_config`: `loyalty_webapi_token`, `partnerbrowse_webapi_token`, `read_inventory_token`, `promotion_operation_token`.
  - Store `main.js` of 2026-12-11/12 builds its transport as `new X(WEBAPI_BASE_URL)`, with no token. In the client it uses the client's own interface.
- **What this shows:**
  - Inside the Steam client, pages carried no token even before the break. The old flow worked only because `ajaxgetasyncconfig` answered JSON in the client too.
  - So opening any page through `steam://openurl` cannot give a token now.

### 3.3 Files Steam writes

- **No Steam JWT** in Local Storage, Session Storage, IndexedDB, WebStorage or Service Worker. One JWT-shaped string in Local Storage has only `iss` (a UUID) and `iat`. It is not Steam's.
- **`%LOCALAPPDATA%\Steam\local.vdf`, block `ConnectCache`:** one hex value of 1,516 characters. This is the client's remembered sign-in, stored encrypted ([guess] DPAPI). It is a refresh token, the declined path.
- **`config/config.vdf`:** no token. Its `Auth` block holds only `AlwaysShowUserChooser`.
- **`userdata/<id>/config/localconfig.vdf`:**
  - `SharedAuth` holds `AuthData`, 64 hex characters ([guess] family sharing).
  - `WebStorage` holds UI settings.
  - A `friends` block: §3.6.
- **`config/loginusers.vdf`:** the PC's accounts, keyed by SteamID64, with `AccountName`, `PersonaName`, `RememberPassword`, `AutoLogin` and `timestamp`. One account here.
- **`htmlcache\Default\Network\Cookies`:** Steam holds the file locked while it runs. Opening it gave a sharing violation. It was not read.

### 3.4 Made-up credentials (from the 02 SV-6 work of the same day)

A random key, with a public SteamID that is not the owner's:

| Method                 | Answer |
| ---------------------- | ------ |
| `GetPlayerLinkDetails` | 401    |
| `ResolveVanityURL`     | 403    |
| `GetFriendList`        | 403    |

No method answers a made-up key with a 2xx.

### 3.5 The key page

- The cached `steamcommunity.com/dev/apikey` page of 2026-12-11 holds exactly one 32-hex string, after the label "Key:", in its whole HTML.
- So Ctrl+A and Ctrl+C on that page copy one key and nothing else that looks like a key.

### 3.6 A lead on the friends list

- `localconfig.vdf`'s `friends` block has 66 numeric entries, with a name and name history each.
- All 58 friends the app has saved are among them.
- The other 8 were not checked. They may be former friends or people met in chat, so the block alone does not say who is a friend.

## 4. Read in sources

### 4.1 How Steam's pages call the Web API now [src]

- Signed-in calls go to the page's own host: `/um/<Service>/<Method>/`.
  - Const methods use `GET ?input_protobuf_encoded=…`.
  - Other methods use `POST` with a protobuf body.
  - The cookie goes along (`credentials: same-origin`).
- On a 401 the page calls `login.steampowered.com/jwt/ajaxrefresh` and retries once.
- `Player.GetPlayerLinkDetails` is offered on `/um/` of both store and community.
- A foreign `Origin` gets 401 or 403. A request with no `Origin` gets 200, but only with the cookie.

### 4.2 Audiences [src]

- **Cookies are per host:** `web:store` (store and checkout), `web:community`, `web:help`.
- **The old `ajaxgetasyncconfig` token** carried `["web:store"]`.
- **The browser's refresh cookie** carries `["web","renew","derive"]`.
- **Tokens by platform:** client tokens carry `["web","client"]`, mobile ones `["web","mobile"]`.
- **On api.steampowered.com:**
  - Cookie JWTs work as `access_token`: FamilyGroups with `web:store`, IEconService trade offers with `web:community`.
  - One project reports `GetPlayerLinkDetails` working with a cookie JWT; another, with the old community token.

### 4.3 The cookie, and what a leak gives [src, plus guesses as marked]

- **The cookie's JWT is an access token.** SteamKit: "AccessToken can be used as the steamLoginSecure cookie". ASF#3037: "access token acts the same as steamLoginSecure".
- **The same token as the old page token?** One project decoded both, and "the claims match". The old `auth_refresh.js` refreshed the cookie on `g_wapit`'s expiry and got the new `g_wapit` from that same refresh. Byte-identical: [guess, likely].
- **What the cookie allows:** a full web session on its host. ASF runs trades, the market and confirmations that way. `sessionid` is a CSRF value the client picks itself.
- **Leak of the access JWT:** about 24 h. "A revoked session still carries a valid JWT; only the Web API rejects it."
- **Leak of a refresh token:** months. One was seen expiring about 6.5 months ahead. It mints new cookies until a password change or "sign out everywhere".
- **[guess]** If the old page token was the store cookie's JWT, then every token users pasted into the app was a 24-hour store session.

### 4.4 Official routes [src]

- **OpenID 2.0** ("Sign in through Steam") returns only the SteamID.
- **The Web API key:**
  - any account may register one, with a domain name and the terms;
  - creating one has needed the Steam Mobile Authenticator since December 2023;
  - whether limited accounts can: not checked.
- **OAuth:** for partners. "If you are not planning on supporting cross-platform Cloud sync or Workshop support, we will not provide you with a Client ID."
- **OpenID Connect:** none found.
- **None of these gives a third-party app a user token for `GetPlayerLinkDetails`.**

### 4.5 Page source in the Steam client [src: steamui code]

- The context menu has no "View page source".
- "Open Dev Tools" appears only in dev mode, switched by `steam://devmode/enable`.
- `steam://openurl/` refuses non-HTTP URLs, so `view-source:` does not open. This was read from code, not run.

### 4.6 What other projects did

| Project                      | Before                                                 | After                                                                                        | Date     |
| ---------------------------- | ------------------------------------------------------ | -------------------------------------------------------------------------------------------- | -------- |
| csfloat/extension            | `data-loyalty_webapi_token`, then `ajaxgetasyncconfig` | reads the `steamLoginSecure` cookie through the extension's cookie API [src, checked PR 425] | 11-29    |
| SteamDB BrowserExtension     | `ajaxgetasyncconfig`, page attributes                  | `/um/` calls from the page [src, checked PR 293]                                             | 12-04    |
| Achievement-Watcher-Next     | `ajaxgetasyncconfig` in its own Electron partition     | `/um/` with the partition's cookies, a set Origin and a browser user agent [src]             | 12-02    |
| Augmented Steam              | `ajaxgetasyncconfig` (released v5)                     | `/um/`, in an unreleased branch [src]                                                        | 12-08/11 |
| quickcoop                    | `ajaxgetasyncconfig`                                   | `/um/` in a store tab, or the user pastes the cookie [src]                                   | 12-14    |
| steam-backlog                | `ajaxgetasyncconfig`                                   | keeps the browser's refresh cookie and mints new cookies, with a browser user agent [src]    | 12-08    |
| ArchiSteamFarm, node-steam-* | their own sign-in over the CM                          | unchanged [src]                                                                              | —        |
| steam-game-idler             | —                                                      | tells users to press F12 and copy the cookie [src]                                           | —        |

All of these fixes use either the cookie or a sign-in, and several spoof a browser's user agent or `Origin`. Each breaks a limit the owner set.

## 5. Options

| Option                                                                                                     | Player's steps                                                                      | A leak gives                                                                                                                                                       | Automatic        | Works today                                                                    | Conflicts                                                                                                                                 |
| ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------- | ------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| **A. Web API key**                                                                                         | Once: open the key page, register (domain, terms, mobile confirmation), copy, paste | Calls in the key's name until revoked. [guess] The key scams of 2023 used keys to watch and cancel trade offers, which is why creation now needs the authenticator | after setup, yes | yes [measured: the owner's journal, 2026-12-15; 06 §1, 2026-11-04]             | none. It needs the mobile authenticator. The key cannot read a private friends list of its own (LD-7, SV-5)                               |
| B. Token page `ajaxgetasyncconfig`                                                                         | —                                                                                   | —                                                                                                                                                                  | —                | **gone** [measured, src]                                                       | —                                                                                                                                         |
| C. Tokens in pages (`g_wapit`, `data-loyalty_webapi_token`, `data-loyaltystore`, `data-store_user_config`) | —                                                                                   | —                                                                                                                                                                  | —                | **gone** [measured, src]                                                       | —                                                                                                                                         |
| D. `chat/clientjstoken`                                                                                    | open, copy, paste                                                                   | a token to sign in to Steam's network (CM) and chat                                                                                                                | no               | `GetPlayerLinkDetails` answered 401 (measured 2026-12-11, project memory)      | its only use is a CM session: declined                                                                                                    |
| E. `steamLoginSecure`, copied from a browser's developer tools by the user                                 | open DevTools, find the cookie, copy, paste, daily                                  | a full web session on its host for about 24 h                                                                                                                      | no               | per sources yes, as `access_token` [src]                                       | a full session. Inside the Steam client it needs dev mode, a Steam setting                                                                |
| F. The app reads that cookie from Steam's cookie file                                                      | none                                                                                | as E                                                                                                                                                               | yes              | not tried                                                                      | the file is locked while Steam runs [measured]. [guess] It is DPAPI-encrypted. It is what stealer malware does, and antivirus may flag it |
| G. A refresh token (`ConnectCache`, `steamRefresh_steam`) to mint tokens                                   | none                                                                                | the account's web sign-in for months                                                                                                                               | yes              | `GenerateAccessTokenForApp` refuses a browser refresh token (eresult 15) [src] | declined (CM, refresh token)                                                                                                              |
| H. The app's own sign-in window                                                                            | sign in once                                                                        | as G                                                                                                                                                               | after sign-in    | as in other apps [src]                                                         | declined (window, sign-in)                                                                                                                |
| I. `/um/` calls                                                                                            | —                                                                                   | —                                                                                                                                                                  | —                | need the cookie                                                                | as E or F                                                                                                                                 |
| J. OpenID, OAuth                                                                                           | —                                                                                   | —                                                                                                                                                                  | —                | no user token                                                                  | —                                                                                                                                         |

## 6. Recommendation

The key, with its flow made as short as the token's was. None of this is built; each step is the owner's decision.

1. **Step 1, "Open in Steam", opens the key page** (`steam://openurl/https://steamcommunity.com/dev/apikey`) instead of the dead token page. The step's texts and the help card follow.
2. **The field takes the whole key page.**
   - The page holds exactly one 32-hex string, after "Key:" [measured, §3.5].
   - So "Ctrl+A and Ctrl+C on the page, then Ctrl+V here" works again, as it did for the token page.
   - CR-1 would gain one form: text that holds exactly one key.
3. **The SteamID fills itself in.**
   - Candidates:
     - Steam's `loginusers.vdf`, which lists the PC's accounts by SteamID64;
     - GSI's `provider.steamid` while CS2 runs;
     - the saved account, as today.
   - Under "one answer per fact", decide which source wins when they disagree, and what happens with several accounts on the PC.
4. **The field still accepts a token**, in case Valve brings one back. The app should not ask for the cookie, nor accept the cookie's `<steamid>||<jwt>` form. Taking it would make the app a place where users paste a full session.
5. **The spec follows:** 01 §2, 02 (the token step, CR-1, AP-3's texts, NT-7's help), and 06 §1 with the facts of §2 and §3.

**What the other options cannot do:**

- **B, C:** they no longer exist.
- **D:** a CM logon token does not work as `access_token`. Its only use is a CM session.
- **E:** a full session handed over every day, through DevTools. In the client it needs dev mode.
- **F:** cannot read the file while Steam runs, and would act like malware.
- **G, H:** sign-in material the owner declined.
- **I:** needs E or F.
- **J:** gives no token.

## 7. Open, or the owner's to check or decide

- **Who can register a key:** the mobile authenticator is required [src]. Whether limited accounts can: not checked. How many players have the authenticator: unknown.
- **A private friends list with a key:**
  - The key gets 401 [measured 2026-11-04, 06 §1].
  - The `friends` block of `localconfig.vdf` holds all saved friends and 8 more (§3.6). Whether it can tell friends from the rest: not checked.
- **Not checked:**
  - What `/um/Player/GetPlayerLinkDetails` answers without a cookie.
  - Byte equality of the old page token and the store cookie's JWT: [guess, likely].
  - `view-source:` through `steam://openurl`: read from code, not run.
- **The spec's dates:** "early December" (02 SV-5) and 2026-12-05 (project memory) should read 2026-12-01/02.

## 8. Requests made for this note

- **To Steam, with no credential and no cookie** (§3.1):
  - the signed-out GETs to store, checkout, help and community pages;
  - `pointssummary/ajaxgetasyncconfig`, plain and as XHR;
  - `points/ajaxgetasyncconfig`;
  - `chat/clientjstoken`.
- **To Steam, earlier the same day, with a made-up key** (§3.4): three requests.
- **To GitHub, through `gh api`:** reads of public commits, pull requests and files.
- **What was not used:** no request used the owner's token, key or cookie. No token was found, so none was tried.
- **Local reads:** read-only. The scratch readers live in the session's scratchpad, outside the repository.

## 9. Sources

All read 2026-12-15.

- SteamDatabase/SteamTracking: commits 4d26858ae591 (2026-10-02), aa601f0f0690 and eadba96ce7eb (2026-11-25), e8bb6c2f9c1f (2026-11-26), 7d1eaaf0c5f6 (2026-12-03, checked), 3b34c53fe4a9 (2026-12-12). https://github.com/SteamDatabase/SteamTracking
- xPaw/SteamWebAPIDocumentation, commits eb3c93a747 (checked) and 77e45fb655, 2026-12-03. https://github.com/xPaw/SteamWebAPIDocumentation
- SteamDatabase/BrowserExtension#293, 2026-12-04 (checked). https://github.com/SteamDatabase/BrowserExtension/pull/293
- csfloat/extension#422 and pull requests 423 to 425, 2026-11-25 to 11-29 (425 checked). https://github.com/csfloat/extension
- Shirowwww/Achievement-Watcher-Next: #260 (2026-12-05) and commits 9e446db9b2 (checked) and b9c15a8c68 (2026-12-02). https://github.com/Shirowwww/Achievement-Watcher-Next
- IsThereAnyDeal/AugmentedSteam, develop and v6 branches, 481abf0632 (2026-12-08) and ed1b571012 (2026-12-11). https://github.com/IsThereAnyDeal/AugmentedSteam
- gbarrueto/quickcoop: #38 (2026-12-09) and #75 (2026-12-14).
- Mepoide/steam-backlog: #11 (2026-11-21), #18 and #19 (2026-12-08).
- Sethyrus/steam-wishlist-family-owned: #9 and docs/adr/0002 (2026-12-04).
- SuaveIV/FamilyBot#39 (2026-12-02). Kaldito/SL2.0: #7 (2026-12-01) and #8 (2026-12-02).
- Revadike/InternalSteamWebAPI wiki, pages Home and Unified-Messages (2026-12-02).
- dmarket/p2p-tracker-core, TrackerConfig.kt.
- DoctorMcKay/node-steam-session (README, LoginSession.ts); DoctorMcKay/node-steamcommunity v3.48.0 (2023-12-03).
- SteamRE/SteamKit, Samples/002_WebCookie. JustArchiNET/ArchiSteamFarm#3037 (2023-10-18), ArchiWebHandler.cs, Bot.cs.
- hydralauncher/hydra#2957 (2026-10-21). zevnda/steam-game-idler docs. irori-app/irori#194.
- Steamworks documentation: https://partner.steamgames.com/doc/features/auth, /doc/webapi_overview/auth, /doc/webapi_overview/oauth.
