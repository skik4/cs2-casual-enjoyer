import { afterEach, describe, expect, it } from "vitest";

import {
  en,
  formatCount,
  keysOf,
  ru,
  setLanguage,
  systemLanguage,
  t,
  tPlural,
} from "../i18n";
import { rich } from "../dom";

// Emoji and pictographs; the app draws its signs as icons (CLAUDE.md, "Steam's look").
const EMOJI =
  /[\u{1F000}-\u{1FAFF}\u{2600}-\u{27BF}\u{2B00}-\u{2BFF}]|\u{FE0F}|\u{200D}/u;

afterEach(() => {
  setLanguage("en");
});

describe("the languages", () => {
  // spec: 07 I1, 07 I2
  it("pick Russian for a Russian system and English otherwise", () => {
    expect(systemLanguage("ru-RU")).toBe("ru");
    expect(systemLanguage("en-US")).toBe("en");
    expect(systemLanguage(undefined)).toBe("en");
  });

  // spec: 07 I11
  it("hold the same keys in both locales", () => {
    const plural = (key: string) =>
      key.replace(/\.(zero|one|two|few|many|other)$/, "");
    const english = new Set(keysOf(en).map(plural));
    const russian = new Set(keysOf(ru).map(plural));
    expect([...english].filter((key) => !russian.has(key))).toEqual([]);
    expect([...russian].filter((key) => !english.has(key))).toEqual([]);
  });

  // spec: 07 V13
  it("carry no emoji in any text", () => {
    for (const locale of [en, ru]) {
      for (const key of keysOf(locale)) {
        let node: unknown = locale;
        for (const part of key.split("."))
          node = (node as Record<string, unknown>)[part];
        expect(String(node), key).not.toMatch(EMOJI);
      }
    }
  });

  // spec: 07 V13
  it("ship no file that carries an emoji", () => {
    const files = import.meta.glob(
      ["../**/*.ts", "../**/*.css", "../../index.html"],
      {
        query: "?raw",
        import: "default",
        eager: true,
      }
    );
    expect(Object.keys(files).length).toBeGreaterThan(10);
    for (const [name, text] of Object.entries(files)) {
      expect(text, name).not.toMatch(EMOJI);
    }
  });

  // spec: 07 I5, 07 I8, 04 §10.3
  it("speak of numbers with each language's plurals and separators", () => {
    expect(tPlural("mapFinder.servers", 1)).toBe("1 server");
    expect(tPlural("mapFinder.servers", 5)).toBe("5 servers");
    setLanguage("ru");
    expect(tPlural("mapFinder.servers", 2)).toBe("2 сервера");
    expect(tPlural("mapFinder.servers", 5)).toBe("5 серверов");
    expect(formatCount(19510).replace(/\s/g, " ")).toBe("19 510");
    setLanguage("en");
    expect(formatCount(19510)).toBe("19,510");
  });

  // spec: 07 I4
  it("switch at once, and a missing key reads as itself", () => {
    expect(t("views.servers")).toBe("Servers");
    setLanguage("ru");
    expect(t("views.servers")).toBe("Серверы");
    expect(t("no.such.key")).toBe("no.such.key");
  });

  // spec: 07 I7
  it("draw bold and line breaks as elements, never as markup", () => {
    const nodes = rich("press **Ctrl+A**\n<img src=x>");
    expect(nodes.map((node) => node.nodeName)).toEqual([
      "#text",
      "STRONG",
      "BR",
      "#text",
    ]);
    expect(nodes[3]?.textContent).toBe("<img src=x>");
  });
});
