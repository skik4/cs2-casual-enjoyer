// The page's languages (07 §4): English and Russian, switched at once, with plurals.

import { en } from "./en";
import { ru } from "./ru";

export type Language = "en" | "ru";

const LOCALES: Record<Language, unknown> = { en, ru };

let current: Language = "en";
const listeners = new Set<() => void>();

/** The language of the system: Russian for a Russian Windows, else English (07 I1). */
export function systemLanguage(tag: string | undefined): Language {
  return (tag ?? "").toLowerCase().trim().startsWith("ru") ? "ru" : "en";
}

export function language(): Language {
  return current;
}

/** Sets the language and redraws whatever listens (07 I2). */
export function setLanguage(next: Language): void {
  if (next === current) return;
  current = next;
  for (const listener of listeners) listener();
}

export function onLanguageChange(listener: () => void): void {
  listeners.add(listener);
}

function resolve(key: string): unknown {
  let node: unknown = LOCALES[current];
  for (const part of key.split(".")) {
    if (node === null || typeof node !== "object") return undefined;
    node = (node as Record<string, unknown>)[part];
  }
  return node;
}

function format(
  template: string,
  params: Record<string, string | number>
): string {
  return template.replace(/\{(\w+)\}/g, (_, name: string) =>
    params[name] === undefined ? "" : String(params[name])
  );
}

/** Whether `key` names a text, or a group of texts, in the current language. */
export function has(key: string): boolean {
  return resolve(key) !== undefined;
}

/** The text of `key` in the current language; the key itself when it has none. */
export function t(
  key: string,
  params: Record<string, string | number> = {}
): string {
  const raw = resolve(key);
  return typeof raw === "string" ? format(raw, params) : key;
}

/** A text about a number: one form per plural category of the language (07 I6). */
export function tPlural(
  key: string,
  count: number,
  params: Record<string, string | number> = {}
): string {
  const forms = resolve(key);
  if (forms === null || typeof forms !== "object") return key;
  const category = new Intl.PluralRules(current).select(count);
  const record = forms as Record<string, unknown>;
  const form = record[category] ?? record.other;
  return typeof form === "string"
    ? format(form, { count: formatCount(count), ...params })
    : key;
}

/** A count with thousands set apart as the language writes them (04 §10.3). */
export function formatCount(count: number): string {
  return new Intl.NumberFormat(current === "ru" ? "ru-RU" : "en-US").format(
    count
  );
}

/** All keys of a locale, for the test that both hold the same ones. */
export function keysOf(locale: unknown, prefix = ""): string[] {
  if (locale === null || typeof locale !== "object") return [prefix];
  return Object.entries(locale as Record<string, unknown>).flatMap(
    ([name, value]) => keysOf(value, prefix ? `${prefix}.${name}` : name)
  );
}

export { en, ru };
