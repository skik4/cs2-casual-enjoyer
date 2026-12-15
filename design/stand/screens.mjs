// Variant 1 with the side rail (2026-12-15): every screen and state of the main window, as static pages for rendering.
// Run directly, it writes the pages into a temporary folder (OUT); render.mjs turns them into ../screens/*.png.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { P, avBg, icon, servers, ICON_NAMES } from "./common.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
export const OUT = path.join(os.tmpdir(), "casual-enjoyer-design");
const av = (p) => `<span class="av" style="${avBg(p)}">${p.l}</span>`;
const I = (n, st = "") =>
  icon(n, "thin").replace(
    'class="ic ',
    `${st ? `style="${st}" ` : ""}class="ic `
  );
// casual's online maps as CS2 1.42.0.1 (Nov 23 2026) lists them in scripts gamemodes.txt ("sddhcasual"), in its group order,
// with the names from its resource/csgo_*.txt; the app reads the same files instead of a fixed list
const MAPS = [
  "Cobblestone",
  "Inferno",
  "Mirage",
  "Dust II",
  "Anubis",
  "Nuke",
  "Cache",
  "Vertigo",
  "Ancient",
  "Train",
  "Overpass",
  "Office",
  "Italy",
];
const btn = (t, k = "") => `<button class="btn ${k}">${t}</button>`;
const sq = (on) =>
  `<button class="btn sq ${on ? "on" : ""}">${I(on ? "userCheck" : "userPlus")}</button>`;
const spin = '<span class="spin bl"></span>';
const dot = "<i>·</i>";
const cb = (on) =>
  `<span class="cb ${on ? "on" : ""}">${on ? I("check") : ""}</span>`;

// ---------- friends in casual (invented); lobby members stay listed even outside casual ----------
const BASE = {
  dima: { p: P.dima, m: "Mirage", s: "5 : 6" },
  kolya: { p: P.kolya, m: "Dust II", s: "2 : 2", lob: true },
  lesha: { p: P.lesha, m: "Inferno", s: "1 : 0" },
  misha: { p: P.misha, m: "Dust II", s: "3 : 1", lob: true },
  sasha: { p: P.sasha, m: "Anubis", s: "4 : 2" },
  tanya: { p: P.tanya, m: "Nuke", s: "0 : 0" },
  zhenya: { p: P.zhenya, m: "Ancient", s: "6 : 7" },
  vova: { p: P.vova, m: "Train", s: "2 : 5" },
  olya: { p: P.olya, m: "Office", s: "3 : 3" },
  igor: { p: P.igor, m: "Vertigo", s: "8 : 4" },
};
const SAME = { why: "тот же сервер", here: true };
// search: the lobby's search runs, so every Join is off, the reason in its tooltip (09 LB-9)
const F = (patch = {}, search = false) =>
  Object.entries(BASE).map(([id, f]) => ({
    ...f,
    search,
    ...(patch[id] || {}),
  }));

// one line: the name, then the map and score in grey, then at most one word; a running
// attempt keeps its Cancel button, its status lives in the state block above
const row = (f) => {
  const where = f.m ? `${f.m}${dot}${f.s}` : f.st;
  let word = "",
    act;
  if (f.run) {
    if (f.run === "ok") word = '<span class="here">тот же сервер</span>';
    act = f.run === "ok" ? btn("Подключиться", "off") : btn("Отменить");
  } else if (f.why) {
    word = `<span class="${f.here ? "here" : "why"}">${f.why}</span>`;
    act = btn("Подключиться", "off");
  } else {
    if (f.pt) word = '<span class="here">сервер лобби</span>';
    act = btn("Подключиться", f.search ? "off" : "pri");
  }
  const dim = f.why || f.run === "ok";
  return `<div class="row ${dim ? "dim" : ""}">${av(f.p)}<span class="t"><b>${f.p.n}</b><span class="meta">${where}</span>${word}</span>${sq(f.lob)}${act}</div>`;
};
const rows = (list) => `<div class="rows">${list.map(row).join("")}</div>`;

// ---------- the state block ----------
// one set of steps for the lobby and for a plain join: searching and waiting are both "waiting for a slot"
const LS = ["Ожидание", "Подключение", "На сервере"];
// done steps grey; the current step's line in its colour: r waiting, y connecting, g on the server; text stays plain
const steps = (idx, tone) =>
  `<div class="steps">${LS.map((l, i) => `<span class="${i < idx ? "d" : i === idx ? tone : ""}">${l}</span>`).join("")}</div>`;
