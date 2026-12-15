# Joins, links and tokens in game: a measured evening, 2026-11-29

The owner started CS2 and handed the game over for experiments ("сам зайдешь везде как тебе нужно"). For 50 minutes, 18:44 to 19:34 Moscow time, a probe built from the app's own code joined official casual servers and recorded everything on one clock. This note gives what it saw. Where a finding contradicts the specification, the last section names the rule. Changing a rule is the owner's decision.

## 1. Method

**The probe** was a scratch binary outside the repository, built on `casual-core` and `casual-adapters`. It ran these sources at once:

- **The user's presence**, every second, through `SteamClient::presence` (`GetPlayerLinkDetails`), with the owner's credential read from a copy of the data folder. The copy was deleted after the run.
- **The players of the watched servers**, in the same request: up to 99 players, polled every second.
- **The map-finder pool and the friends**: 914 ids, read every 30 s in chunks of 100, each chunk on its own clock.
- **CS2's GSI posts**, on the port and token of `gsi.json`. The app was not running.
- **Logs, read every 100 ms:**
  - Steam's `logs/gameprocess_log.txt` and `logs/console_log.txt`;
  - CS2's own `game/csgo/console.log`. It exists only because of the owner's `-con_logfile`, so it is a research tool here and nothing the app may use (CLAUDE.md).
- **Connects** went out through `casual_adapters::opener::open`, as the app sends them: `steam://rungame/730/<player>/<connect>`.
  - Auto modes connected on a token change, like the engine. They took official servers only after a slip, described in §11.
  - From 19:05 on, one connect at a time: the next waited for CS2's answer, or 2 s.

**Privacy.** Every SteamID, token, address and the user's name became a label in what the probe wrote (`ME`, `P12`, `S30`, `T41`). The labels restarted with each of the probe's nine runs. No credential, id or address left the machine or this conversation.

**Volume:**

- 83 connects sent;
- CS2's game coordinator answered 18 "Joinfriend: connecting" and 39 "Failed to connect to friend: Game is full";
- the rest got no answer (§6);
- about 600 link changes were seen at 1 s resolution, on 50 to 60 official casual servers at a time.

**Limits:**

- One evening, one PC, one account.
- A connect sent by the probe may itself change a server's state, so the probe disturbs what it measures.
- The user stood idle wherever it joined (§10). Stays were kept near one minute.

## 2. The link is the server's, the token is the player's

**Measured.**

- **Who shows a link.** On a server, either every player shows a link or none does:
  - in the 30 s snapshots, 402 of 427 samples of servers with two or more pool players;
  - the other 25 were split. Some came from a chunk's age, some from one player's lag (§3).
- **When a link changes.** A change shows for every other watched player within 2 s, the same way: 501 of 539 changes (appear, vanish or renew).
- **The token is per player.** Players on the same server show different tokens. The connect is `+gcconnect` and 24 hex digits:
  - the middle 8 are the player's own account id (06 §10.3);
  - the outer 16 differ between players and change together.

**Inferred.**

- The link, its appearance and its renewals are events of the server.
- Each player's client publishes them in its own presence, with its own delay.

## 3. The user's own presence

**Measured.**

- **In CS2's menu:** the party link `+gcconnectG…`, as the check earlier that day found.
- **In a casual match on an official server:** the user's own presence carries a server link `+gcconnect…`.
  - It appears, renews and vanishes with the other players' links on that server. 21 of 31 of the user's own link changes came in the same answer as a watched player's change on that server; the other 10 had no watched player there.
  - **When the server fills:** the user's link vanished at 19:03:55 on S101. The other pool player there showed none at the next 30 s round.
  - **When the match ends:** it reappeared as the match ended, when players left (§8).
- **No server link while the server is full.** This answers the question of 2026-11-29: the user's own presence does show whether the user's server has a free slot. It does so with the same publishing delay as anyone's presence, not at once.
- **One player's link can lag.** On S103 another player kept showing a link for 61 s after the user's arrival filled the server, while the user's own presence showed none. The link reached that player's presence only at the round's end.

**A slot the user's own leave freed:**

