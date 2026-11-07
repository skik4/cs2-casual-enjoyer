// Every character the app shows exists in every shipped Motiva face, Cyrillic aside, which
// Steam's own stack draws in Arial (07 V11, V12).

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { en, keysOf, ru } from "../i18n";

const FACES = [
  "MotivaSans-Regular.ttf",
  "MotivaSans-RegularItalic.ttf",
  "MotivaSans-Medium.ttf",
  "MotivaSans-Bold.ttf",
];

/** The characters a TrueType face maps to a glyph: its `cmap`, format 4 or 12. */
export function coveredCharacters(font: Uint8Array): Set<number> {
  const view = new DataView(font.buffer, font.byteOffset, font.byteLength);
  const tables = view.getUint16(4);
  let cmap = -1;
  for (let index = 0; index < tables; index += 1) {
    const record = 12 + index * 16;
    const tag = String.fromCharCode(...font.subarray(record, record + 4));
    if (tag === "cmap") cmap = view.getUint32(record + 8);
  }
  if (cmap < 0) throw new Error("no cmap");
  const subtables = view.getUint16(cmap + 2);
  let best = -1;
  let bestFormat = 0;
  for (let index = 0; index < subtables; index += 1) {
    const record = cmap + 4 + index * 8;
    const platform = view.getUint16(record);
    const encoding = view.getUint16(record + 2);
    const offset = cmap + view.getUint32(record + 4);
    const format = view.getUint16(offset);
    const unicode =
      platform === 0 || (platform === 3 && (encoding === 1 || encoding === 10));
    if (unicode && (format === 12 || (format === 4 && bestFormat !== 12))) {
      best = offset;
      bestFormat = format;
    }
  }
  if (best < 0) throw new Error("no Unicode cmap");
  const covered = new Set<number>();
  if (bestFormat === 12) {
    const groups = view.getUint32(best + 12);
    for (let index = 0; index < groups; index += 1) {
      const group = best + 16 + index * 12;
      const first = view.getUint32(group);
      const last = view.getUint32(group + 4);
      for (let code = first; code <= last; code += 1) covered.add(code);
    }
    return covered;
  }
  const segments = view.getUint16(best + 6) / 2;
  const ends = best + 14;
  const starts = ends + segments * 2 + 2;
  const deltas = starts + segments * 2;
  const ranges = deltas + segments * 2;
  for (let segment = 0; segment < segments; segment += 1) {
    const end = view.getUint16(ends + segment * 2);
    const start = view.getUint16(starts + segment * 2);
    const delta = view.getInt16(deltas + segment * 2);
    const rangeAt = ranges + segment * 2;
    const range = view.getUint16(rangeAt);
    for (let code = start; code <= end && code !== 0xffff; code += 1) {
      let glyph: number;
      if (range === 0) {
        glyph = (code + delta) & 0xffff;
      } else {
        const at = rangeAt + range + (code - start) * 2;
        const raw = view.getUint16(at);
        glyph = raw === 0 ? 0 : (raw + delta) & 0xffff;
      }
      if (glyph !== 0) covered.add(code);
    }
  }
  return covered;
}

/**
 * A shipped face on disk. Built from this file's own address by hand: the DOM test
 * environment's `URL` does not resolve a Windows file address.
 */
function fontPath(face: string): string {
  const here = decodeURIComponent(import.meta.url.replace(/^file:\/\/\/?/, ""));
  return here.replace(/src\/tests\/[^/]+$/, `public/assets/fonts/${face}`);
}

/** Every text value of a locale. */
function texts(locale: unknown): string[] {
  return keysOf(locale).map((key) => {
    let node: unknown = locale;
    for (const part of key.split("."))
      node = (node as Record<string, unknown>)[part];
    return String(node);
  });
}

/** The string literals of the page's own code, which it may show as they are. */
function literals(source: string): string[] {
  return [
    ...source.matchAll(
      /"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`/g
    ),
  ].map((match) => match[0]);
}

/** Not drawn by Motiva: Cyrillic draws in Arial (07 V11), and line breaks are no glyphs. */
function shown(character: string): boolean {
  const code = character.codePointAt(0) ?? 0;
  return !(code >= 0x0400 && code <= 0x04ff) && character !== "\n";
}

describe("the shipped faces", () => {
  // spec: 07 V12, 07 V10, 07 V11
  it("hold every character the app shows, Cyrillic aside", () => {
    const sources = import.meta.glob(
      ["../*.ts", "../views/*.ts", "../../index.html"],
      {
        query: "?raw",
        import: "default",
        eager: true,
      }
    );
    const characters = new Set<string>();
    for (const text of [...texts(en), ...texts(ru)]) {
      for (const character of text)
        if (shown(character)) characters.add(character);
    }
    for (const source of Object.values(sources)) {
      for (const literal of literals(source)) {
        for (const character of literal)
          if (shown(character)) characters.add(character);
      }
    }
    expect(characters.size).toBeGreaterThan(60);
    for (const face of FACES) {
      const covered = coveredCharacters(readFileSync(fontPath(face)));
      // The reading itself: Latin is there, Cyrillic is not (07 V11).
      expect(covered.has(0x41), face).toBe(true);
      expect(covered.has(0x0414), face).toBe(false);
      const missing = [...characters].filter(
        (character) => !covered.has(character.codePointAt(0) ?? 0)
      );
      expect(
        missing.map(
          (character) =>
            `U+${(character.codePointAt(0) ?? 0).toString(16).toUpperCase()}`
        ),
        face
      ).toEqual([]);
    }
  });
});