const NO_STEP = steps(-1, "");
// maps: the lobby's states carry the link that opens the lobby maps window
const state = ({
  cap,
  maps = false,
  glow = false,
  title,
  sub,
  st = "",
  b = "",
  ic = "",
}) =>
  `<div class="state"><div class="top"><div class="t"><span class="capl"><span class="cap">${cap}</span>${maps ? `<span class="lk ${glow ? "glow" : ""}">Изменить карты</span>` : ""}</span><span class="h1">${ic}${title}</span><span class="sub">${sub}</span></div><div class="btns">${b}</div></div>${st}</div>`;

const L = {
  idle: {
    cap: "Лобби",
    maps: true,
    title: "Dust II",
    sub: "Участники: Миша и Коля. Поиск идёт только по серверам Dust II.",
    st: NO_STEP,
    b: btn("Начать поиск", "pri"),
  },
  search: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Ожидание места",
    sub: "Участников лобби на Dust II нет: подходит любой сервер Dust II со свободным местом.",
    st: steps(0, "r"),
    b: btn("Остановить"),
  },
  wait: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Ожидание места",
    sub: "Сервер лобби: Dust II, 3 : 1, участники Миша и Коля. Мест нет; ожидание в главном меню.",
    st: steps(0, "r"),
    b: btn("Остановить"),
  },
  here: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Ожидание места",
    sub: "Сервер лобби: Dust II, 3 : 1, участники Миша и Коля. Мест нет; ожидание на текущем сервере.",
    st: steps(0, "r"),
    b: btn("Остановить"),
  },
  any: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Ожидание места",
    sub: "Сервер лобби: Dust II, 3 : 1, мест нет. Переход, когда освободится место.",
    st: steps(0, "r"),
    b: btn("Остановить"),
  },
  hold: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Текущий сервер — сервер лобби",
    sub: "Здесь же Миша. Коля на другом сервере: Dust II, 2 : 2.",
    st: steps(2, "g"),
    b: btn("Остановить"),
  },
  conn: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Подключение",
    sub: "Переход на сервер лобби: Dust II, 3 : 1. Если места не окажется, текущий сервер сохраняется.",
    st: steps(1, "y"),
    b: btn("Остановить"),
  },
  together: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Все на одном сервере",
    sub: "Dust II, 7 : 5. После матча начнётся поиск; если сервер сам сменит карту на карту лобби, поиск остановится.",
    st: steps(2, "g"),
    b: btn("Остановить"),
  },
  over: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Матч завершён",
    sub: "Ожидание места на сервере Dust II. Если сервер сам сменит карту на карту лобби, поиск остановится.",
    st: steps(0, "r"),
    b: btn("Остановить"),
  },
  quiet: {
    cap: "Лобби · Dust II",
    maps: true,
    title: "Пауза в меню",
    sub: "Поиск продолжится со следующего матча casual или сразу по кнопке «Начать поиск».",
    st: NO_STEP,
    b: btn("Остановить") + btn("Начать поиск", "pri"),
  },
  alone: {
    cap: "Лобби без друзей · Dust II, Mirage",
    maps: true,
    title: "На сервере Dust II",
    sub: "Dust II, 5 : 3. После матча начнётся поиск сервера Dust II или Mirage; если сервер сам сменит карту на одну из них, поиск остановится.",
    st: steps(2, "g"),
    b: btn("Остановить"),
  },
  empty: {
    cap: "Лобби",
    maps: true,
    title: "Dust II",
    sub: "Участников нет: поиск свободного места на серверах Dust II.",
    st: NO_STEP,
    b: btn("Начать поиск", "pri"),
  },
  noKey: {
    cap: "Лобби",
    title: "Нужен ключ Steam API",
    sub: "Лобби и подключение доступны после загрузки списка друзей.",
    st: NO_STEP,
    b: btn("Начать поиск", "off"),
  },
};
const J = {
  wait: {
    cap: "Подключение",
    title: "Коля",
    sub: "Ожидание свободного места на сервере: Dust II, 2 : 2.",
    st: steps(0, "r"),
    b: btn("Отменить"),
  },
  conn: {
    cap: "Подключение",
    title: "Коля",
    sub: "Подключение к серверу: Dust II, 2 : 2.",
    st: steps(1, "y"),
    b: btn("Отменить"),
  },
  ok: {
    cap: "Подключение",
    title: "Коля",
    sub: "На сервере: Dust II, 2 : 2.",
    st: steps(2, "g"),
  },
  pause: {
    cap: "Подключение",
    title: "Коля",
    sub: "Коля сейчас не в casual. Если возвращения не будет в течение минуты, попытка закончится.",
    st: steps(0, "r"),
    b: btn("Отменить"),
  },
  map: {
    cap: "Подключение",
    title: "Mirage",
    sub: "Ожидание свободного места на любом из 9 серверов Mirage.",
    st: steps(0, "r"),
    b: btn("Отменить"),
  },
};