- **Read once a second** (runs 11 and 12, the user leaving with `disconnect`), from CS2's own disconnect line to the first answer showing the change. The look itself came every 0.7 to 1 s.
  - **A link appeared:** after 1.1 s, 1.1 s, 3.1 s, 3.1 s and 4.8 s.
  - **A link renewed:** after 1.3 s and 1.3 s.
  - **Nothing changed in a minute:** once.
- **Corrected the same evening.** This section first said 4.5 to 6 s, read on S15 and S101 from the 30 s rounds. Those reads only bound the delay. The owner's experience agrees with the closer reads: friends told in Discord of a leave got in through this app within a second or two.
- **So a freed slot reaches the Web API's presence in about 1 to 5 s, mostly near 1 s.** Steam's own client sees it 1 to 1.5 s before the Web API (06 §3.1, 2026-10-25).
- The ~5 s floor of §4 holds between two renewals of one player. A first change after a quiet spell is not held back by it.
- **GSI shows none of this to a player.** The probe's cfg asked for `allplayers_id`, and no post carried `allplayers` while playing or dead-spectating.

## 4. A link is not a free slot, but a fresh one usually is

**How long links last (measured, 1 s watch of players staying on one server):**

| Phase                         | Count | Median | p90   | Max   |
| ----------------------------- | ----- | ------ | ----- | ----- |
| link shown, appear to vanish  | 238   | 57 s   | 128 s | 311 s |
| link absent, vanish to appear | 264   | 41 s   | 176 s | 435 s |

**Renewals** come at a floor of about 4 s. Of the renewals under 30 s, most were 4.5 to 5.5 s apart, and almost none under 3.8 s. Some servers renewed every ~5 s for minutes while they stayed full (S9 in run 4, S26 in run 5): every connect on those renewals got "Game is full". The probe's own connects may have caused some of those renewals.

**What a connect got, by the change it went out on** (runs 5 to 9, one connect at a time, the change seen at most 1.6 s after the previous look; "let in" counts the first connect or the one right after it):

| Change              | Let in | Game is full | No answer |
| ------------------- | ------ | ------------ | --------- |
| link appeared       | 6      | 3            | 0         |
| token renewed, link | 10     | 10           | 1         |

**Links seen late.** Links seen with a delay (the first look at a newly watched server, up to 30 s old) got in 2 of 10 times.

**Inferred:**

- A link appearing is the best sign of a free slot, about 2 in 3 here. The 0.x journal had 6 of 6.
- A renewal is a coin toss, as the 0.x journal had (24 of 45).
- A link shown for a while may be stale.
- Speed matters: what the probe saw in under a second did best.

## 5. The token does not decide; the slot does

**Measured with the old-token-first mode.**

- **The test.** On a fresh change, the probe sent the player's oldest known token, replaced long before, and then at once the current one.
- **Tally:**
  - old token let in: 7. It had been replaced 0 s, 60 s, 210 s, 499 s and 547 s before, among others. Each time the join landed;
  - old token refused, current token let in: **0**;
  - both refused: 8;
  - old refused, current unanswered: 3;
  - old unanswered: 1.
- **A token through a gap.** One case went through a gap with no link: S52 at 19:19:54. That token had shown until the server filled, was gone for 53 s, and still got the user in once the server showed a link again, 83 s after it first showed.
- **A player who moved.** The probe sent a token that player P277 had published on server S39 after P277 had moved to S130, where a link showed. CS2 printed nothing: no "connecting", no "Game is full" (19:32:51).

**Inferred:**

- A join token stays good for minutes, at least 9, for the server it came from, while its player is still there.
- It is not a one-time ticket. A resend is not wasted for being a resend.
- What the game coordinator checks is a free slot on the token's server.
- A token whose player has left that server gets no answer at all. Whether the coordinator routes by the account id inside the token or by the token itself is not settled: one moved-player case only.

## 6. CS2's answers, and when there is none

**Measured:**

- **The coordinator's answer** reaches CS2's console 390 to 630 ms after the URL is opened, median about 480 ms, from the menu and from a match alike.
- **Steam's logs:**
  - `console_log.txt` logs `ExecCommandLine` and `ExecuteSteamURL` for every `rungame`, 0.1 to 0.2 s after the open;
  - `gameprocess_log.txt` logs nothing for a refusal, as 03 §5.2 says.
