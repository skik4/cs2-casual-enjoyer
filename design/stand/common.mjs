// Invented people for the mock-ups, Russian plurals for "servers", and the drawn icons.

export const P = {
  me: { n: "Игрок", l: "И", c: "#2b5fae" },
  misha: { n: "Миша", l: "М", c: "#6a4c9c" },
  kolya: { n: "Коля", l: "К", c: "#1f6f7c" },
  dima: { n: "Дима", l: "Д", c: "#8a5b22" },
  lesha: { n: "Лёша", l: "Л", c: "#2f6c2b" },
  sasha: { n: "Саша", l: "С", c: "#8c2c46" },
  zhenya: { n: "Женя", l: "Ж", c: "#4c5664" },
  vova: { n: "Вова", l: "В", c: "#7b6a2b" },
  tanya: { n: "Таня", l: "Т", c: "#7c3b6e" },
  olya: { n: "Оля", l: "О", c: "#2b5fae" },
  igor: { n: "Игорь", l: "И", c: "#7b6a2b" },
};
const shade = (hex, k = 0.55) => {
  const n = parseInt(hex.slice(1), 16);
  const f = (v) =>
    Math.max(0, Math.round(v * k))
      .toString(16)
      .padStart(2, "0");
  return "#" + f(n >> 16) + f((n >> 8) & 255) + f(n & 255);
};
export const avBg = (p) =>
  `background:linear-gradient(135deg, ${p.c} 0%, ${shade(p.c)} 100%)`;
export const servers = (n) =>
  `${n} ${n % 10 === 1 && n % 100 !== 11 ? "сервер" : [2, 3, 4].includes(n % 10) && ![12, 13, 14].includes(n % 100) ? "сервера" : "серверов"}`;

// the Settings page's cog (2026-12-15): eight teeth on a ring, around a hub
const cogPath = (() => {
  const teeth = 8,
    outer = 9.2,
    inner = 7.2,
    step = (Math.PI * 2) / teeth,
    at = (a, r) =>
      [12 + r * Math.cos(a), 12 + r * Math.sin(a)]
        .map((v) => v.toFixed(2))
        .join(" ");
  const points = [];
  for (let i = 0; i < teeth; i++) {
    const a = i * step;
    points.push(
      at(a - step * 0.28, inner),
      at(a - step * 0.16, outer),
      at(a + step * 0.16, outer),
      at(a + step * 0.28, inner)
    );
  }
  return `M${points.join(" L")} Z`;
})();

