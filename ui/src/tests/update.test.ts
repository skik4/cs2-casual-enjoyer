// The update on a fake shell (07 §10; owner, 2026-12-15): the green version at the rail's
// foot and the update's text in the footer, in the CS2 state's place.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { UpdateView } from "../contract";
import { setLanguage } from "../i18n";
import { CHECK_ANSWER_MS, megabytes, percent } from "../views/update";
import { FakeShell, snapshot } from "./fixtures";

function mount(): FakeShell {
  const parsed = new DOMParser().parseFromString(page, "text/html");
  for (const script of parsed.querySelectorAll("script")) script.remove();
  document.body.innerHTML = parsed.body.innerHTML;
  setLanguage("en");
  const shell = new FakeShell();
  const app = new App(shell);
  void shell.onSnapshot((next) => {
    app.render(next);
  });
  return shell;
}

function update(
  view: Partial<UpdateView>,
  place = false
): ReturnType<typeof snapshot> {
  const base = snapshot();
  return snapshot({
    update: {
      phase: "idle",
      version: null,
      transferred: null,
      total: null,
      answer: null,
      ...view,
    },
    maps: {
      ...base.maps,
      place: place
        ? {
            kind: "last",
            server: "90071992547409921",
            label: "Dust II",
            score: [3, 1],
            excluded: false,
            notPrime: false,
            mayLeave: false,
          }
        : null,
    },
  });
}

const notice = () =>
  document.getElementById("update-notice")?.textContent ?? "";
const element = (selector: string): HTMLElement => {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
};
const click = (selector: string) => {
  element(selector).click();
};
const hidden = (selector: string) =>
  element(selector).classList.contains("hidden");
const version = () => element("#app-version");
/** The rail's tooltip for the version, as hover shows it. */
const versionTip = (): string => {
  // The mouse comes from elsewhere: a click before it was made with the mouse on it.
  version().dispatchEvent(new MouseEvent("mouseleave"));
  version().dispatchEvent(new MouseEvent("mouseenter"));
  const text = hidden("#rail-tip") ? "" : element("#rail-tip").textContent;
  version().dispatchEvent(new MouseEvent("mouseleave"));
  return text;
};

