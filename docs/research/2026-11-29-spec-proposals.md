# Proposals for the specification from the in-game research of 2026-11-29

Each proposal names the rule it touches, what the spec says, what was measured ([the research note](2026-11-29-joins-in-game.md), its section in brackets), and what could change. Changing a rule is the owner's decision; nothing here is applied yet. Proposals marked **record** only add measured facts and change no behaviour.

## Joining (03)

### P1. 03 §5.1, §5.5: the reason for "never resend a token" — record, and a choice

- **Now.** "Never send a token that went out already". §5.5 rests it on resends that never got in.
- **Measured.**
  - A token is no one-time ticket. A token replaced 23 minutes earlier, of a player still on that server, let the user in (§5, §16).
  - Old token first, then the current one: the old one let in 7 times, the current one never succeeded where the old failed (0 of 8).
  - The free slot decides.
- **Proposed.**
  - Rewrite the reason: a resend costs a "Game is full" notice and gains nothing unless a slot has opened, and a slot shows as a change of the link. The rule itself can stay.
  - **Choice for the owner:** allow a known token to go out again when a fresh slot sign shows (a link appearing after none) even if that token went out before. The gain is small: an appearance came with a new token in every case seen.

### P2. 03 §5.1: which change to connect on first — a choice

- **Now.** Every new token gets a connect at once. An attempt's first connect goes out on whatever token shows at its start (`why: start`).
- **Measured,** connects sent one at a time (§4, §16):

  | What the connect went out on                    | Let in         |
  | ----------------------------------------------- | -------------- |
  | a link appearing, seen within 1.6 s             | 6 of 9         |
  | a renewal, seen within 1.6 s                    | 10 of 21       |
  | a link unchanged for 15 s                       | 5 of 26        |
  | a link seen late (the first look at a server)   | 2 of 10        |
  | 0.9.7/1.0 journal: `start` / `token` / `player` | 36 / 44 / 33 % |

- **Proposed choices, the owner's:**
  - (a) When several candidates change in one iteration, connect on an appearance before a renewal. This costs nothing.
  - (b) From inside a match, skip the `start` connect on a link already standing and wait for a change: a refusal there shows a notice during play. From the menu, keep it.
  - Waiting a fixed 15 s is not proposed (no magic-number waits). The signal is "changed since the attempt saw it".

### P3. 03 §10: one connect at a time across attempts — a choice with a constant

- **Now.** Attempts run independently. Only the same token is deduplicated.
- **Measured** (§6):
  - CS2 answers only one of several connects sent within about 20 ms: of five sent together it answered one.
  - A second connect 0.2 s after an accepted one was dropped silently.
- **Matters for:** the lobby, where LB-6 runs `lobby-maps` beside `lobby-server`, and for a lobby attempt beside a plain join.
- **Proposed.**
  - All attempts send through one queue. A connect waits while another is in flight.
  - **The signal problem.** The app cannot read CS2's answer: the console log needs a launch option. A refusal leaves no signal in Steam's logs, and an acceptance shows as Steam's server change only about 2 s later.
  - **So the end of "in flight" needs a named fallback.** The measured answer time was 0.38 to 0.70 s (89 answers), so 1 s. Per CLAUDE.md the owner decides before such a constant is relied on.

### P4. 03 §4.4, §16: an accepted connect can still fail — record

- **Measured** (§6): 2 of 18 accepted connects failed afterwards, each dropping the user from their match into CS2's menu:
  - no SDR ticket;
  - an SDR ticket, then "Timed out attempting to connect" 12 s later.
- **Already right in the spec:** joined is decided by Steam and GSI, not by CS2's answer.
- **Record** under §16, open questions: the attempt then goes on from the menu.

### P5. 03 §16 "Deferred or refused?" — record

- **Measured, a second connect after an accepted one:**
  - 0.2 s after: dropped with no answer;
  - 1.8 s after, through another player: "Failed to join friend -- last joined friend id mismatch";
  - 3.1 s after, the map loaded: a normal switch to the other server (§6, §16).
- The engine already skips the user's own arrival. No change.

### P6. 03 §12, 06 §10.3: the id in the join URL and the token's make-up — record