- **No answer at all**, in these cases:
  - **Several connects sent within ~20 ms:** CS2 answered only one of them. Of five sent together it answered one. Of a pair sent 16 ms apart, the second was the one that connected (19:02:24).
  - **A second connect 0.2 s after an accepted one**, while CS2 loads: silently dropped (19:21:21). At the first join, connects sent 1.8 s after an accepted one got "Failed to join friend -- last joined friend id mismatch" for one of them (18:52:09). The answer differs with timing; 03's open question "Deferred or refused?" now has two observed answers and still no rule.
  - **A token of a player who has left that server** (§5).
- **CS2 can accept and still not join.** Of 18 connects the coordinator accepted on official servers, 2 failed afterwards. Each time the user left their match and ended in CS2's menu:
  - 19:08:34: "Cannot connect to gameserver … via SDR. We don't have an authorization ticket!";
  - 19:25:56: an SDR ticket came, then "Timed out attempting to connect" 12 s later.

  Steam's game log showed the leave in both. The other 16 landed.

## 7. Join timings

Measured, from the URL's open, for accepted connects that landed:

| From the menu, 4 joins          | Min    | Median | Max    |
| ------------------------------- | ------ | ------ | ------ |
| coordinator's answer            | 0.39 s | 0.41 s | 0.50 s |
| Steam's "Game server change"    | 1.9 s  | 2.0 s  | 2.0 s  |
| GSI's first post with the map   | 2.5 s  | 3.7 s  | 4.3 s  |
| the user's presence: the server | 2.8 s  | 3.2 s  | 7.6 s  |
| the user's presence: in a match | 3.0 s  | 5.3 s  | 7.6 s  |

| From a match, 11 to 14 joins                                         | Min    | Median | Max    |
| -------------------------------------------------------------------- | ------ | ------ | ------ |
| coordinator's answer                                                 | 0.39 s | 0.49 s | 0.58 s |
| Steam's line for leaving                                             | 0.38 s | 0.48 s | 0.52 s |
| Steam's line for the new server                                      | 1.7 s  | 2.1 s  | 2.2 s  |
| GSI's first post with the new map                                    | 2.9 s  | 3.5 s  | 4.4 s  |
| the user's presence: the new server, in a match (they came together) | 4.9 s  | 6.0 s  | 8.0 s  |

Observations:

- **From a match, the leave line comes first.** Steam logs it before or with the coordinator's answer, then the join line about 1.6 s later, as 03 §5.2 measured.
- **The user's arrival renews everyone's token.** The renewals on the target came 1.8 s after the connect (18:52:08.9). The probe, which then acted like the engine, sent two more connects on them before Steam's join line. They were harmless; this is the known case of 03's open questions, "a second connect 1.5-2.6 s after the first".
- **The server shows before the match in presence.** The user's presence names the new server 1 to 3 s before `game:state` turns to `game`.
- **GSI right after a join.** The first post with the map carries no `player` block. The `player` block comes 10 to 20 s later, first as a dead spectator (`observer` of a teammate), then alive at the next round. The probe never picked a team: CS2 placed the user on its own. Whether CS2 always does so was not checked; the owner has said a joining player picks the team.

## 8. A match's end on an official casual server

Measured on S103, 19:22 to 19:24:

- **GSI:** `map.phase` `gameover` at the last round, 8:3.
- **Presence:** the score reached 8 in the user's presence 3 s after GSI's `gameover`.
  - **Links at gameover:** a link appeared for everyone on the server as the last round ended, as players left, and renewed every ~5 s.
- **The map change, 25 s after `gameover`:**
  - **CS2's console:** "Server Changelevel", "Disconnecting from server: changelevel", and the new map 1.4 s later.
  - **GSI:** a menu post with no map for 2.5 s, then the new map in `warmup` with score 0:0.
  - **Presence:** `game:state` `lobby` for about 5 s, on the same server id, then `game` on the new map with no score during warmup.
  - **Steam's game log:** no "Game server change".
  - **Links after it:** the new map's link vanished within 10 s, the server full again.
- **The score's sides follow the player.** On the same server, the user showed `[ 3 : 7 ]` while another player showed `[ 7 : 3 ]` (also S9 in run 1, `[ 3 : 6 ]` against `[ 6 : 3 ]`). The sum and the larger side are the same for everyone.