// ---------- the frame: rail, title bar, footer ----------
const RAIL = [
  ["friends", "users", "Друзья"],
  ["servers", "map", "Серверы"],
  ["settings", "cog", "Настройки"],
];
const logo = (f) => `<img class="soc" src="../${f}" alt="">`;
// the version's tooltip per phase of an update (07 Updates, owner 2026-12-15)
const VER_TIP = {
  none: "Проверить обновления",
  offer: "Доступно обновление 1.0.1",
  failed: "Обновление 1.0.1 не скачалось, нажатие повторит загрузку",
};
const rail = (on, counts, tip, mark = "") =>
  `<div class="rail">${RAIL.map(([k, ic, name]) => `<span class="ri ${k === on ? "on" : ""}">${I(ic)}${counts[k] ? `<span class="n">${counts[k]}</span>` : ""}${tip === k ? `<span class="tipbox">${name}</span>` : ""}</span>`).join("")}<span class="sp"></span><span class="wb">${I("help")}</span><span class="wb">RU</span><span class="hr"></span><span class="wb">${logo("steam-white.svg")}</span><span class="wb">${logo("github-mark-white.svg")}</span><span class="ver ${mark ? "up" : ""}">v1.0.0${tip === "version" ? `<span class="tipbox">${VER_TIP[mark || "none"]}</span>` : ""}</span></div>`;
const bar = `<div class="bar"><span class="wb">${I("min")}</span><span class="wb">${I("close")}</span></div>`;
const GSI = {
  active: ["", "CS2 на связи"],
  waiting: ["gr", 'Ожидание CS2</span><span class="lk">Запустить CS2'],
  restart: ["y", "Нужен перезапуск CS2"],
  other: ["y", "CS2 на другом аккаунте"],
  off: ["rd", "GSI выключен"],
  error: ["rd", "Ошибка GSI"],
};
// the current or last server (04 §7.7), behind a hairline after the CS2 state
const PLACE = {
  current: ["Текущий сервер", "Anubis, 4 : 2"],
  currentDust: ["Текущий сервер", "Dust II, 1 : 4"],
  together: ["Текущий сервер", "Dust II, 7 : 5"],
  last: ["Последний сервер", "Anubis, 4 : 2"],
  notPrime: ["Текущий сервер", "Dust II, 1 : 4", true],
  excluded: ["Последний сервер", "Mirage, 2 : 5", false, true],
  long: ["Последний сервер", "Ancient, 10 : 12"],
};
// the label gives way while the update's text stands in the CS2 state's place
const placeLine = (k, labelled = true) => {
  const [label, where, notPrime, excluded] = PLACE[k];
  return `<span class="plc">${labelled ? `<span class="lbl">${label}</span>` : ""}<span class="v">${where}</span><span class="check">${cb(notPrime)}Не Prime</span><span class="lk">${excluded ? "Вернуть" : "Исключить"}</span></span>`;
};
// the footer: the CS2 state, or the update's text in its place, then the current or last server
const footer = (g = "active", place = "", upd = "") =>
  `<div class="foot">${upd || `<span class="dot ${GSI[g][0]}"></span><span>${GSI[g][1]}</span>`}${place ? placeLine(place, !upd) : ""}</div>`;

const COUNTS = { friends: 10, servers: 6 };
// the state block shows on Друзья and Серверы, never on Настройки
const win = ({
  page = "friends",
  st = null,
  head = "",
  body = "",
  gsi = "active",
  place = "current",
  notice = "",
  extra = "",
  counts = COUNTS,
  tip = "",
  mark = "",
  upd = "",
}) =>
  `<div class="W">${rail(page, counts, tip, mark)}<div class="page">${bar}<div class="pg">${notice}${st ? state(st) : ""}${head}${body}</div>${footer(gsi, place, upd)}</div>${extra}</div>`;
const filter = `<span class="field">${I("search", "width:13px;height:13px")}Фильтр по нику</span>`;
const head = (name, count = "", tool = "") =>
  `<div class="ph"><span class="pn">${name}${count ? `<i>${count}</i>` : ""}</span><span class="r">${tool}</span></div>`;
const friendsWin = (st, list, o = {}) =>
  win({
    st,
    head: head("Друзья", list.length, filter),
    body: rows(list),
    ...o,
  });

// ---------- screens ----------
const screens = [];
const add = (id, title, html) => screens.push({ id, title, html });
const sheet = (title, lead, inner) =>
  `<div class="S"><h2>${title}</h2>${lead ? `<p class="lead">${lead}</p>` : ""}${inner}</div>`;
