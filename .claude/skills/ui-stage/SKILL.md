---
name: ui-stage
description: How a stage of the design's plan (`design/plan.md`) is built, checked against the design and committed. Use when starting or continuing any stage of `design/plan.md`, or any change to the page's look or texts.
---

# A stage of the design

## Before the code

1. Read the stage in `design/plan.md`, then its parts:
   - `design/components.md`: anatomy, sizes and states of each part;
   - `design/texts.md`: every text in English and Russian, with keys;
   - `design/spec-changes.md`: the rules this stage changes or adds;
   - `design/as-built.md`: what earlier stages built differently from the mock-ups, and why;
   - the stage's screens in `design/screens/` (the list is in `design/README.md`).
2. For a wide lookup (where a rule lives, what 0.9.7 did), send `scout` instead of reading many files.
3. Edit the spec first: each rule the stage changes goes into `docs/spec/` as `design/spec-changes.md` lists it.

## The code

- Colours only from Steam's `sp.css` (the style test checks every one); Motiva Sans, Russian in Arial; the two button sizes; no emoji, drawn icons only.
- Texts: each key into both `ui/src/i18n/en.ts` and `ui/src/i18n/ru.ts`, the keys the stage ends removed from both. Russian is impersonal: no «мы», «ты», «вы», no imperative in hints or the tutorial.
- A row the user cannot join stays shown, with Join disabled and the reason.
- Every rule changed or added gets a test that names it (`node scripts/rules.mjs --tags` checks the names).

## Checks, in this order

1. `checker` until it reports `PASS`. Fix what it reports yourself.
2. `screen-checker` on the stage's screens. Where a difference is a choice of taste, show the owner the two images and let them decide; record what was decided in `design/as-built.md`.
3. `reviewer` on the diff. Fix the real findings; say which ones you set aside and why.
4. Read the diff yourself before the commit. A helper's report is not proof.

## The commit

- `npm run check` on the tree as it will be committed, then the commit, chained with `&&`, the message from a file, the paths named: `npm run check *> log && git commit -F msg -- <paths>`.
- The message ends with the co-author line the session prescribes.
- In the report to the owner, list what is still unverified in the real window (WebView2) and in game.
