# As built

How each stage of [plan.md](plan.md) came out against the design, after the design session's review of its renders. Differences the review accepted are listed here, so the design and the app do not drift apart silently.

## Stage 1: the window and its style (5a8b29d, fixed in d1689f4)

Reviewed on 2026-11-27 against headless renders of the page.

- Matches: one ground and the tokens, the 720 column, the title bar, the two button sizes, outlined fields, tabs underlined only when active.
- Fixed after the review: weight 500 in place of 600 for names and titles (Motiva Sans has no 600, so 600 drew bold); the map name in a second line at 400; the tab count 4 after the name; the drawn magnifier in the nickname filter; the tutorial text left-aligned.
- Accepted as built:
  - the CS2 launch overlay in the tutorial card's look until stage 3 removes it;
  - the active tab's count in `text-2`, the others in `text-3`;
  - the column 900 wide from a 1200 px window and 1080 from 1600 px (today's L3 scaled by 720/800);
  - the footer's Steam and GitHub logo links in place of text links.

## Stage 2: the state block and one button per row (0132854)

Reviewed on 2026-11-27.

- Matches: the state block with its steps (done grey; the current line red, yellow or green; plain text), one long button per row, avatars without frames, the reasons in the second line, the attempt started last shown in the block.
- Decided in the review:
  - a sentence takes one place: the map and the score, or the map alone;
  - `joinState.missingServer` and `joinState.mapOne` ([texts.md](texts.md));
  - a map join names the map alone while connecting;
  - every row with Join off has its name in `text-2`, the joined friend and the user's map included (the renders 07 and 08 were redrawn to match).

## Stage 3: the CS2 launch in the state block (02feb62)

Reviewed on 2026-11-27.

- Matches: the five phases in the state block (title, sentence, buttons; the spinner and the warning sign before the title; no steps), the overlay gone, "Ожидание CS2" with the link "Запустить CS2" in the footer.
- Decided in the review:
  - the spinner's track is `hair`, a token, in place of the stand's 15% white (the stand now draws the same);
  - the update notice's links are weight 500, like every footer link;
  - `gsi.restart` without the imperative, and "the game state" in `gsi.active` ([texts.md](texts.md)).
- Left to the owner: whether Close or Launch takes the focus when a launch phase opens.