const lab = (l, n = "") =>
  `<div class="lab">${l}${n ? `<i>${n}</i>` : ""}</div>`;
const frag = (inner) => `<div class="W"><div class="pg">${inner}</div></div>`;

// the friends page, lobby
add("01-idle", "Лобби готово к поиску", friendsWin(L.idle, F({ sasha: SAME })));
add(
  "02-wait",
  "Лобби: ожидание места в меню",
  friendsWin(
    L.wait,
    F({ misha: { pt: true }, kolya: { s: "3 : 1", pt: true } }, true),
    { place: "last" }
  )
);
add(
  "03-any",
  "Лобби: ожидание места, игра на другом сервере",
  friendsWin(
    L.any,
    F(
      {
        misha: { pt: true },
        kolya: { s: "3 : 1", pt: true },
        sasha: { m: "Dust II", s: "1 : 4", ...SAME },
      },
      true
    ),
    { place: "currentDust" }
  )
);
add(
  "04-together",
  "Лобби: все на одном сервере",
  friendsWin(
    L.together,
    F({ misha: { s: "7 : 5", ...SAME }, kolya: { s: "7 : 5", ...SAME } }, true),
    { place: "together" }
  )
);

// every lobby state, as the state block shows it
const LF = (k, l, n) => lab(l, n) + frag(state(L[k]));
add(
  "05-lobby-states",
  "Лобби: все состояния",
  sheet(
    "Лобби: все состояния",
    "Те же шаги, что у подключения к другу: ожидание, подключение, на сервере. Красный — ожидание, жёлтый — подключение, зелёный — на сервере. «Изменить карты» открывает окно карт лобби. «Ждать на другом сервере» и «Пауза в меню» — в настройках. Текущий сервер — в подвале, и в предложении он не повторяется.",
    LF("idle", "Готово к поиску", "карты и участники выбраны") +
      LF(
        "search",
        "Ожидание места · сервера лобби нет",
        "подходит любой сервер карт лобби"
      ) +
      LF(
        "wait",
        "Ожидание места · в меню",
        "сервер лобби полон; «Ждать на другом сервере» выключено"
      ) +
      LF(
        "here",
        "Ожидание места · на текущем сервере",
        "сервер лобби полон; «Ждать на другом сервере» выключено"
      ) +
      LF(
        "any",
        "Ожидание места · игра на другом сервере",
        "по умолчанию; попытки перехода продолжаются"
      ) +
      LF("hold", "Текущий сервер — сервер лобби", "переход не нужен") +
      LF("conn", "Подключение", "команда отправлена в CS2") +
      LF("together", "Все на одном сервере") +
      LF("over", "Матч завершён", "поиск заново") +
      LF("quiet", "Пауза в меню", "настройка «Пауза в меню» включена") +
      LF("alone", "Лобби без друзей", "заменяет закрепление карт")
  )
);

// plain join, with the lobby set up but not searching
add(
  "06-join",
  "Подключение к другу",
  friendsWin(J.wait, F({ kolya: { run: "wait" }, sasha: SAME }))
);
const JF = (k, l, n, f) => lab(l, n) + frag(state(J[k]) + rows([f]));
add(
  "07-join-states",
  "Подключение: все состояния и строки",
  sheet(
    "Подключение к другу: все состояния",
    "Пока идёт подключение, блок показывает его, а не лобби; «Начать поиск» недоступно. В строке остаётся кнопка «Отменить»; статус — в блоке состояния сверху.",
    JF("wait", "Ожидание места", "ссылки на сервер нет или она устарела", {
      ...BASE.kolya,
      run: "wait",
    }) +
      JF("conn", "Подключение", "команда отправлена в CS2", {
        ...BASE.kolya,
        run: "conn",
      }) +
      JF("ok", "На сервере", "Steam показывает оба аккаунта на одном сервере", {
        ...BASE.kolya,
        run: "ok",
      }) +
      JF("pause", "Друг не в casual", "попытка ждёт возвращения", {
        ...BASE.kolya,
        m: "",
        st: "Главное меню",
        run: "pause",
      }) +
      lab("Подключение к карте", "кнопка у карты на странице «Серверы»") +
      frag(state(J.map)) +
      lab(
        "Строки без подключения",
        "участник лобби вне casual остаётся в списке; во время поиска лобби Join выключен у всех, причина — в подсказке"
      ) +
      frag(
        rows([
          { ...BASE.sasha, m: "Dust II", s: "1 : 4", ...SAME },
          { ...BASE.misha, m: "", st: "Главное меню", why: "вне casual" },
          { ...BASE.dima, search: true },
        ])
      )
  )
);

