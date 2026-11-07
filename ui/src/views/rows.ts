// Friend rows (02 §13) and the labels and buttons every joinable row shares (03 §11,
// 04 §10.6): a running join decides first, then the row's slot facts.

import type { FriendRow, JoinStatus } from "../contract";
import { h } from "../dom";
import { t } from "../i18n";

/** What a row knows of its target while no join runs (02 §13, 04 §10.6). */
export interface SlotFacts {
  free: boolean;
  casual: boolean;
  here?: boolean;
  over?: boolean;
  /** The label's text instead of the plain slot text. */
  idleText?: string;
}

export interface Label {
  kind:
    "busy" | "missing" | "done" | "none" | "over" | "here" | "free" | "full";
  text: string;
}

export interface ButtonLook {
  text: string;
  className: string;
  disabled: boolean;
}

/** A neutral silhouette until Steam names a picture (02 RW-1). */
export const PLACEHOLDER_AVATAR =
  "data:image/svg+xml,%3Csvg xmlns=%27http://www.w3.org/2000/svg%27 viewBox=%270 0 32 32%27 width=%2732%27 height=%2732%27%3E%3Ccircle cx=%2716%27 cy=%2716%27 r=%2716%27 fill=%27%23718096%27/%3E%3Cpath d=%27M16 8a4 4 0 110 8 4 4 0 010-8zm0 10c4.42 0 8 1.79 8 4v2H8v-2c0-2.21 3.58-4 8-4z%27 fill=%27%23ffffff%27/%3E%3C/svg%3E";

const RUNNING: (JoinStatus | null)[] = ["waiting", "connecting", "missing"];

/** The label of a row (03 §11, `statusLabel`). */
export function statusLabel(
  status: JoinStatus | null,
  facts: SlotFacts
): Label {
  switch (status) {
    case "connecting":
      return { kind: "busy", text: t("join.connecting") };
    case "waiting":
      return { kind: "busy", text: t("join.waitingForSlot") };
    case "missing":
      return { kind: "missing", text: t("join.missing") };
    case "joined":
      return { kind: "done", text: t("join.joined") };
    default:
      if (!facts.casual) return { kind: "none", text: facts.idleText ?? "" };
      if (facts.over) return { kind: "over", text: t("join.matchOver") };
      if (facts.here)
        return { kind: "here", text: facts.idleText ?? t("join.youAreHere") };
      return {
        kind: facts.free ? "free" : "full",
        text:
          facts.idleText ??
          (facts.free ? t("join.freeSlot") : t("join.noSlot")),
      };
  }
}

/** The join button: Cancel while a join runs; Join, or Wait for a slot (03 §11). */
export function joinButtonLook(
  status: JoinStatus | null,
  facts: SlotFacts
): ButtonLook {
  if (RUNNING.includes(status)) {
    return {
      text: t("common.cancel"),
      className: "action-btn cancel-btn",
      disabled: false,
    };
  }
  if (facts.casual && (facts.here || facts.over)) {
    return { text: t("common.join"), className: "action-btn", disabled: true };
  }
  const waits = facts.casual && !facts.free;
  return {
    text: waits ? t("join.waitButton") : t("common.join"),
    className: waits ? "action-btn wait-btn" : "action-btn",
    disabled: status === "joined",
  };
}

/** Whether a row's button now cancels its join. */
export function isRunning(status: JoinStatus | null): boolean {
  return RUNNING.includes(status);
}

/** A friend's slot facts (02 §13): "вы вместе" when on the user's server. */
export function friendFacts(row: FriendRow): SlotFacts {
  const facts: SlotFacts = {
    free: row.free,
    casual: row.casual,
    here: row.here,
  };
  if (!row.casual) facts.idleText = "";
  else if (row.here) facts.idleText = t("join.together");
  return facts;
}

function whereNodes(row: FriendRow): Node[] {
  if (row.casual && row.map) {
    return [
      h("span", { class: "game-map" }, row.map),
      row.score ? h("span", { class: "game-score" }, row.score) : "",
    ].filter((node): node is HTMLElement => node !== "");
  }
  return [h("span", { class: "game-text" }, row.status ?? t("join.notInCS2"))];
}

