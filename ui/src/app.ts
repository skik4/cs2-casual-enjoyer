// The page: it draws the core's snapshots and sends back what the user does. Nothing here
// decides what the app does; the core does (docs/architecture.md, "UI").

import type { Shell, Snapshot } from "./contract";
import { byId, show } from "./dom";
import {
  language,
  onLanguageChange,
  setLanguage,
  systemLanguage,
  t,
} from "./i18n";
import { AccountPanel } from "./views/account";
import { GsiStatus, JoinBar, LaunchOverlay } from "./views/bars";
import { Lists } from "./views/lists";
import { MapsTab } from "./views/maps";
import { Notifications } from "./views/notifications";
import { Tutorial } from "./views/tutorial";
import { UpdateNotice } from "./views/update";

type ViewName = "friends" | "maps" | "fakeFriends";

const VIEW_IDS: Record<ViewName, string> = {
  friends: "friends-view",
  maps: "maps-view",
  fakeFriends: "fake-view",
};

/** Puts the current language into every element marked with `data-i18n` (07 I2). */
export function translateStatic(root: ParentNode = document): void {
  document.title = t("common.appTitle");
  document.documentElement.lang = language();
  for (const element of root.querySelectorAll<HTMLElement>("[data-i18n]")) {
    apply(element, element.dataset.i18n, element.dataset.i18nAttr);
    apply(element, element.dataset.i18nSecond, element.dataset.i18nAttrSecond);
  }
  byId("language-btn").textContent = language().toUpperCase();
}

function apply(
  element: HTMLElement,
  key: string | undefined,
  attribute: string | undefined
): void {
  if (!key) return;
  const text = t(key);
  if (attribute === "title") element.title = text;
  else if (attribute === "placeholder" && element instanceof HTMLInputElement)
    element.placeholder = text;
  else element.textContent = text;
}

export class App {
  snapshot: Snapshot | null = null;
  private view: ViewName = "friends";
  private languageSet = false;
  private tutorialOffered = false;
  readonly notifications: Notifications;
  readonly account: AccountPanel;
  readonly lists: Lists;
  readonly maps: MapsTab;
  readonly tutorial: Tutorial;
  private readonly updates: UpdateNotice;
  private readonly joinBar: JoinBar;
  private readonly gsi: GsiStatus;
  private readonly launch: LaunchOverlay;

  constructor(private readonly shell: Shell) {
    this.notifications = new Notifications(byId("notifications"), shell);
    this.account = new AccountPanel(shell, (card) => {
      this.notifications.showHelp(card);
    });
    this.lists = new Lists(shell);
    this.maps = new MapsTab(shell);
    this.joinBar = new JoinBar(shell);
    this.gsi = new GsiStatus(shell);
    this.launch = new LaunchOverlay(shell);
    this.updates = new UpdateNotice(shell);
    this.tutorial = new Tutorial(
      shell,
      this.lists,
      () => {
        this.notifications.showHelp("token");
      },
      () => {
        this.showView("friends");
      }
    );
    byId("tutorial-btn").addEventListener("click", () => {
      this.tutorial.start();
    });

    // 07 C6: every link leaves through the shell's allow-list, never by navigation.
    document.addEventListener("click", (event) => {
      const anchor = (event.target as HTMLElement).closest<HTMLAnchorElement>(
        "a[href]"
      );
      if (!anchor) return;
      event.preventDefault();
      const href = anchor.getAttribute("href") ?? "";
      if (href !== "#") void this.shell.openLink(href);
    });
    for (const tab of document.querySelectorAll<HTMLElement>(".view-tab")) {
      tab.addEventListener("click", () => {
        this.showView(tab.dataset.view as ViewName);
      });
    }
    byId("language-btn").addEventListener("click", () => {
      const next = language() === "en" ? "ru" : "en";
      setLanguage(next);
      this.shell.send({ type: "setLanguage", language: next });
    });
    byId("window-minimize").addEventListener("click", () => {
      this.shell.minimize();
    });
    byId("window-close").addEventListener("click", () => {
      this.shell.close();
    });
    onLanguageChange(() => {
      this.redraw();
    });
  }

  /** Starts following the core: the last snapshot, then each new one. */
  async start(): Promise<void> {
    translateStatic();
    // Listening first, then asking: a snapshot sent in between reaches the listener, one
    // sent before is the one the shell answers with.
    await this.shell.onSnapshot((snapshot) => {
      this.render(snapshot);
    });
    const first = await this.shell.snapshot();
    if (first && !this.snapshot) this.render(first);
    byId("app-version").textContent = `v${await this.shell.version()}`;
    // 02 EX-3: the bar's time left is read again every minute; it changes the bar only.
    setInterval(() => {
      this.account.draw();
    }, 60_000);
  }

  render(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    if (!this.languageSet) {
      this.languageSet = true;
      setLanguage(snapshot.language ?? systemLanguage(navigator.language));
      translateStatic();
    }
    // 07 T2: the tutorial starts by itself until it was finished or skipped once.
    if (!this.tutorialOffered) {
      this.tutorialOffered = true;
      if (!snapshot.tutorialDone) this.tutorial.start();
    }
    this.notifications.update(snapshot.notification);
    this.account.update(snapshot.account);
    this.lists.update(snapshot);
    this.maps.update(snapshot);
    this.joinBar.update(snapshot);
    this.gsi.update(snapshot.gsi, snapshot.launchOfferBusy);
    this.launch.update(snapshot.launch);
    this.updates.update(snapshot.update);
  }

  /** The language changed: everything on screen again in the new one (07 I2). */
  private redraw(): void {
    translateStatic();
    this.notifications.redraw();
    this.account.draw();
    this.lists.draw();
    this.maps.draw(true);
    this.gsi.draw();
    this.launch.draw();
    if (this.snapshot) this.joinBar.update(this.snapshot);
    this.tutorial.redraw();
    this.updates.draw();
  }

  showView(view: ViewName): void {
    this.view = view;
    for (const tab of document.querySelectorAll<HTMLElement>(".view-tab")) {
      const active = tab.dataset.view === view;
      tab.classList.toggle("active", active);
      tab.setAttribute("aria-selected", String(active));
    }
    for (const [name, id] of Object.entries(VIEW_IDS))
      show(byId(id), name === view);
    for (const tool of document.querySelectorAll<HTMLElement>(
      "[data-tool-for]"
    )) {
      show(tool, tool.dataset.toolFor === view);
    }
    this.shell.send({ type: "setView", view });
  }

  currentView(): ViewName {
    return this.view;
  }
}