// the servers page: the list only, the status line in the head
const prime = (t, d = false) =>
  `<span class="prime ${d ? "doubt" : ""}">${t}</span>`;
const hr = (t) => `<span class="here">${t}</span>`;
const mrow = (name, meta, b, open = false, dim = false) =>
  `<div class="row ${dim ? "dim" : ""}"><span class="chev">${I(open ? "chevD" : "chevR")}</span><span class="t"><b>${name}</b><span class="meta">${meta}</span></span>${b}</div>`;
const srow = (name, meta, b, dim = false) =>
  `<div class="row srv ${dim ? "dim" : ""}"><span class="t"><b>${name}</b><span class="meta">${meta}</span></span>${b}</div>`;
const join = btn("Подключиться", "pri"),
  joinOff = btn("Подключиться", "off");
const serversBody = `<div class="rows">
  ${mrow("Dust II", `${servers(12)} ${prime("Prime 2")}${dot}${hr("текущая карта")}`, joinOff, true, true)}
  ${srow("Раунд 5 · 3 : 1", `${prime("Prime")}${dot}Миша, Коля${dot}${hr("сервер лобби")}`, join)}
  ${srow("Раунд 6 · 1 : 4", hr("текущий сервер"), joinOff, true)}
  ${srow("Раунд 3 · 1 : 1", prime("Prime?", true), join)}
  ${srow("Раунд 4 · 2 : 2", "не Prime", join)}
  ${srow("Раунд 2 · 0 : 2", "исключён", btn("Вернуть"))}
  ${srow("Счёта пока нет", "новый матч", join)}
  ${srow("Итог 8 : 4", "матч завершён", joinOff, true)}
  ${mrow("Mirage", servers(9), join)}
  ${mrow("Inferno", `${servers(8)} ${prime("Prime 1")}`, join)}
  ${mrow("Nuke", servers(5), join)}
  ${mrow("Ancient", servers(3), join)}
  ${mrow("Office", servers(2), join)}
</div>`;
add(
  "08-servers",
  "Серверы по картам",
  win({
    page: "servers",
    st: L.idle,
    head: head("Серверы", 6, "обновлено в 00:13:47 · игроков в поиске: 1 214"),
    body: serversBody,
    place: "currentDust",
  })
);

// the settings page: account, search, player sources; no state block
const sect = (name, inner) =>
  `<div class="sect"><span class="sh">${name}</span>${inner}</div>`;
const line = (name, sentence, b = "") =>
  `<div class="row"><span class="t"><b>${name}</b><span class="meta">${sentence}</span></span>${b}</div>`;
const src = (name, second, num, b) =>
  `<div class="row two"><span class="t"><b>${name}</b><span>${second}</span></span><span class="num">${num}</span>${b}</div>`;
const opt = (on, name, sentence) =>
  `<div class="opt">${cb(on)}<span class="t"><b>${name}</b><span>${sentence}</span></span></div>`;
const account = sect(
  "Аккаунт",
  `<div class="profile">${av(P.me)}<span class="t"><b>Игрок</b><span><span class="dot"></span>Ключ Steam Web API</span></span>${btn("Обновить друзей")}</div>
  <div class="rows">
    ${line("Ключ Steam Web API", "Не истекает. Берётся со страницы ключа в Steam.", btn("Новый ключ"))}
    ${line("SteamID", "76561197960265728")}
  </div>`
);
const search = sect(
  "Поиск",
  `<div class="opts">
    ${opt(false, "Пауза в меню", "Если выйти из матча в главное меню, поиск лобби никуда не подключает до следующего матча casual или до кнопки «Начать поиск».")}
    ${opt(false, "Только Prime", "Показывать и подключать к карте только серверы, где виден игрок с признаком Prime. Это не гарантия, что на сервере только Prime.")}
    ${opt(true, "Ждать на другом сервере", "Пока на сервере лобби нет мест, поиск сажает на любой сервер карт лобби и переводит на сервер лобби, когда место освободится.")}
  </div>`
);
const sources = (ask = false, fresh = false) =>
  sect(
    "Источники игроков",
    `<div class="rows">
    ${src("Пул", "игроки из матчей casual за последние две недели", fresh ? "0" : "1 214", btn("Очистить", fresh ? "off" : ""))}
    ${ask ? `<div class="row"><span class="t"><span class="meta">Удалить из пула:</span></span>${btn("Всех")}${btn("Без Prime: 312")}${btn("Отмена")}</div>` : ""}
    ${src("Друзья игроков пула", fresh ? "из открытых списков друзей" : `${spin}чтение: 12 из 40`, fresh ? "0" : "3 480", btn("Прочитать", "off") + btn("Очистить", fresh ? "off" : ""))}
    ${src("Друзья друзей", fresh ? "из открытых списков друзей" : "прочитано 24.11", fresh ? "0" : "860", btn("Прочитать", fresh ? "off" : "") + btn("Очистить", fresh ? "off" : ""))}
  </div><span class="muted">Списки друзей читает основной ключ API.</span>`
  );
