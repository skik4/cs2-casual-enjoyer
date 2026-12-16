// The window's style (07 §1 to §3; design/README.md, variant 1): one ground, the design's
// colour tokens, controls nearly square, two button sizes, a title bar of square window
// buttons. Read from the page's own stylesheets and markup.

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import page from "../../index.html?raw";

/**
 * A file of the repository, read from disk: the test environment hands stylesheets to an
 * import as empty text. Built from this file's own address by hand, as the font test does.
 */
function read(path: string): string {
  const here = decodeURIComponent(import.meta.url.replace(/^file:\/\/\/?/, ""));
  return new TextDecoder().decode(
    readFileSync(here.replace(/ui\/src\/tests\/[^/]+$/, path))
  );
}

/** The stylesheets the page loads, as styles.css imports them, comments left out. */
const sheets: Record<string, string> = Object.fromEntries(
  [
    "styles.css",
    ...[
      ...read("ui/src/styles/styles.css").matchAll(
        /@import url\("\.\/([\w-]+\.css)"\)/g
      ),
    ].map((match) => match[1] ?? ""),
  ].map((name) => [
    name,
    read(`ui/src/styles/${name}`).replace(/\/\*[\s\S]*?\*\//g, ""),
  ])
);

const designTokens = read("design/tokens.json");

interface Rule {
  sheet: string;
  selectors: string[];
  declarations: Map<string, string>;
}

/** A selector list split at its own commas, not at those inside `:has(...)` and the like. */
function selectorList(head: string): string[] {
  const selectors: string[] = [];
  let depth = 0;
  let current = "";
  for (const character of head) {
    if (character === "(") depth += 1;
    if (character === ")") depth -= 1;
    if (character === "," && depth === 0) {
      selectors.push(current);
      current = "";
    } else current += character;
  }
  selectors.push(current);
  return selectors.map((selector) => selector.replace(/\s+/g, " ").trim());
}

/** Every innermost rule of every stylesheet, with its selectors and declarations. */
function rules(): Rule[] {
  const found: Rule[] = [];
  for (const [sheet, text] of Object.entries(sheets)) {
    for (const [, head = "", body = ""] of text.matchAll(
      /([^{}]+)\{([^{}]*)\}/g
    )) {
      const declarations = new Map<string, string>();
      for (const line of body.split(";")) {
        const at = line.indexOf(":");
        if (at > 0)
          declarations.set(
            line.slice(0, at).trim(),
            line
              .slice(at + 1)
              .replace(/\s+/g, " ")
              .trim()
          );
      }
      found.push({ sheet, selectors: selectorList(head), declarations });
    }
  }
  return found;
}

/** The custom properties of `:root`. */
function tokens(): Map<string, string> {
  const root = rules().find(
    (rule) => rule.sheet === "variables.css" && rule.selectors[0] === ":root"
  );
  if (!root) throw new Error("variables.css has no :root");
  return new Map(
    [...root.declarations].filter(([name]) => name.startsWith("--"))
  );
}

/** One spelling of a colour value: lower case, single spaces. */
function spelled(value: string): string {
  return value.toLowerCase().replace(/\s+/g, " ").replace(/\( /g, "(").trim();
}

/**
 * The rules whose subject is an element of `className` itself: not its children, not a
 * class that only starts with the same name, not a pseudo-element.
 */
function rulesFor(className: string): Rule[] {
  const own = new RegExp(`\\${className}(?![\\w-])`);
  return rules().filter((rule) =>
    rule.selectors.some((selector) => {
      const subject =
        selector
          .replace(/\([^()]*\)/g, "()")
          .split(/[\s>+~]+/)
          .at(-1) ?? "";
      return own.test(subject) && !subject.includes("::");
    })
  );
}

describe("the window's style", () => {
  // spec: 07 V1
  it("names the design's colours as its tokens, and no others", () => {
    const design = (
      JSON.parse(designTokens) as {
        color: { tokens: { name: string; value: string }[] };
      }
    ).color.tokens;
    const page = tokens();
    for (const { name, value } of design) {
      if (name === "join-from" || name === "join-to") continue;
      expect(spelled(page.get(`--${name}`) ?? ""), name).toBe(spelled(value));
    }
    const join = design.find((token) => token.name === "join-from");
    expect(join?.value).toBe("#47bfff");
    expect(spelled(page.get("--join") ?? "")).toBe(
      "linear-gradient(to right, #47bfff 0%, #1a44c2 60%)"
    );
    // The button texts the design names with its tokens, Steam's hover grey and white.
    const extra = new Map([
      ["--button-text", "#dfe3e6"],
      ["--button-off-text", "rgba(255, 255, 255, 0.5)"],
      ["--button-hover", "#464d58"],
      ["--white", "#fff"],
    ]);
    const colours = [...page].filter(
      ([name, value]) =>
        /#[0-9a-f]{3,8}\b|rgba?\(/i.test(value) && name !== "--shadow-menu"
    );
    const named = new Set([
      ...design.map((token) => `--${token.name}`),
      "--join",
      ...extra.keys(),
    ]);
    expect(
      colours.map(([name]) => name).filter((name) => !named.has(name))
    ).toEqual([]);
    for (const [name, value] of extra)
      expect(spelled(page.get(name) ?? ""), name).toBe(spelled(value));
  });

  // spec: 07 L2, 07 V2
  it("draws the title bar, the page and the footer on one ground, with no box on a row, bar or card", () => {
    expect(spelled(tokens().get("--ground") ?? "")).toBe("#25282e");
    for (const part of [
      ".rail",
      ".window-bar",
      ".main-content",
      ".custom-footer-bar",
    ]) {
      const backgrounds = rulesFor(part)
        .map((rule) => rule.declarations.get("background"))
        .filter(Boolean);
      expect(backgrounds, part).toEqual(["var(--ground)"]);
    }
    for (const part of [
      ".friend",
      ".account-profile",
      ".profile",
      ".account-rows",
      ".account-setup",
      ".account-step",
      ".account-setup-foot",
      ".state-block",
      ".notice",
      ".notice-text",
      ".rail-items",
      ".rail-foot",
      ".page-head",
      ".maps-status",
      ".settings-section",
      ".section-head",
      ".map-row",
      ".server-row",
      ".map-sources",
      ".source-row",
      ".pool-ask",
      ".key-row",
      ".key-field-row",
    ]) {
      for (const rule of rulesFor(part)) {
        const drawn = [...rule.declarations.keys()].filter((name) =>
          /^(background|border|border-(top|bottom|left|right)|box-shadow)$/.test(
            name
          )
        );
        expect(drawn, `${rule.selectors.join(", ")} in ${rule.sheet}`).toEqual(
          []
        );
      }
    }
  });

  // spec: 07 V2
  it("rounds controls by 2 and the lifted cards by 4, and nothing else", () => {
    const page = tokens();
    expect(page.get("--radius-control")).toBe("2px");
    expect(page.get("--radius-card")).toBe("4px");
    // The chips' 14 went with the chips (09 LB-16, 2026-12-15).
    expect(page.get("--radius-chip")).toBeUndefined();
    for (const rule of rules()) {
      const radius = rule.declarations.get("border-radius");
      if (radius === undefined) continue;
      const where = `${rule.selectors.join(", ")} in ${rule.sheet}`;
      // 50% draws a circle: a dot, a spinner, a step's number.
      expect(
        ["var(--radius-control)", "var(--radius-card)", "50%"],
        where
      ).toContain(radius);
      // The lifted cards: the tutorial's and the lobby maps window. The launch overlay's
      // card went with stage 3.
      if (radius === "var(--radius-card)")
        expect([".tutorial-modal", ".lobby-maps-window"], where).toContain(
          rule.selectors.join(", ")
        );
    }
  });

  // spec: 07 N1
  it("never hides the notices' area for good: only while it holds no notice", () => {
    const hiding = rules().filter(
      (rule) =>
        rule.declarations.get("display") === "none" &&
        rule.selectors.some((selector) =>
          /#notifications(?![\w-])/.test(selector)
        )
    );
    // 0.x hid the area and showed it from script; 1.0's script only toggles .hidden, so a
    // plain `#notifications { display: none }` kept every notice off the screen.
    expect(hiding.flatMap((rule) => rule.selectors)).toEqual([
      "#notifications:empty",
    ]);
  });

  // spec: 07 V3, 07 V4
  it("has one size for every long button and one for every square one", () => {
    const page = tokens();
    expect(page.get("--button-width")).toBe("9rem");
    expect(page.get("--button-height")).toBe("2rem");
    expect(page.get("--icon-button-size")).toBe("2rem");
    const long = [".action-btn", ".tutorial-btn", ".ghost-btn"];
    const square = [".icon-btn", ".window-btn"];
    for (const [classes, width, height] of [
      [long, "var(--button-width)", "var(--button-height)"],
      [square, "var(--icon-button-size)", "var(--icon-button-size)"],
    ] as const) {
      for (const className of classes) {
        const sizes = rulesFor(className).flatMap((rule) =>
          ["width", "height", "min-width", "max-width"]
            .filter((name) => rule.declarations.has(name))
            .map((name) => `${name}: ${rule.declarations.get(name) ?? ""}`)
        );
        expect(sizes, className).toEqual([
          `width: ${width}`,
          `height: ${height}`,
        ]);
      }
    }
  });
});

describe("the state block and the rows", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 03 §11, 07 V7
  it("draws the steps' tracks: not reached on hair, done grey, the current one red, yellow or green", () => {
    const step = rule(".step");
    expect(step.get("border-top")).toBe("2px solid var(--hair)");
    expect(step.get("color")).toBe("var(--text-3)");
    const done = rule(".step.step-done");
    expect(done.get("border-top-color")).toBe("var(--text-2)");
    expect(done.get("color")).toBe("var(--text-2)");
    for (const [tone, colour] of [
      ["red", "var(--red)"],
      ["yellow", "var(--yellow)"],
      ["green", "var(--green)"],
    ] as const) {
      const current = rule(`.step.step-${tone}`);
      expect(current.get("border-top-color"), tone).toBe(colour);
      expect(current.get("color"), tone).toBe("var(--text)");
    }
    expect(spelled(tokens().get("--red") ?? "")).toBe("#de3618");
    expect(spelled(tokens().get("--yellow") ?? "")).toBe("#ffc82c");
    expect(spelled(tokens().get("--green") ?? "")).toBe("#59bf40");
  });

  // spec: 03 §11, 02 RW-6, 07 V7
  it("turns nothing else a status colour: not the title, the names, the avatars or the rows", () => {
    const status = /var\(--(red|yellow|green)\)/;
    const touched = rules().filter((each) =>
      each.selectors.some((selector) =>
        /\.(friend|personaname|game-|row-|state-|status-)/.test(selector)
      )
    );
    expect(touched.length).toBeGreaterThan(5);
    for (const each of touched) {
      const coloured = [...each.declarations].filter(([, value]) =>
        status.test(value)
      );
      expect(coloured, `${each.selectors.join(", ")} in ${each.sheet}`).toEqual(
        []
      );
    }
    // No frame on the picture: 0.9's frame said the slot in green, blue or yellow.
    for (const each of rulesFor(".friend-avatar")) {
      expect(each.declarations.has("box-shadow"), each.sheet).toBe(false);
      expect(each.declarations.has("border"), each.sheet).toBe(false);
    }
    // A row whose Join is off has its name in the secondary grey; the word for the
    // user's own place is in Steam's online blue.
    expect(rule(".friend.off .personaname").get("color")).toBe("var(--text-2)");
    expect(rule(".row-reason.here").get("color")).toBe("var(--online)");
  });

  // spec: 02 §13, 04 §10.4, 04 §10.5, 07 V2
  it("draws every list row on one line, 40 high, the name cut past 230 and the line after it", () => {
    const page = tokens();
    expect(page.get("--row-height")).toBe("40px");
    expect(page.get("--row-height-two")).toBe("52px");
    expect(page.get("--row-gap")).toBe("4px");
    const row = rule(".friend");
    expect(row.get("height")).toBe("var(--row-height)");
    expect(row.get("gap")).toBe("14px");
    const avatar = rule(".friend-avatar");
    expect([avatar.get("width"), avatar.get("height")]).toEqual([
      "28px",
      "28px",
    ]);
    // The name, then 10 after it the line, on one baseline.
    const info = rule(".friend-info");
    expect(info.get("flex-direction")).toBeUndefined();
    expect(info.get("align-items")).toBe("baseline");
    expect(info.get("gap")).toBe("10px");
    const name = rule(".personaname");
    expect(name.get("font-size")).toBe("14.5px");
    expect(name.get("max-width")).toBe("230px");
    expect(name.get("text-overflow")).toBe("ellipsis");
    // The line: 13 grey, the dots in the third grey, a friend's word 12.5 with no dot.
    const line = rule(".game-line");
    expect(line.get("font-size")).toBe("13px");
    expect(line.get("color")).toBe("var(--text-2)");
    expect(line.get("overflow")).toBe("hidden");
    // What the row shows ends in an ellipsis where the room runs out.
    const where = rule(".game-where");
    expect(where.get("display")).toBe("block");
    expect(where.get("text-overflow")).toBe("ellipsis");
    expect(rule(".account-row .game-line").get("text-overflow")).toBe(
      "ellipsis"
    );
    expect(rule(".row-dot").get("color")).toBe("var(--text-3)");
    expect(rule(".game-line.friend-line").get("gap")).toBe("10px");
    expect(rule(".friend-line .row-reason").get("font-size")).toBe("12.5px");
    // The player sources' rows and the key's keep two lines, 52 high.
    expect(rule(".friend.two-line").get("height")).toBe(
      "var(--row-height-two)"
    );
    expect(rule(".two-line .friend-info").get("flex-direction")).toBe("column");
    expect(rule(".two-line .game-line").get("font-size")).toBe("12.5px");
  });
});

describe("the CS2 launch and the footer", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 05 §10.4, 07 V16, 07 V13
  it("draws the launch's signs before the title, 20 square: the spinner turning in Steam's blue, the warning sign in Steam's error red", () => {
    const icon = rule(".state-icon");
    expect([icon.get("width"), icon.get("height")]).toEqual(["20px", "20px"]);
    // The title they stand before is 19 medium (design/components.md, "State block").
    expect(rule(".state-title").get("font-size")).toBe("19px");
    expect(rule(".state-head").get("gap")).toBe("10px");
    const spinner = rule(".state-head .state-spinner");
    expect([spinner.get("width"), spinner.get("height")]).toEqual([
      "20px",
      "20px",
    ]);
    expect(spinner.get("color")).toBe("var(--blue)");
    const turning = rule(".loading-spinner");
    expect(turning.get("border")).toBe(
      "var(--spinner-border-width) solid var(--hair)"
    );
    expect(turning.get("border-top-color")).toBe("currentColor");
    expect(turning.get("animation")).toBe(
      "spin var(--anim-spin-duration) ease-in-out infinite"
    );
    expect(tokens().get("--anim-spin-duration")).toBe("1s");
    // The warning sign is drawn, in the design's stroke, in --red-text.
    const parsed = new DOMParser().parseFromString(page, "text/html");
    const warning = parsed.querySelector("#state-block img.state-warning");
    expect(warning?.getAttribute("alt")).toBe("");
    const svg = read(`ui/public${warning?.getAttribute("src") ?? ""}`);
    expect(svg).toContain(`stroke="${tokens().get("--red-text") ?? ""}"`);
    expect(svg).toContain(`stroke-width="1.6"`);
    // Close, then the button in Join's look, 8 apart.
    expect(rule(".state-buttons").get("gap")).toBe("8px");
  });

  // spec: 05 §6, 07 L8, 07 V6
  it("draws the footer's Launch CS2 as the app's link, in the footer's size, medium", () => {
    const link = rule(".link-btn.gsi-launch-link");
    expect(link.get("font-size")).toBe("inherit");
    expect(link.get("font-weight")).toBe("var(--font-weight-medium)");
    expect(rule(".link-btn").get("color")).toBe("var(--blue)");
    expect(rule(`.gsi-launch-link[aria-busy="true"]`).get("cursor")).toBe(
      "progress"
    );
    // The label is plain text in every state: nothing styles it as a control.
    expect(
      rules().filter((each) =>
        each.selectors.some((selector) => selector.includes(".gsi-status[role"))
      )
    ).toEqual([]);
  });
});

