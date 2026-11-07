// A small W3C WebDriver client over fetch, for the end-to-end tests: tauri-driver in front
// of msedgedriver, which drives the app's WebView2 (docs/test-plan.md, 5). No library.

/** How long a condition may take before a test fails: the page answers in milliseconds. */
export const WAIT_MS = 15_000;

/** How often a condition is looked at while waited for. */
const POLL_MS = 100;

/** Waits until `look` gives something truthy, and gives it; fails after `timeout`. */
export async function waitFor(look, what, timeout = WAIT_MS) {
  const started = Date.now();
  let last;
  while (Date.now() - started < timeout) {
    try {
      last = await look();
      if (last) return last;
    } catch (error) {
      last = error;
    }
    await new Promise((resolve) => setTimeout(resolve, POLL_MS));
  }
  throw new Error(
    `waited ${String(timeout)} ms for ${what}; last: ${String(last)}`
  );
}

export class Session {
  constructor(base, id) {
    this.base = base;
    this.id = id;
  }

  /** Starts the app at `application` through the driver at `base`. */
  static async start(base, application) {
    const answer = await call(base, "POST", "/session", {
      capabilities: { alwaysMatch: { "tauri:options": { application } } },
    });
    return new Session(base, answer.sessionId);
  }

  async end() {
    await call(this.base, "DELETE", `/session/${this.id}`).catch(
      () => undefined
    );
  }

  /** Runs `script` in the page; `arguments` are the values after it. */
  async run(script, ...args) {
    return call(this.base, "POST", `/session/${this.id}/execute/sync`, {
      script,
      args,
    });
  }

  /** The text of the first element `selector` finds, or null. */
  text(selector) {
    return this.run(
      "const e = document.querySelector(arguments[0]); return e ? e.textContent : null;",
      selector
    );
  }

  /** Whether `selector` finds an element that is not hidden by the app's own class. */
  shown(selector) {
    return this.run(
      "const e = document.querySelector(arguments[0]); return !!e && !e.closest('.hidden');",
      selector
    );
  }

  /** How many elements `selector` finds. */
  count(selector) {
    return this.run(
      "return document.querySelectorAll(arguments[0]).length;",
      selector
    );
  }

  /**
   * Clicks the first element `selector` finds. The click is dispatched in the page: the
   * window of a check run stays hidden, and a click there is the page's own event either way.
   */
  click(selector) {
    return this.run(
      "const e = document.querySelector(arguments[0]);" +
        " if (!e) throw new Error('nothing at ' + arguments[0]); e.click(); return true;",
      selector
    );
  }

  /** Puts `text` in a field the way a paste does: the whole value, then one input event. */
  paste(selector, text) {
    return this.run(
      "const e = document.querySelector(arguments[0]); e.value = arguments[1];" +
        " e.dispatchEvent(new Event('input', { bubbles: true })); return true;",
      selector,
      text
    );
  }
}

async function call(base, method, path, body) {
  const response = await fetch(`${base}${path}`, {
    method,
    headers: { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const json = await response.json();
  if (!response.ok || json.value?.error) {
    throw new Error(
      `${method} ${path}: ${json.value?.error ?? response.status} ${json.value?.message ?? ""}`
    );
  }
  return json.value;
}