add(
  "09-settings",
  "Настройки",
  win({
    page: "settings",
    head: head("Настройки"),
    body: account + search + sources(true),
  })
);

// the lobby's maps, in a window centred over the dimmed window
const GONE = "Agency";
const mapsWindow = (on) =>
  `<div class="shade"></div><div class="mapsw"><h3>Карты лобби</h3><div class="grid">${MAPS.map((m) => `<span class="check">${cb(on.includes(m))}${m}</span>`).join("")}<span class="check gone">${cb(true)}${GONE} <i>нет в casual</i></span></div><p>Поиск идёт только по серверам выбранных карт. Без выбранной карты поиск не начинается.</p><div class="end"><span class="lk">Снять все</span>${btn("Готово")}</div></div>`;
add(
  "10-maps-window",
  "Карты лобби",
  friendsWin(L.idle, F({ sasha: SAME }), {
    extra: mapsWindow(["Dust II", "Mirage"]),
  })
);

// first start: no key yet; Настройки with the setup, the other sections below it
const setup = sect(
  "Аккаунт",
  `<div class="setup">
  <div class="s"><span class="stepn on">1</span><div class="t"><b>Страница ключа API в Steam</b><span>Один раз: там регистрируется ключ с доменом localhost.</span></div>${btn("Открыть в Steam", "pri")}</div>
  <div class="s"><span class="stepn">2</span><div class="t"><b>Всё содержимое страницы — в это поле</b><span>Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.</span><span class="field">Содержимое страницы ключа API</span></div></div>
  <div class="s"><span class="stepn">3</span><div class="t"><b>SteamID</b><span>Берётся из Steam на этом компьютере или из токена. Другой SteamID64 вводится вручную.</span></div></div>
  <div class="end"><span class="lk">Ключ API: как получить</span><span class="sp"></span>${btn("Загрузить друзей", "off")}</div></div>`
);
add(
  "11-first-start",
  "Первый запуск",
  win({
    page: "settings",
    head: head("Настройки"),
    body: setup + search + sources(false, true),
    gsi: "waiting",
    place: "",
    counts: {},
  })
);

add(
  "12-empty",
  "Друзей в casual нет",
  win({
    st: L.empty,
    head: head("Друзья", "", filter),
    body: `<div class="empty">${I("users")}<b>Друзей в casual нет</b>Лобби работает и без друзей: поиск идёт по картам лобби.</div>`,
    counts: { servers: 6 },
  })
);

// notices, on the same ground
const note = (k, ic, t, d, b = "") =>
  `<div class="note ${k}">${I(ic)}<div class="t"><b>${t}</b>${d}</div>${b}</div>`;
const x = `<button class="btn sq">${I("close")}</button>`;
add(
  "13-notices",
  "Уведомления",
  sheet(
    "Уведомления",
    "Одно уведомление за раз, над блоком состояния (на «Настройках» — сверху страницы), на том же фоне: значок, текст, действие. Без плашек и рамок. Действие, которое вело на вкладку «Аккаунт», теперь называется «Настройки».",
    lab("Нет связи") +
      frag(
        note(
          "err",
          "offline",
          "Нет связи со Steam",
          "Список друзей не загружен: Steam не ответил.",
          btn("Повторить") + x
        )
      ) +
      lab("Токен истёк", "подключение не начинается") +
      frag(
        note(
          "err",
          "alert",
          "Токен Steam истёк",
          "Подключение и лобби недоступны до ключа API или нового токена.",
          btn("Ввести ключ", "pri") + x
        )
      ) +
      lab("Токен отклонён", "попытки остановлены") +
      frag(
        note(
          "err",
          "alert",
          "Steam отклонил токен",
          "Подключение остановлено. Нужен ключ API или новый токен.",
          btn("Ввести ключ", "pri") + x
        )
      ) +
      lab("Токен скоро истечёт") +
      frag(
        note(
          "warn",
          "alert",
          "Токен истекает через 12 мин",
          "Ключ Steam Web API не истекает.",
          btn("Ввести ключ") + x
        )
      ) +
      lab("Слишком много запросов") +
      frag(
        note(
          "err",
          "alert",
          "Steam просит подождать",
          "Слишком много запросов сразу. Список друзей не загружен.",
          x
        )
      ) +
      lab("Список друзей закрыт") +
      frag(
        note(
          "info",
          "info",
          "Steam не вернул список друзей",
          "Список закрыт. Открыть его нужно только на время загрузки, потом можно снова закрыть.",
          btn("Приватность") + x
        )
      ) +
      lab("Подключение без SteamID64") +
      frag(
        note(
          "err",
          "alert",
          "Нужен SteamID64",
          "Ключ API не указывает аккаунт.",
          btn("Настройки", "pri") + x
        )
      )
  )
);