describe("the frame", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 07 W3, 07 V4, 07 V5
  it("holds minimise and close, each a square window button, and drags the window with the rail's top", () => {
    const parsed = new DOMParser().parseFromString(page, "text/html");
    const bar = parsed.querySelector(".window-bar");
    expect(bar?.hasAttribute("data-tauri-drag-region")).toBe(true);
    // No name: the taskbar names the window (07 W5).
    expect(bar?.textContent.trim()).toBe("");
    const buttons = [
      ...parsed.querySelectorAll<HTMLButtonElement>(".window-bar button"),
    ];
    expect(buttons.map((button) => button.id)).toEqual([
      "window-minimize",
      "window-close",
    ]);
    const drag = parsed.querySelector(".rail .rail-drag");
    expect(drag?.hasAttribute("data-tauri-drag-region")).toBe(true);
    expect(rule(".rail-drag").get("height")).toBe("var(--height-window-bar)");
    // The rail's foot: the tutorial and the language, the logos, all square window
    // buttons; the tutorial a drawn question mark whose name is its tooltip's.
    const foot = [
      ...parsed.querySelectorAll<HTMLElement>(".rail-foot .window-btn"),
    ];
    expect(
      foot.map((button) => button.id || button.getAttribute("href"))
    ).toEqual([
      "tutorial-btn",
      "language-btn",
      "steam://openurl/https://steamcommunity.com/id/skik4",
      "https://github.com/skik4",
    ]);
    expect(parsed.querySelector("#tutorial-btn img")).not.toBeNull();
    for (const button of foot) expect(button.title, button.id).toBe("");
  });

  // spec: 07 L3, 07 L1
  it("puts the content 20 after the rail and 64 before the edge at any width, its parts 22 apart", () => {
    const page = tokens();
    expect(page.get("--rail-width")).toBe("56px");
    expect(page.get("--content-left")).toBe("20px");
    expect(page.get("--content-right")).toBe("64px");
    expect(page.get("--content-top")).toBe("8px");
    expect(page.get("--zone-gap")).toBe("22px");
    expect(rule(".container").get("padding")).toBe(
      "var(--content-top) var(--content-right) 0 var(--content-left)"
    );
    expect(rule(".container").get("gap")).toBe("var(--zone-gap)");
    // No column width and no wider column for a wider window.
    expect(
      rules().filter(
        (each) =>
          each.declarations.has("max-width") &&
          each.selectors.some((selector) =>
            /app-viewport|container/.test(selector)
          )
      )
    ).toEqual([]);
    expect(sheets["responsive.css"]).toBeUndefined();
    expect(rule(".main-content").get("left")).toBe("var(--rail-width)");
    expect(rule(".custom-footer-bar").get("padding")).toBe(
      "0 var(--content-right) 0 var(--content-left)"
    );
    // The list scrolls under the head; Settings scrolls whole.
    expect(rule(".page-list").get("overflow-y")).toBe("auto");
    expect(rule(".settings-page").get("overflow-y")).toBe("auto");
  });

  // spec: 07 L4, 07 L5, 07 L7, 07 L9, 07 V5
  it("draws the rail's items 40 square with 20 icons, the open one white with a blue bar, and the tooltip in Steam's button grey", () => {
    const item = rule(".rail-item");
    expect([item.get("width"), item.get("height")]).toEqual(["40px", "40px"]);
    expect(item.get("color")).toBe("var(--text-2)");
    const icon = rule(".rail-icon");
    expect([icon.get("width"), icon.get("height")]).toEqual(["20px", "20px"]);
    const bar = rule(".rail-item.active::before");
    expect([bar.get("width"), bar.get("height")]).toEqual(["3px", "22px"]);
    expect(bar.get("background")).toBe("var(--blue)");
    const count = rule(".rail-item .tab-count");
    expect(count.get("font-size")).toBe("10.5px");
    expect(count.get("font-weight")).toBe("var(--font-weight-bold)");
    const tip = rule(".tipbox");
    expect(tip.get("background")).toBe("var(--button)");
    expect(tip.get("font-size")).toBe("12.5px");
    expect(tip.get("box-shadow")).toBe("0 2px 8px var(--shade)");
    expect(spelled(tokens().get("--shade") ?? "")).toBe("rgba(0, 0, 0, 0.5)");
    expect(spelled(tokens().get("--button") ?? "")).toBe("#3d4450");
    const version = rule(".rail-version");
    expect(version.get("font-size")).toBe("11px");
    expect(version.get("color")).toBe("var(--text-3)");
    expect(rule(".rail-version.offered").get("color")).toBe("var(--green)");
    // The green stays under the mouse: the hover's grey would hide the offer.
    expect(
      rule(".rail-version.offered:hover:not(:disabled)").get("color")
    ).toBe("var(--green)");
  });
});