describe("the update", () => {
  let shell: FakeShell;

  beforeEach(() => {
    shell = mount();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  // spec: 07 L9, 07 §10, 07 L7
  it("turns the version green while a version is on offer, its tooltip naming the phase", () => {
    shell.push(update({ phase: "idle" }));
    expect(version().classList.contains("offered")).toBe(false);
    expect(versionTip()).toBe("Check for updates");
    shell.push(update({ phase: "available", version: "1.0.1" }));
    expect(version().classList.contains("offered")).toBe(true);
    expect(versionTip()).toBe("Update 1.0.1 available. Update now?");
    // The offer shows nothing in the footer until the version is clicked.
    expect(notice()).toBe("");
    expect(hidden("#gsi-status")).toBe(false);
    shell.push(update({ phase: "ready", version: "1.0.1" }));
    expect(versionTip()).toBe("Update 1.0.1 downloaded. Install now?");
    shell.push(update({ phase: "downloading", version: "1.0.1" }));
    expect(versionTip()).toBe("Downloading update 1.0.1");
    shell.push(update({ phase: "waiting", version: "1.0.1" }));
    expect(versionTip()).toBe("1.0.1 downloaded, installs after the join");
    shell.push(update({ phase: "installing", version: "1.0.1" }));
    expect(versionTip()).toBe("Installing update 1.0.1 and restarting…");
    shell.push(update({ phase: "failed", version: "1.0.1" }));
    expect(version().classList.contains("offered")).toBe(true);
    expect(versionTip()).toBe(
      "Update 1.0.1 did not download; a click tries again"
    );
  });

  // spec: 07 U7, 07 U14, 07 L9
  it("updates at a click on the green version, with no question, its tooltip gone; a double click updates once", () => {
    shell.push(update({ phase: "available", version: "1.0.1" }));
    const tipShown = () => !hidden("#rail-tip");
    const installs = () =>
      shell.sent.filter((input) => input.type === "installUpdate").length;
    version().dispatchEvent(new MouseEvent("mouseenter"));
    expect(tipShown()).toBe(true);
    click("#app-version");
    expect(installs()).toBe(1);
    expect(tipShown()).toBe(false);
    // No question in the footer: nothing shows there until the download's step comes.
    expect(notice()).toBe("");
    expect(element("#update-notice").querySelector("[data-action]")).toBeNull();
    // The second click of a double click starts no second update.
    version().dispatchEvent(new MouseEvent("click", { detail: 2 }));
    expect(installs()).toBe(1);
    // A check from a click that finds a version shows the offer's question under the
    // mouse before a second click can update.
    version().dispatchEvent(new MouseEvent("mouseleave"));
    shell.push(update({ phase: "idle" }));
    version().dispatchEvent(new MouseEvent("mouseenter"));
    click("#app-version");
    expect(tipShown()).toBe(false);
    shell.push(update({ phase: "checking" }));
    shell.push(update({ phase: "available", version: "1.0.2" }));
    expect(tipShown()).toBe(true);
    expect(element("#rail-tip").textContent).toBe(
      "Update 1.0.2 available. Update now?"
    );
    version().dispatchEvent(new MouseEvent("mouseleave"));
    // A downloaded version installs at a click as well.
    shell.push(update({ phase: "ready", version: "1.0.1" }));
    click("#app-version");
    expect(installs()).toBe(2);
  });

  // spec: 07 L10, 07 U12, 07 U13, 07 U7
  it("shows the update's steps in the CS2 state's place, the server line without its label, and puts CS2 back when a download breaks off", () => {
    shell.push(update({ phase: "available", version: "1.0.1" }, true));
    expect(hidden(".footer-place-cap")).toBe(false);
    click("#app-version");
    expect(shell.sent.at(-1)).toEqual({ type: "installUpdate" });
    shell.push(
      update(
        {
          phase: "downloading",
          version: "1.0.1",
          transferred: 2_097_152,
          total: 8_388_608,
        },
        true
      )
    );
    expect(notice()).toContain("Downloading update 1.0.1");
    expect(notice()).toContain("2 of 8 MB");
    expect(hidden("#gsi-status")).toBe(true);
    expect(hidden(".footer-place-cap")).toBe(true);
    expect(element(".footer-place-name").textContent).toBe("Dust II, 3 : 1");
    expect(megabytes(116_098_843)).toBe("111");
    expect(
      percent({
        phase: "downloading",
        version: "x",
        transferred: 1,
        total: 3,
        answer: null,
      })
    ).toBe(33);
    shell.push(update({ phase: "failed", version: "1.0.1" }, true));
    expect(notice()).toBe("");
    expect(hidden("#gsi-status")).toBe(false);
    expect(hidden(".footer-place-cap")).toBe(false);
    // A click on the green version downloads again, with no question (07 U7).
    click("#app-version");
    expect(shell.sent.at(-1)).toEqual({ type: "installUpdate" });
    expect(notice()).toBe("");
    // The second click of a double click starts no second download (07 U14).
    const sent = shell.sent.length;
    version().dispatchEvent(
      new MouseEvent("click", { bubbles: true, detail: 2 })
    );
    expect(shell.sent).toHaveLength(sent);
  });

  // spec: 07 U10
  it("says a downloaded update installs once the join ends", () => {
    shell.push(update({ phase: "waiting", version: "1.0.1" }));
    expect(notice()).toBe("1.0.1 downloaded, installs after the join");
    expect(hidden("#gsi-status")).toBe(true);
  });

  // spec: 07 U16, 07 U1
  it("checks on a click on the version, and shows the answer for five seconds", () => {
    vi.useFakeTimers();
    shell.push(update({ phase: "off" }));
    expect(
      document.querySelector<HTMLButtonElement>("#app-version")?.disabled
    ).toBe(true);
    expect(versionTip()).toBe("");
    shell.push(update({ phase: "idle" }));
    click("#app-version");
    expect(shell.sent.at(-1)).toEqual({ type: "checkForUpdate" });
    shell.push(update({ phase: "checking" }));
    expect(notice()).toBe("Checking for updates…");
    expect(hidden("#gsi-status")).toBe(true);
    // A second click meanwhile does nothing; the tooltip and the pointer say so.
    expect(versionTip()).toBe("Checking for updates…");
    expect(version().classList.contains("busy")).toBe(true);
    const sent = shell.sent.length;
    click("#app-version");
    expect(shell.sent).toHaveLength(sent);
    shell.push(
      update({ phase: "idle", answer: { serial: 1, value: "latest" } })
    );
    expect(notice()).toBe("No updates available");
    vi.advanceTimersByTime(CHECK_ANSWER_MS);
    expect(notice()).toBe("");
    expect(hidden("#gsi-status")).toBe(false);
  });

  // spec: 07 U17
  it("keeps its phase in the new language", () => {
    shell.push(update({ phase: "available", version: "1.0.1" }));
    click("#language-btn");
    expect(versionTip()).toBe("Доступно обновление 1.0.1. Обновить?");
    shell.push(update({ phase: "downloading", version: "1.0.1" }));
    expect(notice()).toContain("Скачивается обновление 1.0.1");
  });
});