// CS2 launch, in the state block instead of an overlay
const C = {
  offer: {
    cap: "CS2",
    title: "CS2 не запущен",
    sub: "Подключение начнётся после загрузки главного меню CS2.",
    b: btn("Закрыть") + btn("Запустить CS2", "pri"),
  },
  only: {
    cap: "CS2",
    title: "Запустить CS2?",
    sub: "CS2 запускается через Steam, без подключения к кому-либо.",
    b: btn("Закрыть") + btn("Запустить CS2", "pri"),
  },
  launching: {
    cap: "CS2",
    title: "Запуск CS2",
    ic: '<span class="spin bl"></span>',
    sub: "Ожидание главного меню CS2.",
    b: btn("Закрыть"),
  },
  failed: {
    cap: "CS2",
    title: "CS2 не запустился",
    ic: I("alert", "color:#ef806c"),
    sub: "Главное меню CS2 не загрузилось. Steam должен быть запущен.",
    b: btn("Закрыть") + btn("Повторить", "pri"),
  },
  running: {
    cap: "CS2",
    title: "CS2 уже запущен",
    sub: "Steam показывает CS2 запущенным. Ожидание ответа игры: обычно она ещё загружается.",
    b: btn("Закрыть"),
  },
};
add(
  "14-launch",
  "Запуск CS2 перед подключением",
  friendsWin(C.offer, F(), { gsi: "waiting", place: "last" })
);
const ft = (g, place = "", upd = "") =>
  `<div class="W foot-only"><div class="rail"></div><div class="page">${footer(g, place, upd)}</div></div>`;
add(
  "15-launch-footer",
  "Запуск CS2 и подвал",
  sheet(
    "Запуск CS2 и подвал",
    "Запуск CS2 показан в блоке состояния, без окна поверх страницы. Подвал: связь с CS2, затем текущий или последний сервер. Версия и ссылки внизу боковой панели; обновления на экране 19.",
    lab("Запуск перед подключением") +
      frag(state(C.offer)) +
      lab("Запуск из подвала", "«Запустить CS2» рядом с «Ожидание CS2»") +
      frag(state(C.only)) +
      lab("Запуск идёт") +
      frag(state(C.launching)) +
      lab("Не запустился", "главное меню не загрузилось") +
      frag(state(C.failed)) +
      lab("Уже запущен", "игра ещё не ответила") +
      frag(state(C.running)) +
      lab("Связь с CS2") +
      ["active", "waiting", "restart", "other", "off", "error"]
        .map((g) => ft(g))
        .join("") +
      lab("Текущий и последний сервер", "04 §7.7") +
      ft("active", "currentDust") +
      ft("active", "notPrime") +
      ft("waiting", "last") +
      ft("waiting", "long") +
      ft("active", "excluded")
  )
);

// tutorial: one step, the card is lifted over the window under its target
const kc = (inner) => `<span class="kc">${inner}</span>`;
const pop = `<div class="pop" style="left:120px;top:90px"><div class="cnt">6 из 11<span class="tr"><i style="width:54.5%"></i></span></div><h3>Карты лобби</h3><p>Поиск сервера идёт только по отмеченным картам. Участники лобби попадают на один сервер одной из этих карт. Карты выбираются по ссылке «Изменить карты».</p><span class="keys">${kc(I("arrowL"))}назад${kc(I("arrowR"))}дальше${kc("Esc")}пропустить</span><div class="btns">${btn("Пропустить")}${btn("Назад")}${btn("Дальше", "pri")}</div></div>`;
add(
  "16-tutorial",
  "Обучение: шаг про карты",
  friendsWin({ ...L.idle, glow: true }, F({ sasha: SAME }), { extra: pop })
);

add(
  "17-icons",
  "Значки",
  sheet(
    "Значки",
    "Рисованные значки, линия 1.6, цвет текста. Иконка приложения не меняется.",
    `<div class="icons">${ICON_NAMES.map((n) => `<span>${I(n)}${n}</span>`).join("")}</div>`
  )
);

add(
  "18-tooltip",
  "Подсказка на боковой панели",
  friendsWin(L.idle, F({ sasha: SAME }), { tip: "settings" })
);