describe("the notice", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 07 N1, 07 V15
  it("draws a 20 square icon, then a medium line over a grey sentence, 12 apart and centred", () => {
    const notice = rule(".notice");
    expect(notice.get("display")).toBe("flex");
    expect(notice.get("align-items")).toBe("center");
    expect(notice.get("gap")).toBe("12px");
    expect(notice.get("min-height")).toBe("40px");
    const icon = rule(".notice-icon");
    expect([icon.get("width"), icon.get("height")]).toEqual(["20px", "20px"]);
    expect(icon.get("flex")).toBe("none");
    const text = rule(".notice-text");
    expect(text.get("font-size")).toBe("13.5px");
    expect(text.get("color")).toBe("var(--text-2)");
    expect(text.get("gap")).toBe("2px");
    const line = rule(".notice-line");
    expect(line.get("font-size")).toBe("14px");
    expect(line.get("font-weight")).toBe("var(--font-weight-medium)");
    expect(line.get("color")).toBe("var(--text)");
    // A help's links are the app's one link look, in the notice's size, medium.
    const link = rule(".notice .link-btn");
    expect(link.get("font-size")).toBe("inherit");
    expect(link.get("font-weight")).toBe("var(--font-weight-medium)");
  });

  // spec: 07 N1, 07 V1, 07 V7
  it("puts the tone in the icon alone: Steam's red for errors, its yellow for warnings, the secondary grey for information", () => {
    const tones = [
      ["error", "--red-text", "#ef806c"],
      ["warning", "--yellow", "#ffc82c"],
      ["info", "--text-2", "#8b929a"],
    ] as const;
    for (const [tone, token, value] of tones) {
      expect(rule(`.notice-${tone} .notice-icon`).get("color"), tone).toBe(
        `var(${token})`
      );
      expect(spelled(tokens().get(token) ?? ""), token).toBe(value);
    }
    // The icon is its file as a mask over that colour.
    expect(rule(".notice-icon").get("background")).toBe("currentColor");
    // Nothing else of the notice takes a tone's colour.
    const toned = rules().filter(
      (each) =>
        each.selectors.some((selector) => selector.includes(".notice")) &&
        [...each.declarations.values()].some((value) =>
          /var\(--(red|red-text|yellow|green)\)/.test(value)
        )
    );
    expect(toned.flatMap((each) => each.selectors).sort()).toEqual([
      ".notice-error .notice-icon",
      ".notice-warning .notice-icon",
    ]);
  });

  // spec: 07 V12, 07 V13
  it("draws its icons on a 24 grid, stroked 1.6 with round ends, from the design's set", () => {
    const icons = rules()
      .flatMap((each) => each.selectors)
      .map((selector) => /^\.notice-icon\[data-icon="(\w+)"\]$/.exec(selector))
      .filter((match) => match !== null)
      .map((match) => match[1] ?? "");
    expect(icons.sort()).toEqual(["info", "offline", "warning"]);
    for (const icon of icons) {
      const image = rule(`.notice-icon[data-icon="${icon}"]`).get("mask-image");
      expect(image, icon).toBe(`url("/assets/icons-svg/${icon}.svg")`);
      const svg = read(`ui/public/assets/icons-svg/${icon}.svg`);
      for (const attribute of [
        `viewBox="0 0 24 24"`,
        `fill="none"`,
        `stroke-width="1.6"`,
        `stroke-linecap="round"`,
        `stroke-linejoin="round"`,
      ])
        expect(svg, `${icon}: ${attribute}`).toContain(attribute);
      // Drawn in the colour of the tone it shows, should it ever be drawn as a picture.
      const stroke = /stroke="(#[0-9a-f]{6})"/.exec(svg)?.[1];
      expect(["#ef806c", "#8b929a"], icon).toContain(stroke);
    }
  });
});

