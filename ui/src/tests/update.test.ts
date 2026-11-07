// The footer's update notice on a fake shell (07 §10).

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

function update(view: Partial<UpdateView>): ReturnType<typeof snapshot> {
  return snapshot({
    update: {
      phase: "idle",
      version: null,
      transferred: null,
      total: null,
      answer: null,
      ...view,
    },
  });
}

const notice = () =>
  document.getElementById("update-notice")?.textContent ?? "";
const click = (selector: string) => {
  document.querySelector<HTMLElement>(selector)?.click();
};

describe("the update notice", () => {
  let shell: FakeShell;

  beforeEach(() => {
    shell = mount();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  // spec: 07 U7, 07 U14
  it("asks before it installs, with the keyboard on No, and Yes installs", () => {
    shell.push(update({ phase: "available", version: "1.0.1" }));
    expect(notice()).toContain("Update 1.0.1 available");
    click("[data-action=install]");
    expect(notice()).toContain("Install update 1.0.1? The app restarts");
    expect(document.activeElement?.getAttribute("data-action")).toBe("no");
    click("[data-action=no]");
    expect(notice()).toContain("Update 1.0.1 available");
    expect(shell.sent.some((input) => input.type === "installUpdate")).toBe(
      false
    );
    click("[data-action=install]");
    click("[data-action=yes]");
    expect(shell.sent.at(-1)).toEqual({ type: "installUpdate" });
  });

  // spec: 07 U12, 07 U13
  it("shows the download in MB once its size is known, and Retry after it broke off", () => {
    shell.push(
      update({
        phase: "downloading",
        version: "1.0.1",
        transferred: 2_097_152,
        total: 8_388_608,
      })
    );
    expect(notice()).toContain("Downloading update 1.0.1");
    expect(notice()).toContain("2 of 8 MB");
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
    shell.push(update({ phase: "failed", version: "1.0.1" }));
    expect(notice()).toContain("Update 1.0.1 did not download");
    click("[data-action=retry]");
    expect(shell.sent.at(-1)).toEqual({ type: "installUpdate" });
  });

  // spec: 07 U10
  it("says a downloaded update installs once the join ends", () => {
    shell.push(update({ phase: "waiting", version: "1.0.1" }));
    expect(notice()).toBe(
      "Update 1.0.1 downloaded: it installs once the join ends"
    );
  });

  // spec: 07 U16, 07 U1
  it("checks on a click on the version, and shows the answer for five seconds", () => {
    vi.useFakeTimers();
    shell.push(update({ phase: "off" }));
    expect(
      document.querySelector<HTMLButtonElement>("#app-version")?.disabled
    ).toBe(true);
    shell.push(update({ phase: "idle" }));
    click("#app-version");
    expect(shell.sent.at(-1)).toEqual({ type: "checkForUpdate" });
    shell.push(update({ phase: "checking" }));
    expect(notice()).toBe("Checking for updates…");
    shell.push(
      update({ phase: "idle", answer: { serial: 1, value: "latest" } })
    );
    expect(notice()).toBe("No updates available");
    vi.advanceTimersByTime(CHECK_ANSWER_MS);
    expect(notice()).toBe("");
  });

  // spec: 07 U17, 07 U15
  it("keeps its phase in the new language, and a question goes with its offer", () => {
    shell.push(update({ phase: "available", version: "1.0.1" }));
    click("[data-action=install]");
    click("#language-btn");
    expect(notice()).toContain("Установить обновление 1.0.1?");
    shell.push(update({ phase: "downloading", version: "1.0.1" }));
    shell.push(update({ phase: "available", version: "1.0.1" }));
    expect(notice()).toContain("Доступно обновление 1.0.1");
  });
});