## 9. Other facts seen

- **CS2's console prints the server's size at connect**, for example "Players: 17 (1 bots) / 64 humans". It also prints "<name> connected" for each player who finishes connecting. No line was seen for a player leaving.
- **Community servers:**
  - **Presence:** a CYBERSHOKE "RETAKE" server's players showed `game:mode` `casual`.
  - **The connect** went to a plain address ("Joinfriend: connecting to <ip>"), not through Valve's relay (SDR). It left the user loading in CS2's menu.
  - **The app's own rule** rejects such servers by `game:server`, `steam_display` and the server's account type (06 §10.5). Only the probe's slip of §11 reached one.
- **Presence keys seen** in the menu and in matches: `game:state`, `game:mode`, `game:map`, `game:score`, `game:server`, `steam_display`, `game:mapgroupname`, `game:xptrail`, `connect`. They match 06 §10.3.

## 10. The cost to the user, for any future experiment

- **An idle player gets voted off.** The first stay ended with "NETWORK_DISCONNECT_KICKED_VOTEDOFF" 2 min 14 s after joining: teammates voted out an idle player.
  - Steam logged the leave as a "Game server change".
  - The user's presence showed `lobby` 0.6 s later, on the old server id for 6 s more.
  - The stays that followed were kept near one minute, and no second vote came.
- **The server kicks an idle player too.** After the last hop the user stayed on S35. At 19:38:36, 7 min after joining, the server dropped them with "NETWORK_DISCONNECT_KICKED_IDLE". Steam logged it as a "Game server change", and CS2 went back to its menu.
- **Refused connects from a match.** They showed CS2's notice during play, as the owner saw on 2026-11-08.
- **Accepted connects that fail drop the user out of their match** (§6).

## 11. What went wrong in the probe

- **Bursts of connects.** Until 19:05 the probe could send several connects within milliseconds. Only one of each burst got an answer (§6), so those runs count only for timings.
- **Stale round answers.** The 30 s round first answered in one block, so an older chunk could undo a newer watch answer. This was fixed at 18:55.
- **The community server.** At 19:16 the probe joined a community server: its filter took casual mode without the official signature. It was fixed to official only, and the user left that server at 19:18:38.

## 12. What this means for the specification

These are proposals. Each rule is the owner's to change.

1. **03 §5, the join-token rule.**
   - **The premise is wrong.** "Never send a token that went out already" rests on tokens being spent by a send. §5 shows they are not: a token is good for minutes while its player stays on that server.
   - **Measured instead:**
     - the slot decides;
     - fresh changes beat old ones;
     - several connects at once lose all but one;
     - a connect during a load is lost.
   - **The rule keeps its use** against "Game is full" notices in a match and against wasted connects. Its reason in the spec needs rewriting.
   - **A choice opens:** a resend of a known token at a slot sign, such as a link appearing. Today such a sign gets a connect only if it brings a new token.
2. **03 §10 and 09's smell "two lobby attempts at once".** CS2 answers only one of several near-simultaneous connects. Two attempts that connect in the same tick (LB-6 on: `lobby-maps` beside `lobby-server`) can waste each other's connect. The engine could keep one connect in flight across attempts.
3. **09 LB-5 and LB-6, "full".**
   - A server with no link on any member is full (§2).
   - A server with a link may be full too: half of the renewals there were refused.
   - "Waiting, lobby server full" can rest on the engine's own waiting-for-slot state, as 03 §6.2 has it, rather than on links.
4. **The guard against swaps (09 LB-2, "Swaps").**
   - **The signal exists.** The user's own presence shows whether the user's own server has a free slot (§3), as fast as anyone's presence and no faster: GSI does not show it.
   - **What a guard could be:** "my own link appeared" holds a move toward a tied server. It needs one more request of the user's own presence, which the app already asks every friends round.
5. **03 §5.5 and 06 §10.4, the score.** Each player's score puts their own team first. `rounds_played` and `is_match_over` are unaffected, and nothing in the app compares sides between players today.
6. **A map change at a match's end.**
   - **GSI:** shows the menu for 2.5 s.
   - **Presence:** shows `lobby` for about 5 s.
   - **Steam's log:** shows no server change.
   - **What it touches:** with "Pause in the menu" on, `Lobby::on_cs2` sees a match turn into the menu and falls quiet. The new map's first post wakes it 2.5 s later, so nothing is lost. A member at a map change reads as out of casual for those 5 s (LB-2), which LB-7 accepts already at `gameover`.