describe("the Servers tab", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  /** A path of the design's icon set (design/stand/common.mjs). */
  function designPath(name: string): string {
    const stand = read("design/stand/common.mjs");
    const path = new RegExp(String.raw`\b${name}: \[\["p", "([^"]+)"\]\]`).exec(
      stand
    )?.[1];
    expect(path, name).toBeTruthy();
    return path ?? "";
  }

  /** An icon of the app's: the design's stroke on its 24 grid, with `path` drawn. */
  function expectDrawn(file: string, path: string): void {
    const svg = read(`ui/public/assets/icons-svg/${file}`);
    for (const attribute of [
      `viewBox="0 0 24 24"`,
      `fill="none"`,
      `stroke-width="1.6"`,
      `stroke-linecap="round"`,
      `stroke-linejoin="round"`,
      `d="${path}"`,
    ])
      expect(svg, `${file}: ${attribute}`).toContain(attribute);
  }

  // spec: 04 §8.3
  it("draws the Prime tag 18 high, 11 bold in gold, outlined in gold 6 around the word, and Prime? with the outline broken", () => {
    const tag = rule(".prime-tag");
    expect(tag.get("height")).toBe("18px");
    expect(tag.get("box-sizing")).toBe("border-box");
    expect(tag.get("padding")).toBe("0 6px");
    expect(tag.get("border")).toBe("1px solid var(--gold)");
    expect(tag.get("border-radius")).toBe("var(--radius-control)");
    expect(tag.get("color")).toBe("var(--gold)");
    expect(tag.get("font-size")).toBe("11px");
    expect(tag.get("font-weight")).toBe("var(--font-weight-bold)");
    expect(tokens().get("--font-weight-bold")).toBe("700");
    expect(spelled(tokens().get("--gold") ?? "")).toBe("#d2b76a");
    expect(rule(".prime-tag.doubt").get("border-style")).toBe("dashed");
  });

  // spec: 04 §10.4, 07 V12, 07 V13
  it("draws a map's chevron, right while closed and down while open, 16 square in the secondary grey, from the design's icons", () => {
    const sign = rule(".row-sign");
    expect([sign.get("width"), sign.get("height")]).toEqual(["16px", "16px"]);
    expect(sign.get("color")).toBe("var(--text-2)");
    expect(sign.get("background")).toBe("currentColor");
    expect(rule(".map-chevron").get("mask-image")).toBe(
      `url("/assets/icons-svg/chevron-right.svg")`
    );
    expect(rule(".map-card.expanded .map-chevron").get("mask-image")).toBe(
      `url("/assets/icons-svg/chevron-down.svg")`
    );
    expectDrawn("chevron-right.svg", designPath("chevR"));
    expectDrawn("chevron-down.svg", designPath("chevD"));
    // 0.9's CSS triangle is gone.
    expect(
      rules().filter((each) =>
        each.selectors.some((selector) => selector.includes("map-expander"))
      )
    ).toEqual([]);
    // The servers sit under their map, 30 in, level with its name.
    expect(rule(".map-servers").get("margin")).toBe("var(--row-gap) 0 0 30px");
  });

  // spec: 04 §8.4, 07 L6, 07 V5
  it("draws Prime only as the design's check box: 16 square, radius 2, the edge outline off, blue with a drawn white check on", () => {
    const box = rule(".check-box");
    expect(box.get("gap")).toBe("8px");
    expect(box.get("font-size")).toBe("13px");
    expect(box.get("color")).toBe("var(--text-2)");
    const mark = rule(".check-box-mark");
    expect([mark.get("width"), mark.get("height")]).toEqual(["16px", "16px"]);
    expect(mark.get("border-radius")).toBe("var(--radius-control)");
    expect(mark.get("box-shadow")).toBe("inset 0 0 0 1px var(--edge)");
    const on = rule(`.check-box[aria-checked="true"] .check-box-mark`);
    expect(on.get("background")).toBe("var(--blue)");
    expect(on.get("box-shadow")).toBe("none");
    const check = rule(
      `.check-box[aria-checked="true"] .check-box-mark::after`
    );
    expect([check.get("width"), check.get("height")]).toEqual(["12px", "12px"]);
    expect(check.get("background")).toBe("var(--white)");
    expect(check.get("mask")).toContain(`url("/assets/icons-svg/check.svg")`);
    expectDrawn("check.svg", designPath("check"));
  });

  // spec: 04 §10.2, 04 §10.3
  it("writes the status line 13 in grey, the heads 15 medium, the counts 13.5 grey right-aligned in 70 with tabular figures, and a read in grey with a blue arc", () => {
    const status = rule(".maps-status");
    expect(status.get("font-size")).toBe("13px");
    expect(status.get("color")).toBe("var(--text-2)");
    expect(status.get("text-overflow")).toBe("ellipsis");
    expect(rule(".maps-status:empty").get("display")).toBe("none");
    const head = rule(".section-head");
    expect(head.get("font-size")).toBe("15px");
    expect(head.get("font-weight")).toBe("var(--font-weight-medium)");
    expect(head.get("color")).toBe("var(--text)");
    const count = rule(".source-count");
    expect(count.get("width")).toBe("70px");
    expect(count.get("text-align")).toBe("right");
    expect(count.get("font-size")).toBe("13.5px");
    expect(count.get("color")).toBe("var(--text-2)");
    expect(count.get("font-variant-numeric")).toBe("tabular-nums");
    expect(rule(".source-reading").get("color")).toBe("var(--text-2)");
    expect(rule(".source-reading .loading-spinner").get("color")).toBe(
      "var(--blue)"
    );
    expect(rule(".pool-ask-label").get("font-size")).toBe("13.5px");
  });

  // spec: 09 LB-1, 09 LB-16, 07 V1, 07 V12
  it("draws the in-lobby square with masks over token colours, and the lobby maps window over the shade", () => {
    const icon = rule(".lobby-icon");
    expect([icon.get("width"), icon.get("height")]).toEqual(["16px", "16px"]);
    expect(icon.get("background")).toBe("currentColor");
    expect(icon.get("mask")).toContain(
      `url("/assets/icons-svg/user-plus.svg")`
    );
    expect(rule(".lobby-btn.on .lobby-icon").get("mask-image")).toBe(
      `url("/assets/icons-svg/user-check.svg")`
    );
    const on = rule(".lobby-btn.on");
    expect(on.get("background")).toBe("var(--in-lobby)");
    expect(on.get("color")).toBe("var(--online)");
    // The window: 400 wide on the ground, radius 4, Steam's menu shadow, 22 padding,
    // 14 apart, the maps in three columns, over the whole window dimmed by the shade.
    const window = rule(".lobby-maps-window");
    expect(window.get("width")).toBe("400px");
    expect(window.get("background")).toBe("var(--ground)");
    expect(window.get("border-radius")).toBe("var(--radius-card)");
    expect(window.get("box-shadow")).toBe("var(--shadow-menu)");
    expect(window.get("padding")).toBe("22px");
    expect(window.get("gap")).toBe("14px");
    expect(window.get("z-index")).toBe("var(--z-dialog)");
    const shade = rule(".lobby-maps-shade");
    expect(shade.get("background")).toBe("var(--shade)");
    expect(shade.get("inset")).toBe("0");
    expect(shade.get("z-index")).toBe("var(--z-dialog)");
    // Over the rail and the bars too.
    expect(
      Number(tokens().get("--z-dialog")) >
        Number(tokens().get("--z-window-bar"))
    ).toBe(true);
    const grid = rule(".lobby-maps-grid");
    expect(grid.get("grid-template-columns")).toBe("repeat(3, 1fr)");
    expect(grid.get("gap")).toBe("12px 10px");
    expect(rule(".lobby-maps-title").get("font-size")).toBe("17px");
    expect(rule(".check-box.lobby-map").get("font-size")).toBe("13.5px");
    expect(rule(".check-box.lobby-map.gone").get("color")).toBe(
      "var(--text-2)"
    );
    expect(rule(".lobby-maps-hint").get("font-size")).toBe("12.5px");
    // "Change maps", 13 medium, 14 after the capital line.
    expect(rule(".state-cap-line").get("gap")).toBe("14px");
    expect(rule(".link-btn.state-maps-link").get("font-size")).toBe("13px");
    // Off before the key or any map: the links' grey of a link that cannot be followed,
    // no underline under the mouse, and no colour of the link's own to cover it.
    expect(rule(".link-btn.state-maps-link").has("color")).toBe(false);
    const off = rule(".link-btn:disabled:hover");
    expect(off.get("color")).toBe("var(--text-3)");
    expect(off.get("text-decoration")).toBe("none");
    for (const name of ["user-plus", "user-check", "users"]) {
      const svg = read(`ui/public/assets/icons-svg/${name}.svg`);
      for (const attribute of [
        `viewBox="0 0 24 24"`,
        `fill="none"`,
        `stroke-width="1.6"`,
      ])
        expect(svg, `${name}: ${attribute}`).toContain(attribute);
    }
  });
});