// ---------- icons: one geometry, three treatments ----------
// each: list of [kind, data, closed?]; kind p=path, c=circle(cx,cy,r), r=rect(x,y,w,h,rx)
const G = {
  check: [["p", "M5 12.5l4.5 4.5L19 7.5"]],
  x: [["p", "M7 7l10 10M17 7L7 17"]],
  pause: [
    ["r", [7, 6, 3.4, 12, 1], 1],
    ["r", [13.6, 6, 3.4, 12, 1], 1],
  ],
  ring: [
    ["c", [12, 12, 7.5]],
    ["c", [12, 12, 2.6], 1],
  ],
  user: [
    ["c", [12, 8, 3.8], 1],
    ["p", "M5 19.5c.7-3.6 3.5-5.8 7-5.8s6.3 2.2 7 5.8", 1],
  ],
  userPlus: [
    ["c", [9.5, 8, 3.6], 1],
    ["p", "M3 19.5c.6-3.4 3.3-5.5 6.5-5.5s5.9 2.1 6.5 5.5", 1],
    ["p", "M19 8.2v6M16 11.2h6"],
  ],
  userCheck: [
    ["c", [9.5, 8, 3.6], 1],
    ["p", "M3 19.5c.6-3.4 3.3-5.5 6.5-5.5s5.9 2.1 6.5 5.5", 1],
    ["p", "M15.8 11.4l2 2 4-4.2"],
  ],
  users: [
    ["c", [8.5, 7.8, 3.3], 1],
    ["p", "M2.8 19c.5-3.1 2.9-5 5.7-5s5.2 1.9 5.7 5", 1],
    ["p", "M15.6 10.6a3 3 0 1 0-1-5.8M16.4 14.1c2.3.4 4.1 2.1 4.6 4.9"],
  ],
  flag: [
    ["p", "M6 21V4"],
    ["p", "M6.8 4.2h11l-2.6 4.1 2.6 4.1h-11z", 1],
  ],
  search: [
    ["c", [10.5, 10.5, 6.5]],
    ["p", "M15.4 15.4L20 20"],
  ],
  loop: [
    [
      "p",
      "M4 12a8 8 0 0 1 13.7-5.6L20 8.6M20 4v4.6h-4.6M20 12a8 8 0 0 1-13.7 5.6L4 15.4M4 20v-4.6h4.6",
    ],
  ],
  play: [["p", "M8 5.5v13l10.5-6.5z", 1]],
  chevR: [["p", "M9.5 6.5L15 12l-5.5 5.5"]],
  chevD: [["p", "M6.5 9.5L12 15l5.5-5.5"]],
  back: [["p", "M14.5 6.5L9 12l5.5 5.5"]],
  alert: [
    ["p", "M12 3.8L2.8 19.6h18.4z", 1],
    ["p", "M12 9.6v4.6", 0, "cut"],
    ["c", [12, 16.9, 0.6], 0, "cut"],
  ],
  info: [
    ["c", [12, 12, 8.6]],
    ["p", "M12 11v5.4"],
    ["c", [12, 7.9, 0.5], 1],
  ],
  offline: [
    [
      "p",
      "M3 3l18 18M8.6 8.9A9.6 9.6 0 0 0 4.3 11.4M2 8.6a14 14 0 0 1 4.1-2.6M10.3 5.1A14 14 0 0 1 22 8.6M16.5 12.6a9.6 9.6 0 0 1 3.2 1.8M8.7 15.2a5 5 0 0 1 6.6 0",
    ],
  ],
  lock: [
    ["r", [5.5, 10.5, 13, 9.5, 1.5], 1],
    ["p", "M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"],
  ],
  map: [
    [
      "p",
      "M9 4.5L3.5 6.6v13l5.5-2.1 6 2.1 5.5-2.1v-13L15 6.6zM9 4.5v13M15 6.6v13",
    ],
  ],
  close: [["p", "M6.5 6.5l11 11M17.5 6.5l-11 11"]],
  min: [["p", "M6 17.5h12"]],
  help: [
    ["c", [12, 12, 8.6]],
    ["p", "M9.6 9.6a2.5 2.5 0 1 1 3.6 2.2c-.8.4-1.2 1-1.2 1.9v.4"],
    ["c", [12, 16.8, 0.5], 1],
  ],
  refresh: [["p", "M19 12a7 7 0 1 1-2.1-5M19 4.5v4h-4"]],
  cog: [
    ["p", cogPath],
    ["c", [12, 12, 3]],
  ],
  arrowL: [["p", "M19 12H5M11 6l-6 6 6 6"]],
  arrowR: [["p", "M5 12h14M13 6l6 6-6 6"]],
  globe: [
    ["c", [12, 12, 8.6]],
    [
      "p",
      "M3.4 12h17.2M12 3.4c2.4 2.4 3.6 5.3 3.6 8.6s-1.2 6.2-3.6 8.6c-2.4-2.4-3.6-5.3-3.6-8.6s1.2-6.2 3.6-8.6z",
    ],
  ],
  send: [["p", "M4 12l16-7-6 16-3-6.5z", 1]],
  dot: [["c", [12, 12, 4], 1]],
};
// style: "solid" (A: heavy stroke, closed shapes filled), "thin" (B: 1.5 outline), "bold" (C: 2.4 rounded)
export function icon(name, style = "thin", cls = "") {
  const g = G[name];
  if (!g) throw new Error("no icon " + name);
  const w = style === "solid" ? 2.4 : style === "bold" ? 2.5 : 1.6;
  const parts = g.map(([k, d, closed, cut]) => {
    const fill =
      style === "solid" && closed
        ? "currentColor"
        : style === "bold" && closed
          ? "currentColor"
          : "none";
    const fo = style === "bold" && closed ? ' fill-opacity="0.35"' : "";
    const stroke =
      cut && style !== "thin"
        ? 'stroke="var(--cut, #171d25)"'
        : 'stroke="currentColor"';
    const attrs = `fill="${cut ? "none" : fill}"${fo} ${stroke} stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"`;
    if (k === "p") return `<path d="${d}" ${attrs}></path>`;
    if (k === "c")
      return `<circle cx="${d[0]}" cy="${d[1]}" r="${d[2]}" ${attrs}></circle>`;
    return `<rect x="${d[0]}" y="${d[1]}" width="${d[2]}" height="${d[3]}" rx="${d[4]}" ${attrs}></rect>`;
  });
  return `<svg class="ic ${cls}" viewBox="0 0 24 24" aria-hidden="true">${parts.join("")}</svg>`;
}
export const ICON_NAMES = Object.keys(G);