7. **03 §16, open questions.**
   - "A refused connect from inside a match" holds again: the user stays, and Steam logs nothing.
   - New: an accepted connect can fail and leave the user in the menu, 2 of 18 here.

## 13. Not answered

- Whether the coordinator routes a token by the account id inside it or by the token: one moved-player case gave no answer.
- How fast a freed slot shows in presence after another player leaves. CS2's console prints no leaves, and GSI gives a player no list. Only the user's own leaves were timed (§3).
- Whether the ~5 s renewals on full servers come from refused join attempts, the probe's included.
- How often an accepted connect fails, beyond 2 of 18.
- Matches with friends: none were online in casual.

## 14. Data kept

- **Where:** the probe, its nine event logs and the analysis scripts are in the session's scratchpad, outside the repository. The data copies with the credential were deleted at 19:33.
- **What the logs hold.** They hold labels, not ids. They also keep CS2's console lines, with other players' names in chat lines, and the first run's lines carry server ids. They stay on this PC and will be deleted once the owner has read this note.

## 15. Sending CS2 a console command from outside, checked the same evening

Asked by the owner, to leave a match after a test join without being kicked. Checked from 19:46 to 20:46:

- **A Steam link with a command.** `steam://rungame/730/<own id>/+version`: Steam ran it (`ExecCommandLine`, `ExecuteSteamURL`), and CS2 printed nothing. A running CS2 takes `+gcconnect` from a link, and apparently nothing else.
- **`-netconport 2121 -netconpassword …`.** CS2 started with both on its command line, and opened no port. `engine2.dll` still has the net console's messages ("Unable to open netconsole on port %d", "Must send PASS command"). No binary of the game names the option.
- **`-vconsole` in the normal client.** It opened no port, and CS2 did not load `vconcomm.dll`.
- **`-tools -vconsole`, the Workshop Tools mode** (installed here):
  - CS2 listened on TCP 29000 on every address (`0.0.0.0`). The firewall allows CS2's inbound TCP on private networks.
  - **The protocol** (the third-party `libvconsole` of theokyr/CS2RemoteConsole). Each chunk is:
    - a 4-letter type, then a big-endian `0x00D40000`, then a big-endian u16 length of the whole chunk, then a u16 handle;
    - a command is `CMND` with the text and a NUL;
    - no handshake: on connect the game sends `AINF`, `CHAN`, `PRNT`, `ADON` and `CVRB`, about 0.8 MB.
  - **A command.** An `echo` sent after that first burst ran: its text came back in a `PRNT` chunk, and not in `console.log`. One sent at once got no answer.
  - **An official server refuses the client.** A join from this mode was accepted by the coordinator ("Joinfriend: connecting"). The server then dropped the client: "NETWORK_DISCONNECT_KICKED_INSECURECLIENT (Secure host does not allow insecure connection.)". So VConsole cannot serve play on official servers.
- **Other paths.**
  - `engine2.dll` names `-concommandpipe` and says it "requires -insecure", which official servers refuse in the same way.
  - The in-game console with key presses, through computer use, is left. The access dialog could not name CS2, which has no Start-menu shortcut; it offered Counter-Strike 1.6 (app 10), and the request was declined.

CS2 was started again normally at 20:46, `-steam -con_logfile console.log`. Steam's saved launch options were never changed.

**The keyboard works.** Checked at 21:00, after the Claude app was restarted with a "Counter-Strike 2" shortcut in the Start menu.

- **Access.** Computer use was granted for "Counter-Strike 2" and for `cs2.exe`. The window was brought forward by its process id; `open_application` starts a second CS2, which quits with "Only one instance".
- **What was typed.** The grave key opens the console, then `disconnect` key by key and Return. Computer use's `type` goes through the clipboard, so it is not used.
- **The result.**
  - CS2 logged "NETWORK_DISCONNECT_DISCONNECT_BY_USER";
  - Steam logged a "Game server change";
  - GSI showed the menu 0.2 s later;
  - the user's presence showed `lobby` 5 s later.