- **Measured** (§2, §16):
  - **The id in the URL is unchecked.** `steam://rungame/730/<id>/<connect>` with the user's own id in place of the player's took the user to the player's server: the token alone names the server.
  - **A token of a player who had left that server** got no answer at all (one case).
  - **The middle group** was the player's account id in 2000 of 2000 renewals.
  - **The outer groups** behave as random values per player and per change. They have no relation between players, no counter and no time stamp, so nothing about them can be predicted.
- **Record.** The engine already follows players still on the target; no change.

### P7. 03 §5.5, 06 §10.4: what a link's changes mean — record

- **Measured** (§2, §3, §4, §16):
  - A link and its changes belong to the server: 93 % of changes show for every other player there within 2 s.
  - A link **appears** mid-round. Only 5 % of appearances came with the score.
  - A link **vanishes** at a round's end: 77 % came in the same answer as the score. So a server that fills mid-round keeps showing its link, stale, until the round ends.
  - **Renewals** come at a floor of about 4 to 5 s, median 6.8 s.
  - **The user's arrival** renews every token on the server within about 2 s.
  - **A refused connect** changes nothing: renewals within 8 s came after 14 % of refused pokes and in 18 % of the control.
  - **A slot freed by the user's own leave** shows on the remaining players 1.1 to 4.8 s later, mostly near 1 s (7 changes read once a second). A first read from the 30 s rounds, 4.5 to 6 s, was too coarse and is withdrawn.
- **Record** these in §5.5, with the owner's model of 2026-11-06 confirmed and refined: the link "hangs on stale once taken" until the round ends.

### P8. 06 §10.4: the score's sides — record

- **Measured** (§8): each player's `game:score` has their own side first. Two players on one server showed `[ 3 : 7 ]` and `[ 7 : 3 ]`.
- Rounds played and match over are unaffected.
- **Record**, so that no future rule compares sides between players.

## CS2 and GSI (05)

### P9. 05 §5.2: a server's map change after `gameover` — record

- **Measured** (§8):
  - the map changes 25 s after `gameover`;
  - GSI posts the menu with no map for 2.5 s;
  - the presence shows `game:state` `lobby` for about 5 s, on the same server id;
  - Steam's game log has no server change.
- **Record**, next to the existing note on match end.

## The lobby (09)

### P10. 09 LB-6, LB-3: when the lobby server counts as full — a change

- **Now** (as built): "full" is read from the members' links.
- **Measured** (P7):
  - no link on any member of a server means full, reliably;
  - a link does not mean a free slot: one that stood 15 s let in 1 time in 5.
- **Proposed.**
  - "Waiting, lobby server full" and LB-6's second attempt follow the engine's own waiting-for-a-slot state of `lobby-server` (03 §6.2), not the links.
  - No link on any member may count as full at once.

### P11. 09 LB-2, "Swaps": the signal for a guard — record, and the owner's rule

- **Measured** (§3):
  - in a casual match the user's own presence carries a server link;
  - it vanishes when the user's server is full and appears when a slot opens there, with the same delay as anyone's;
  - GSI does not show this.
- **Caveat** (P7): mid-round the user's own link, like anyone's, may stand stale after the server fills.
- **Proposed.**
  - Record the signal under "Swaps", replacing "Unverified: how fast a freed slot shows in Steam's presence".
  - The guard's rule itself (the priorities discussed on 2026-11-29) is the owner's to set.

### P12. 09 LB-8 and the smell "Two lobby attempts at once" — record

- **LB-8.** With "Pause in the menu" on, a map change at a match's end looks to `Lobby::on_cs2` like leaving for the menu for 2.5 s (P9). The search falls quiet, then wakes at the new map's first post. Nothing is lost. Record it.
- **The smell.** Two attempts at once are now measured to waste connects (P3). Point the smell at P3's decision.

## Testing (test-plan.md)

### P13. In-game checks by keyboard — record

- Research checks may now leave a match without the owner: computer use types `disconnect` into CS2's console, key by key.
- Two cautions:
  - an idle user is voted off after about 2 minutes;
  - CS2 hung once after a join while minimized.
- The app itself never does this: it stays within the Web API, GSI and Steam's own files (CLAUDE.md).