/** One friend row (02 §13): avatar, name, where they play with the label, the button. */
export function friendElement(row: FriendRow, removable: boolean): HTMLElement {
  const element = h(
    "div",
    { class: "friend", "data-id": row.steamId },
    h("img", { class: "friend-avatar", alt: "" }),
    h(
      "div",
      { class: "friend-info" },
      h("span", { class: "personaname" }),
      h(
        "span",
        { class: "game-line" },
        h("span", { class: "game-where" }),
        h("span", { class: "status-label" })
      )
    ),
    h(
      "div",
      { class: "join-section" },
      h("button", { class: "action-btn join-btn", "data-action": "join" }),
      removable
        ? h(
            "button",
            { class: "remove-fake-btn", "data-action": "remove" },
            h("img", {
              src: "/assets/icons-svg/close_24dp_000000_FILL0_wght400_GRAD0_opsz24.svg",
              alt: "",
              class: "icon-16",
            })
          )
        : null
    )
  );
  updateFriendElement(element, row);
  return element;
}

/** Updates a row in place, touching only what changed (02 RW-8). */
export function updateFriendElement(
  element: HTMLElement,
  row: FriendRow
): void {
  const facts = friendFacts(row);
  const avatar = element.querySelector<HTMLImageElement>(".friend-avatar");
  const src = row.avatar ?? PLACEHOLDER_AVATAR;
  if (avatar && avatar.getAttribute("src") !== src)
    avatar.setAttribute("src", src);
  const name = element.querySelector(".personaname");
  if (name && name.textContent !== row.name) name.textContent = row.name;
  const where = element.querySelector(".game-where");
  const nodes = whereNodes(row);
  const text = nodes.map((node) => node.textContent).join("\u0000");
  if (where && where.getAttribute("data-text") !== text) {
    where.replaceChildren(...nodes);
    where.setAttribute("data-text", text);
  }
  const label = statusLabel(row.join, facts);
  const labelElement = element.querySelector<HTMLElement>(".status-label");
  if (labelElement) {
    const className = `status-label status-${label.kind}`;
    if (labelElement.className !== className)
      labelElement.className = className;
    if (labelElement.textContent !== label.text)
      labelElement.textContent = label.text;
  }
  const look = joinButtonLook(row.join, facts);
  const button = element.querySelector<HTMLButtonElement>("[data-action=join]");
  if (button) {
    const className = `${look.className} join-btn`;
    if (button.className !== className) button.className = className;
    if (button.textContent !== look.text) button.textContent = look.text;
    if (button.disabled !== look.disabled) button.disabled = look.disabled;
    button.dataset.running = isRunning(row.join) ? "1" : "0";
  }
  const remove = element.querySelector<HTMLElement>("[data-action=remove]");
  if (remove && !remove.dataset.confirming)
    remove.title = t("friends.removeFakeFriend");
}

/** Brings a list to `rows`, in order, keeping the rows that stay (02 RW-8). */
export function renderRows(
  container: HTMLElement,
  rows: FriendRow[],
  removable: boolean
): void {
  const existing = new Map<string, HTMLElement>();
  for (const child of [...container.children]) {
    const id = (child as HTMLElement).dataset.id;
    if (id) existing.set(id, child as HTMLElement);
  }
  const wanted = new Set(rows.map((row) => row.steamId));
  for (const [id, element] of existing) {
    if (!wanted.has(id)) {
      element.remove();
      existing.delete(id);
    }
  }
  let previous: Element | null = null;
  for (const row of rows) {
    let element = existing.get(row.steamId);
    if (element) updateFriendElement(element, row);
    else element = friendElement(row, removable);
    const next: Element | null = previous
      ? previous.nextElementSibling
      : container.firstElementChild;
    if (element !== next) container.insertBefore(element, next);
    previous = element;
  }
}

/** Rows by name, ignoring case and accents (02 FL-2). */
export function byName(a: FriendRow, b: FriendRow): number {
  return a.name.localeCompare(b.name, undefined, { sensitivity: "base" });
}
