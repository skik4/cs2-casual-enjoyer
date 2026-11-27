---
name: core-part
description: How a part of the Rust core or the adapters is specified, built, tested and committed. Use for work in `core/`, `adapters/` or `app/`: the join engine, the lobby, user state, readers of Steam's and CS2's files, GSI, settings, updates, migration.
---

# A part of the core

## Before the code

1. Find every rule the part touches in `docs/spec/`, with its reasons and its `path:line` references into 0.9.7 at `4f1b311`. For a wide lookup, send `scout`.
2. **One answer per fact.** If the part decides something the app already decides, such as whether CS2 is open, find every place that decides it and route them through one module. Say which source wins and why.
3. If the behaviour changes, edit the spec first, dated, with the owner's decision. A gap or a contradiction in the spec is a question for the owner, not a guess.

## The code

- `core/` holds pure state machines with no I/O. `adapters/` do the I/O. `app/` is the Tauri shell.
- **No magic-number waits.** Waits follow real signals: Steam's logs, GSI, Steam presence. A timeout is a named, commented fallback off the main path. A timing claim needs measured data: send `log-reader` for it. Where no signal exists, say so and let the owner decide.
- **No extra setup for players**: only the Steam Web API, GSI with the cfg the app writes, and files Steam writes on its own.

## Tests

- Every rule gets a test that names it (`node scripts/rules.mjs --tags` checks the names).
- Joins, the lobby and user state get replay tests over the anonymised fixtures in `fixtures/` (see `docs/test-plan.md` for anonymising). Raw journal records never go into the repository.

## Checks and the commit

1. `checker` until `PASS`; fix what it reports yourself.
2. `reviewer` on the diff; fix the real findings, say which you set aside and why.
3. Read the diff yourself. A helper's report is not proof.
4. `npm run check *> log && git commit -F msg -- <paths>`, never `;` or a pipe between them; the message ends with the session's co-author line.
5. A change that matters in game (joins, CS2 detection, GSI) ends with its list of what is still unverified in game. The owner checks when they play; `log-reader` reads the journal afterwards.