describe("the Account tab", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 02 AP-6, 02 AP-7, 02 §16, 07 V7
  it("draws the profile: a 48 picture, the name 17 medium, a 7 dot green, yellow or red before the line in grey", () => {
    const avatar = rule(".account-avatar");
    expect([avatar.get("width"), avatar.get("height")]).toEqual([
      "48px",
      "48px",
    ]);
    expect(avatar.get("border-radius")).toBe("var(--radius-control)");
    const name = rule(".account-name");
    expect(name.get("font-size")).toBe("17px");
    // The profile 10 above the credential's row.
    expect(rule(".account-profile").get("gap")).toBe("10px");
    expect(name.get("font-weight")).toBe("var(--font-weight-medium)");
    const status = rule(".account-status");
    expect(status.get("color")).toBe("var(--text-2)");
    expect(status.get("gap")).toBe("8px");
    const dot = rule(".account-dot");
    expect([dot.get("width"), dot.get("height")]).toEqual(["7px", "7px"]);
    expect(dot.get("border-radius")).toBe("50%");
    for (const [tone, colour] of [
      ["green", "var(--green)"],
      ["yellow", "var(--yellow)"],
      ["red", "var(--red)"],
    ] as const)
      expect(rule(`.account-dot.dot-${tone}`).get("background"), tone).toBe(
        colour
      );
    // The dot alone carries the state: the line's words stay grey.
    expect(
      rules().filter(
        (each) =>
          each.selectors.some((selector) =>
            selector.includes(".account-status")
          ) &&
          [...each.declarations.values()].some((value) =>
            /var(--(red|red-text|yellow|green))/.test(value)
          )
      )
    ).toEqual([]);
  });

  // spec: 02 AP-3, 02 SI-3, 07 V12, 07 V13
  it("numbers the setup's steps in 26 circles: edge, blue for the current, green with the drawn check once done; titles 14.5 medium, hints 12.5 grey", () => {
    const number = rule(".step-num");
    expect([number.get("width"), number.get("height")]).toEqual([
      "26px",
      "26px",
    ]);
    expect(number.get("border-radius")).toBe("50%");
    expect(number.get("box-shadow")).toBe("inset 0 0 0 1px var(--edge)");
    expect(rule(".step-num.current").get("box-shadow")).toBe(
      "inset 0 0 0 1px var(--blue)"
    );
    const done = rule(".step-num.done");
    expect(done.get("box-shadow")).toBe("inset 0 0 0 1px var(--green)");
    expect(done.get("color")).toBe("var(--green)");
    expect(rule(".step-num.done::before").get("mask")).toContain(
      `url("/assets/icons-svg/check.svg")`
    );
    expect(rule(".account-steps").get("gap")).toBe("18px");
    const title = rule(".step-title");
    expect(title.get("font-size")).toBe("14.5px");
    expect(title.get("font-weight")).toBe("var(--font-weight-medium)");
    const hint = rule(".step-hint");
    expect(hint.get("font-size")).toBe("12.5px");
    expect(hint.get("color")).toBe("var(--text-2)");
    // The help link 13.5 medium in blue, level with the titles: 26 and 14 in.
    const link = rule(".step-link");
    expect(link.get("font-size")).toBe("13.5px");
    expect(link.get("font-weight")).toBe("var(--font-weight-medium)");
    expect(link.get("color")).toBe("var(--blue)");
    expect(rule(".account-setup-foot").get("padding-left")).toBe("40px");
    // Open in Steam is in Join's look; the profile's buttons grey.
    const parsed = new DOMParser().parseFromString(page, "text/html");
    expect(parsed.getElementById("key-page-btn")?.className).toBe("action-btn");
    for (const id of ["refresh-friends-btn", "credential-btn"])
      expect(parsed.getElementById(id)?.className, id).toBe(
        "action-btn cancel-btn"
      );
  });
});