- **What CS2 shows after a join.** The join that came before landed on the team selection screen, "SPECTATE" and "AUTO SELECT", which bears out the owner's account: the joining player picks the team. GSI showed `player.activity` `textinput` while the console was open.

## 16. Tokens studied further, 21:05 to 21:31

The probe watched every official casual server its pool showed, 50 to 70 at a time, every second.

- **Stage 1 (21:05 to 21:17)** was observation only.
- **Stage 2 (21:17 to 21:31)** sent connects from the menu, and left each server it got into with `disconnect` typed in the console.
- The outer groups of the tokens were compared inside the probe. Only facts derived from them were written.

**What a token is made of** (2000 renewals, 537 snapshots of servers with two or more players):

- The middle group is the player's account id in every token.
- The outer groups behave as random numbers:
  - a renewal flips a median of 15 to 16 of their 32 bits, from 7 to 26;
  - none moved by less than 100000;
  - group 1 never equalled group 3, and they never changed by the same amount.
- **Across players of one server** the probe found no link between the tokens:
  - no group equal, except one snapshot in 537;
  - no equal XOR, difference or sum with the account id;
  - when several players renewed in one answer, none of their groups changed by the same amount.
- **Group 1 near the current time.** Group 1 fell within 400 days of the current Unix time in 65 of 2000 renewals. Chance gives about 32. That excess is unexplained.

**Inferred.** Each player's token is a value the coordinator issues per player and per change, not a counter or a time stamp. The client cannot build it from anything it knows.

**What goes with a change:**

| Change      | Count | In the same answer as a score change | Within 6 s after one |
| ----------- | ----- | ------------------------------------ | -------------------- |
| link vanish | 604   | 466 (77 %)                           | 478                  |
| link appear | 629   | 29 (5 %)                             | 111                  |
| renewal     | 2090  |                                      | 335                  |

- **Vanishing goes with the round's end.** A link mostly vanishes with the score, that is when a round ends.
- **Appearing does not.** A link appears in the middle of a round.
- **Renewals** come a median 6.8 s apart, p25 5.2 s, p10 4.9 s.

**Inferred: why a full server shows a link and renews it.**

- A freed slot shows within seconds.
- A filled slot mostly stays shown until the round ends, when the link is published again with the score.
- Between the fill and the round's end the link stands while the server is full, and each arrival or leave renews it.

**Pokes, a connect on a link that had stood 15 s unchanged.** Every other such spell got one connect; the rest were the control.

| Spell        | Count | Renewal within 8 s | Vanish within 8 s |
| ------------ | ----- | ------------------ | ----------------- |
| control      | 545   | 97 (18 %)          | 40                |
| poke refused | 21    | 3 (14 %)           | 0                 |
| poke let in  | 5     | 5, after 0.9-3.3 s | 1                 |

- **A refused connect changes nothing** that shows: its renewal rate is the control's.
- **An accepted one renews every token on the server** within about 2 s, as the user's arrival did in §7.
- **A link that stood 15 s unchanged** let in 5 times of 26. Such a link is mostly stale.

**Other checks:**

- **The player id in the link is not checked.** A token of player P402 on S75, sent as `steam://rungame/730/<the user's own id>/…`, was accepted and took the user to S75. So the token alone names the server.
- **An old token's life.** A token first seen 22.9 min earlier and replaced 22.6 min earlier, of a player still on that server, was accepted and the join landed. With §5 that makes 9 to 23 minutes at least.
- **A second connect 3.1 s after an accepted one**, once the map had loaded, behaved as a normal switch to the other server. At 0.2 s it was dropped (§6).
- **Moved players.** Only 2 moves between official servers were seen, and neither met the conditions for a send. Still not tested.
- **Costs to the user:**
  - CS2 hung, "Not Responding", 40 s after an accepted join while its window was minimized. It was killed by its process id and started again. The cause is unknown.
  - One accepted poke went unnoticed for 2.5 min, and the user was voted off at 21:29:13.

## 17. Fields of Steam's answer, and a first look with `status`, 2026-11-30 01:50 to 01:55

The watched players' presence was polled every 0.5 s from here on (owner, 2026-11-30).