// updates: the bottom of the window, the green version at the rail's foot, the phases in the CS2 state's place
const crop = (o) =>
  `<div class="crop"><div class="in">${friendsWin(L.idle, F({ sasha: SAME }), { gsi: "waiting", place: "long", ...o })}</div></div>`;
const nt = (html, ok = false) =>
  `<span class="nt ${ok ? "ok" : ""}">${html}</span>`;
const pb = (w, g = "") =>
  `<span class="pb ${g}"><i style="width:${w}%"></i></span>`;
add(
  "19-updates",
  "Обновления",
  sheet(
    "Обновления",
    "Наличие обновления только окрашивает версию внизу боковой панели в зелёный. Нажатие на неё задаёт вопрос; вопрос, загрузка, установка и проверка стоят в подвале на месте связи с CS2, а у строки сервера на это время нет подписи.",
    lab("Нет обновления", "подсказка версии") +
      crop({ tip: "version" }) +
      lab("Доступно обновление", "в подвале ничего") +
      crop({ mark: "offer", tip: "version" }) +
      lab("Нажатие на версию", "клавиатура на «Нет»") +
      crop({
        mark: "offer",
        upd: nt(
          '<span class="hi">Установить 1.0.1? Приложение перезапустится</span><span class="lk">Да</span><span class="lk">Нет</span>'
        ),
      }) +
      lab("Загрузка") +
      crop({
        mark: "offer",
        upd: nt(
          `<span>Скачивается обновление 1.0.1</span>${pb(40)}<span>12 из 30 МБ</span>`
        ),
      }) +
      lab("«Да» во время подключения", "до конца подключения") +
      crop({
        mark: "offer",
        upd: nt("<span>1.0.1 скачано, установится после подключения</span>"),
      }) +
      lab("Установка", "затем перезапуск") +
      crop({
        mark: "offer",
        upd: nt(
          `<span>Установка обновления 1.0.1 и перезапуск…</span>${pb(100, "g")}`,
          true
        ),
      }) +
      lab("Загрузка оборвалась", "подвал снова показывает CS2") +
      crop({ mark: "failed", tip: "version" }) +
      lab("Нажатие на версию без обновления") +
      crop({ upd: nt("<span>Проверка обновлений…</span>") }) +
      lab("Ответ проверки", "5 секунд") +
      crop({ upd: nt("<span>Обновлений нет</span>") })
  )
);

// the pages, the style, the logos and the fonts (Steam's Motiva Sans from the app's own assets) go into OUT
const isMain =
  Boolean(process.argv[1]) &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  fs.rmSync(OUT, { recursive: true, force: true });
  fs.mkdirSync(path.join(OUT, "screens"), { recursive: true });
  fs.copyFileSync(
    path.join(here, "..", "style.css"),
    path.join(OUT, "style.css")
  );
  const assets = path.join(here, "..", "..", "ui", "public", "assets");
  for (const logo of ["steam-white.svg", "github-mark-white.svg"])
    fs.copyFileSync(path.join(assets, "logo-svg", logo), path.join(OUT, logo));
  const fonts = path.join(assets, "fonts");
  const face = (file, weight, style) =>
    `@font-face { font-family: "Motiva Sans"; src: url("${pathToFileURL(path.join(fonts, file)).href}") format("truetype"); font-weight: ${weight}; font-style: ${style}; font-display: block; }`;
  fs.writeFileSync(
    path.join(OUT, "fonts.css"),
    [
      face("MotivaSans-Regular.ttf", 400, "normal"),
      face("MotivaSans-RegularItalic.ttf", 400, "italic"),
      face("MotivaSans-Medium.ttf", 500, "normal"),
      face("MotivaSans-Bold.ttf", 700, "normal"),
    ].join("\n") + "\n"
  );
  for (const s of screens) {
    if (/file:\/\//.test(s.html)) throw new Error("local url " + s.id);
    fs.writeFileSync(
      path.join(OUT, "screens", s.id + ".html"),
      `<!doctype html><html lang="ru"><head><meta charset="utf-8"><title>${s.title}</title><link rel="stylesheet" href="../fonts.css"><link rel="stylesheet" href="../style.css"><style>body{width:850px}</style></head><body>${s.html}<script>document.fonts.ready.then(()=>{document.title=String(Math.ceil(document.body.getBoundingClientRect().height));});</script></body></html>`
    );
  }
  fs.writeFileSync(
    path.join(OUT, "screens", "manifest.json"),
    JSON.stringify(screens.map(({ id, title }) => ({ id, title, w: 850 })))
  );
  console.log(screens.map((s) => s.id).join(" "));
}
export { screens };