describe("the tutorial's card", () => {
  /** The declarations of the one rule whose selector is `selector`. */
  function rule(selector: string): Map<string, string> {
    const found = rules().filter((each) => each.selectors.includes(selector));
    expect(
      found.map((each) => each.sheet),
      selector
    ).toHaveLength(1);
    return found[0]?.declarations ?? new Map<string, string>();
  }

  // spec: 07 T4
  it("rings a button tight and a zone of the window a little away, and keeps room for the ring at the scrolling pages' edges, so it is not cut", () => {
    const ring = rules().find((each) =>
      each.selectors.includes(".tutorial-highlight")
    );
    expect(ring?.declarations.get("outline")).toBe(
      "var(--tutorial-ring) solid var(--chip-on)"
    );
    expect(ring?.declarations.get("outline-offset")).toBe(
      "var(--tutorial-ring-offset, 0px)"
    );
    // Tight on a button, a gap from a zone of the window.
    const zone = rules().find((each) =>
      each.selectors.includes(".tutorial-highlight.setting-row")
    );
    expect(zone?.selectors).toContain(".tutorial-highlight:not(button, a)");
    expect(zone?.declarations.get("--tutorial-ring-offset")).toBe(
      "var(--tutorial-ring-gap)"
    );
    // The frames carry the whole outline, so a target's own "outline: none" loses.
    const frames = rules()
      .filter((each) => each.sheet.includes("tutorial"))
      .filter((each) => each.declarations.has("outline"))
      .filter((each) => !each.selectors.includes(".tutorial-highlight"))
      .map((each) => [
        each.declarations.get("outline"),
        each.declarations.get("outline-offset"),
      ]);
    expect(frames).toEqual([
      [
        "var(--tutorial-ring) solid var(--chip-on)",
        "var(--tutorial-ring-offset, 0px)",
      ],
      [
        "var(--tutorial-ring) solid var(--blue)",
        "var(--tutorial-ring-offset, 0px)",
      ],
    ]);
    for (const page of [".page-list", ".settings-page"]) {
      const room = rules().find((each) => each.selectors.includes(page));
      expect(room?.declarations.get("padding"), page).toBe(
        "var(--tutorial-ring-room)"
      );
      expect(room?.declarations.get("margin"), page).toBe(
        "calc(-1 * var(--tutorial-ring-room))"
      );
      // The foot keeps its edge: the footer would cover the ring there.
      expect(room?.declarations.get("margin-bottom"), page).toBe("0");
    }
    const variables = rules()
      .filter((each) => each.selectors.includes(":root"))
      .map((each) => each.declarations);
    const value = (name: string) =>
      Number.parseFloat(
        variables.map((each) => each.get(name)).find(Boolean) ?? "NaN"
      );
    expect(value("--tutorial-ring-gap")).toBeGreaterThan(0);
    expect(value("--tutorial-ring-room")).toBeGreaterThanOrEqual(
      value("--tutorial-ring") + value("--tutorial-ring-gap")
    );
  });

  // spec: 07 §5, 07 V12
  it("draws the tutorial's key caps: 22 x 20, an edge outline, 11 bold, the arrows drawn 12", () => {
    const line = rule(".tutorial-keys");
    expect(line.get("font-size")).toBe("12px");
    expect(line.get("color")).toBe("var(--text-3)");
    const cap = rule(".key-cap");
    expect(cap.get("min-width")).toBe("22px");
    expect(cap.get("height")).toBe("20px");
    expect(cap.get("box-shadow")).toBe("inset 0 0 0 1px var(--edge)");
    expect(cap.get("border-radius")).toBe("var(--radius-control)");
    expect(cap.get("font-size")).toBe("11px");
    expect(cap.get("font-weight")).toBe("var(--font-weight-bold)");
    expect(cap.get("color")).toBe("var(--text-2)");
    const arrow = rule(".key-arrow");
    expect([arrow.get("width"), arrow.get("height")]).toEqual(["12px", "12px"]);
    expect(arrow.get("mask")).toContain("arrow-left.svg");
    expect(rule(".key-arrow-right").get("mask-image")).toContain(
      "arrow-right.svg"
    );
    for (const name of ["arrow-left", "arrow-right"]) {
      const svg = read(`ui/public/assets/icons-svg/${name}.svg`);
      for (const attribute of [
        `viewBox="0 0 24 24"`,
        `fill="none"`,
        `stroke-width="1.6"`,
      ])
        expect(svg, `${name}: ${attribute}`).toContain(attribute);
    }
  });
});