**Every field of `GetPlayerLinkDetails`**, counted over 24 accounts, names only:

- **Private data:**
  - `game_id`, `game_server_steam_id`, `persona_state` and `rich_presence_kv`, all filled;
  - `game_server_ip_address`, `game_server_port`, `game_extra_info`, `broadcast_session_id` and `persona_state_flags`, all empty or zero;
  - `last_logoff_time` and `last_seen_online`, for 2;
  - `time_created`.
- **Public data:** `steamid`, `persona_name`, `profile_state`, `profile_url`, `sha_digest_avatar`, `visibility_state` and `content_country_restricted`.
- **Rich presence keys on servers:** `status`, `version`, `game:state`, `game:mode`, `game:map`, `game:score`, `game:server`, `game:xptrail`, `steam_display` and `connect`.
- **Nothing counts a server's players**, so presence cannot tell an arrival from a leave.

**`status` in CS2's console, on an official casual de_mirage server at a match's start:**

- **The output.**
  - Its header reads "players : 19 humans, 1 bots (0 max) (not hibernating) (reserved …)".
  - Each player row has its slot, time, ping and state (`active`, `spawning`).
  - Ten rows "65535 [NoChan] … challenging" stood unchanged through all 58 snapshots. What they are is unknown.
- **How often it ran.** Up arrow and Return, key by key through computer use, ran it every 1.1 to 1.2 s: each key press takes about 0.4 s. Two a second was not reached this way.
- **What it showed in 1.6 min:**
  - **The match's start.** While players connected and picked teams, the user's own token renewed every ~5 s for a minute: 11 renewals.
  - **One renewal, 0.2 s after a "connected" line.**
  - **Then none for 1.7 min.** The server went from 19 to 20 humans at about 01:52:58, and the user's link stayed, its token unchanged, until the user left.
  - **So not every arrival renews the token.** The link stood on a server at 20 humans, as §16 inferred for a server that fills mid-round. Whether 20 is casual's limit was not checked.
- **One server and 1.6 minutes is too little to conclude.** A longer run needs the user to stay on a server several minutes. Picking Spectate failed twice: a Windows text-input window took the front, and CS2 put the user on a team.

## 18. `status` against the user's own link, 2026-11-30 02:01 to 02:05

- **The run.** The user joined an official casual de_dust2 server and typed `spectate`. `status` then ran every 0.8 s (median), with gaps of 40 s and 18 s between batches. The presence was polled every 0.5 s. The user was voted off after 3.5 min, spectator or not.

| Time        | `status`                           | The user's own link               |
| ----------- | ---------------------------------- | --------------------------------- |
| 02:01:52    | 19 humans, 1 bot                   | a link shown                      |
| 02:02:40.4  | no change                          | renewed, with the score's change  |
| 02:02:49.99 | no change (sampled until 02:02:50) | renewed                           |
| 02:02:54.6  | not sampled                        | renewed                           |
| 02:02:57    | a "connected" line                 |                                   |
| 02:03:30    | 20 humans, slot 30 new             | still shown                       |
| 02:03:40.05 |                                    | vanished, with the score's change |
| 02:04:42.75 | 19 humans, slot 6 gone             | appeared at 02:04:42.69           |
| 02:04:51.65 | 20 humans, slot 31 new             | renewed at 02:04:51.86            |
| 02:05:09.55 |                                    | vanished, with the score's change |
| 02:05:22    | voted off                          |                                   |

**What it shows, one server, 3.5 minutes:**

- **A leave from a full server** showed as the link appearing in the same half second as `status` saw the slot empty.
- **An arrival** renewed the token 0.2 s after `status` showed the new player. The link then stood on the full server until the round's end, as §16 inferred.
- **Two renewals came with no change in `status`,** 7 and 2.4 s before a "connected" line. A joiner may renew the tokens when admitted, before `status` lists them. The user's own accepted connects renewed tokens 1 to 3 s after the connect, before the map loaded (§16). Not proven.
- **A freed slot stayed open for 9 s** (02:04:42.7 to 02:04:51.6).
- **What `status` shows.** The ten `65535 [NoChan] challenging` rows went to 11 when slot 6 left and stayed 11 after slot 31 came. What they count is unknown.
