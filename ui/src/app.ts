// The page: it draws the core's snapshots and sends back what the user does. Nothing here
// decides what the app does; the core does (docs/architecture.md, "UI").

import type { Shell, Snapshot, ViewName } from "./contract";
import { byId, show } from "./dom";
import {
  language,
  onLanguageChange,
  setLanguage,
  systemLanguage,
  t,
} from "./i18n";
import { AccountTab } from "./views/account";
import { GsiStatus } from "./views/bars";
import { CustomFriends } from "./views/custom";
import { Lists } from "./views/lists";
import { LobbyMaps } from "./views/lobby";
import { MapsTab } from "./views/maps";
import { Notifications } from "./views/notifications";
import { FooterPlace } from "./views/place";
import { RailTips } from "./views/rail";
import { Settings } from "./views/settings";
import { StateBlock } from "./views/state";
import { Tutorial } from "./views/tutorial";
import { UpdateNotice } from "./views/update";

/** Every page (07 L4): Friends, Servers, Settings, the core's friends, maps and account. */
const VIEW_IDS: Record<ViewName, string> = {
  friends: "friends-view",
  maps: "maps-view",
  account: "account-view",
};

/** How often the token's minutes are counted again (02 EX-3); display only. */
export const CLOCK_MS = 60_000;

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
  private startTabChosen = false;
  readonly notifications: Notifications;
  readonly account: AccountTab;
  readonly lists: Lists;
  readonly maps: MapsTab;
  readonly tutorial: Tutorial;
  private readonly updates: UpdateNotice;
  private readonly state: StateBlock;
  private readonly lobbyMaps: LobbyMaps;
  private readonly custom: CustomFriends;
  private readonly settings: Settings;
  private readonly gsi: GsiStatus;
  private readonly place: FooterPlace;
  private readonly tips: RailTips;

  constructor(private readonly shell: Shell) {
    this.notifications = new Notifications(
      byId("notifications"),
      shell,
      (field) => {
        this.editAccount(field);
      },
      () => this.setupOnScreen()
    );
    this.account = new AccountTab(shell, (card) => {
      this.notifications.showHelp(card);
    });
    this.lists = new Lists(shell);
    this.maps = new MapsTab(shell);
    this.state = new StateBlock(shell);
    this.lobbyMaps = new LobbyMaps(shell);
    this.state.onEditMaps = (link) => {
      this.lobbyMaps.open(link);
    };
    this.state.onMapsLink = (usable) => {
      if (!usable) this.lobbyMaps.close();
    };
    this.settings = new Settings(shell);
    this.custom = new CustomFriends(shell);
    this.gsi = new GsiStatus(shell);
    this.updates = new UpdateNotice(shell);
    this.place = new FooterPlace(shell);
    this.tips = new RailTips();
    // The update's text takes the CS2 state's place, and the server line drops its
    // label meanwhile (owner, 2026-12-15).
    this.updates.onText = (shown) => {
      show(byId("gsi-status"), !shown);
      this.place.setLabelled(!shown);
    };
    this.tutorial = new Tutorial(shell, this.lists, (view) => {
      this.showView(view);
    });
    // 07 T8: the tutorial's end leaves Settings for Friends, unless the account still needs
    // its setup.
    this.tutorial.onMockJoin = (join, row) => {
      this.state.showTutorialJoin(join, row);
    };
    this.tutorial.onRunning((running) => {
      this.custom.tutorial = running;
      this.maps.tutorial = running;
      if (!running) this.showView(this.needsSetup() ? "account" : "friends");
    });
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
    // The rail's items are named before the first snapshot too.
    this.tips.draw();
    // Listening first, then asking: a snapshot sent in between reaches the listener, one
    // sent before is the one the shell answers with.
    await this.shell.onSnapshot((snapshot) => {
      this.render(snapshot);
    });
    const first = await this.shell.snapshot();
    if (first && !this.snapshot) this.render(first);
    byId("app-version").textContent = `v${await this.shell.version()}`;
    setInterval(() => {
      this.tick();
    }, CLOCK_MS);
  }

  /**
   * 02 EX-3: every minute the token's minutes are counted again, on the Account tab and
   * in `notice.tokenSoon`. Its state is the core's, which wakes as the state changes.
   */
  tick(): void {
    this.account.draw();
    this.notifications.tick();
  }

  /** Whether the account cannot work yet, so the Account tab shows its setup (02 AP-1). */
  private needsSetup(): boolean {
    return this.snapshot?.account.panel === "setup";
  }

  /**
   * Whether the setup is on screen: the Account tab shows it, forced or for editing. A
   * notice's New token would open it again, so every notice drops New token (02 NT-2).
   */
  private setupOnScreen(): boolean {
    return (
      this.view === "account" &&
      this.snapshot !== null &&
      this.snapshot.account.panel !== "working"
    );
  }

  /**
   * A notice's New token, Enter key or Account (02 NT-2): the Account tab, its setup open
   * for editing, the keyboard in the token field or the SteamID64 field.
   */
  editAccount(field?: "steamId"): void {
    this.showView("account");
    this.account.edit(field ?? "auth");
  }

  render(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    if (!this.languageSet) {
      this.languageSet = true;
      setLanguage(snapshot.language ?? systemLanguage(navigator.language));
      translateStatic();
    }
    // 07 L4: the tab is not stored. A start whose account cannot work yet opens the Account
    // tab with its setup: the first start, and a start with yesterday's token (02 AP-1,
    // ST-3); every other start opens Friends.
    if (!this.startTabChosen) {
      this.startTabChosen = true;
      if (snapshot.account.panel === "setup") this.showView("account");
    }
    // 07 T2: the tutorial starts by itself until it was finished or skipped once.
    if (!this.tutorialOffered) {
      this.tutorialOffered = true;
      if (!snapshot.tutorialDone) this.tutorial.start();
    }
    this.notifications.update(snapshot.notification);
    // The account's panel may have turned to or from the setup under the same notice.
    this.notifications.refresh();
    this.account.update(snapshot.account);
    this.lists.update(snapshot);
    this.maps.update(snapshot);
    this.state.update(snapshot);
    this.lobbyMaps.draw(snapshot.lobby);
    this.settings.update(snapshot);
    this.custom.update(snapshot.custom);
    this.gsi.update(snapshot.gsi, snapshot.launchOfferBusy);
    this.updates.update(snapshot.update);
    this.place.update(
      snapshot.maps.place,
      snapshot.lobby.canStart || snapshot.lobby.running
    );
    this.tips.draw();
  }

  /** The language changed: everything on screen again in the new one (07 I2). */
  private redraw(): void {
    translateStatic();
    this.notifications.redraw();
    this.account.draw();
    this.lists.draw();
    this.maps.draw(true);
    this.gsi.draw();
    this.state.draw();
    this.lobbyMaps.draw(this.snapshot?.lobby ?? null, true);
    this.custom.redraw();
    this.tutorial.redraw();
    this.updates.draw();
    this.place.draw();
    this.tips.draw();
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
    this.state.setPage(view);
    this.notifications.refresh();
    this.shell.send({ type: "setView", view });
  }

  currentView(): ViewName {
    return this.view;
  }
}
