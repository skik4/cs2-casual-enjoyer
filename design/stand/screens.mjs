// Variant 1: every screen and state of the main window, as static pages for rendering.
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
const spin = '<span class="spin"></span>';

// ---------- friends in casual (invented); lobby members stay listed even outside casual ----------
const BASE = {
  misha: { p: P.misha, m: "Dust II", s: "3 : 1", lob: true },
  kolya: { p: P.kolya, m: "Dust II", s: "2 : 2", lob: true },
  dima: { p: P.dima, m: "Mirage", s: "5 : 6" },
  lesha: { p: P.lesha, m: "Inferno", s: "1 : 0" },
  tanya: { p: P.tanya, m: "Nuke", s: "0 : 0" },
  sasha: { p: P.sasha, m: "Anubis", s: "4 : 2" },
};
const SAME = { why: "тот же сервер", here: true };
const F = (patch = {}) =>
  Object.entries(BASE).map(([id, f]) => ({ ...f, ...(patch[id] || {}) }));

// a running attempt keeps its Cancel button; its status lives in the state block above
const row = (f) => {
  const where = f.m ? `<span class="m">${f.m}</span> ${f.s}` : f.st;
  let line, act;
  if (f.run) {
    line =
      f.run === "ok"
        ? `${where} · <span class="here">тот же сервер</span>`
        : where;
    act = f.run === "ok" ? btn("Подключиться", "off") : btn("Отменить");
  } else if (f.why) {
    line = `${where} · <span class="${f.here ? "here" : "why"}">${f.why}</span>`;
    act = btn("Подключиться", "off");
  } else {
    line = `${where}${f.pt ? ' · <span class="pt">сервер лобби</span>' : ""}`;
    act = btn("Подключиться", "pri");
  }
  return `<div class="row ${f.why || f.run === "ok" ? "dim" : ""}">${av(f.p)}<div class="t"><b>${f.p.n}</b><span>${line}</span></div>${sq(f.lob)}${act}</div>`;
};
const rows = (list) => `<div class="rows">${list.map(row).join("")}</div>`;

// ---------- the state block ----------
// one set of steps for the lobby and for a plain join: searching and waiting are both "waiting for a slot"
const LS = ["Ожидание", "Подключение", "На сервере"],
  JS = LS;
// done steps grey; the current step's line in its colour: r waiting, y connecting, g on the server; text stays plain
const steps = (L, idx, tone) =>
  `<div class="steps">${L.map((l, i) => `<span class="${i < idx ? "d" : i === idx ? tone : ""}">${l}</span>`).join("")}</div>`;
const state = ({ cap, title, sub, st = "", b = "", ic = "", ck }) =>
  `<div class="state"><div class="top"><div class="t"><span class="cap">${cap}</span><span class="h1">${ic}${title}</span><span class="sub">${sub}</span></div><div class="side"><div class="btns">${b}</div>${ck === undefined ? "" : `<span class="check"><span class="cb ${ck ? "on" : ""}">${ck ? I("check") : ""}</span>Ждать на другом сервере</span>`}</div></div>${st}</div>`;

// ck: the lobby's check box "wait on another server", on by default; shown with the lobby's states only
const L = {
  idle: {
    cap: "Лобби",
    title: "Dust II",
    sub: "Участники: Миша, Коля. Поиск идёт только по серверам Dust II.",
    st: steps(LS, -1, ""),
    b: btn("Начать поиск", "pri"),
    ck: true,
  },
  search: {
    cap: "Лобби · Dust II",
    title: "Ожидание места",
    sub: "Участников лобби на Dust II нет: подходит любой сервер Dust II со свободным местом.",
    st: steps(LS, 0, "r"),
    b: btn("Остановить"),
    ck: true,
  },
  wait: {
    cap: "Лобби · Dust II",
    title: "Ожидание места",
    sub: "Сервер лобби: Dust II, 3 : 1, участники Миша и Коля. Мест нет; ожидание в главном меню.",
    st: steps(LS, 0, "r"),
    b: btn("Остановить"),
    ck: false,
  },
  any: {
    cap: "Лобби · Dust II",
    title: "Ожидание места",
    sub: "Сервер лобби: Dust II, 3 : 1, мест нет. Пока игра на другом сервере: Dust II, 1 : 4. Переход, когда освободится место.",
    st: steps(LS, 0, "r"),
    b: btn("Остановить"),
    ck: true,
  },
  hold: {
    cap: "Лобби · Dust II",
    title: "Текущий сервер — сервер лобби",
    sub: "Здесь же Миша. Коля на другом сервере: Dust II, 2 : 2.",
    st: steps(LS, 2, "g"),
    b: btn("Остановить"),
    ck: true,
  },
  conn: {
    cap: "Лобби · Dust II",
    title: "Подключение",
    sub: "Переход на сервер лобби: Dust II, 3 : 1. Если места не окажется, текущий сервер сохраняется.",
    st: steps(LS, 1, "y"),
    b: btn("Остановить"),
    ck: true,
  },
  together: {
    cap: "Лобби · Dust II",
    title: "Все на одном сервере",
    sub: "Dust II, 7 : 5. После матча начнётся поиск; если сервер сам сменит карту на карту лобби, поиск остановится.",
    st: steps(LS, 2, "g"),
    b: btn("Остановить"),
    ck: true,
  },
  over: {
    cap: "Лобби · Dust II",
    title: "Матч завершён",
    sub: "Ожидание места на сервере Dust II. Если сервер сам сменит карту на карту лобби, поиск остановится.",
    st: steps(LS, 0, "r"),
    b: btn("Остановить"),
    ck: true,
  },
  alone: {
    cap: "Лобби без друзей · Dust II, Mirage",
    title: "На сервере Dust II",
    sub: "Dust II, 5 : 3. После матча начнётся поиск сервера Dust II или Mirage; если сервер сам сменит карту на одну из них, поиск остановится.",
    st: steps(LS, 2, "g"),
    b: btn("Остановить"),
  },
};
const J = {
  wait: {
    cap: "Подключение",
    title: "Коля",
    sub: "Ожидание свободного места на сервере: Dust II, 2 : 2. Лобби остановлено, его настройки сохранены.",
    st: steps(JS, 0, "r"),
    b: btn("Отменить"),
  },
  conn: {
    cap: "Подключение",
    title: "Коля",
    sub: "Подключение к серверу: Dust II, 2 : 2.",
    st: steps(JS, 1, "y"),
    b: btn("Отменить"),
  },
  ok: {
    cap: "Подключение",
    title: "Коля",
    sub: "На сервере: Dust II, 2 : 2.",
    st: steps(JS, 2, "g"),
  },
  pause: {
    cap: "Подключение",
    title: "Коля",
    sub: "Коля сейчас не в casual. Если возвращения не будет в течение минуты, попытка закончится.",
    st: steps(JS, 0, "r"),
    b: btn("Отменить"),
  },
  map: {
    cap: "Подключение",
    title: "Mirage",
    sub: "Ожидание свободного места на любом из 9 серверов Mirage.",
    st: steps(JS, 0, "r"),
    b: btn("Отменить"),
  },
};

// ---------- lobby settings, tabs, chrome ----------
const chips = (on) =>
  `<div class="chips">${MAPS.map((m) => `<span class="chip ${on.includes(m) ? "on" : ""}">${on.includes(m) ? I("check") : ""}${m}</span>`).join("")}</div>`;
const lob = ({ on = ["Dust II"], glow = "" } = {}) =>
  `<div class="lob"><div class="line"><span class="muted">Карты лобби</span><div class="${glow}">${chips(on)}</div></div></div>`;
const TABS = [
  ["friends", "Друзья"],
  ["servers", "Серверы"],
  ["account", "Аккаунт"],
];
const tabs = (on, count, right = "") =>
  `<div class="tabs">${TABS.map(([k, t]) => `<span class="tab ${k === on ? "on" : ""}">${t}${k === "friends" && count ? `<i>${count}</i>` : k === "servers" ? "<i>8</i>" : ""}</span>`).join("")}<span class="r">${right}</span></div>`;
const filter = `<span class="field">${I("search", "width:13px;height:13px")}Фильтр по нику</span>`;
const bar = `<div class="bar">Casual Enjoyer<span class="sp"></span><span class="wb">RU</span><span class="wb">${I("help")}</span><span class="wb">${I("min")}</span><span class="wb">${I("close")}</span></div>`;
const GSI = {
  active: ["", "CS2 на связи"],
  waiting: [
    "gr",
    'Ожидание CS2</span><span class="lk" style="font-size:12.5px">Запустить CS2',
  ],
  restart: ["y", "Нужен перезапуск CS2"],
  other: ["y", "CS2 на другом аккаунте"],
  off: ["rd", "GSI выключен"],
  error: ["rd", "Ошибка GSI"],
};
const footer = (g = "active", upd = "") =>
  `<div class="foot"><span class="dot ${GSI[g][0]}"></span><span>${GSI[g][1]}</span><span class="r">${upd}<span>v1.0.0</span><span>Steam</span><span>GitHub</span></span></div>`;
const win = ({
  st,
  lobby = {},
  tab = "friends",
  count = "",
  right = filter,
  body = "",
  gsi = "active",
  extra = "",
  notice = "",
}) =>
  `<div class="W">${bar}<div class="col">${notice}${state(st)}${lobby === null ? "" : lob(lobby)}${tabs(tab, count, right)}${body}</div>${footer(gsi)}${extra}</div>`;
const friendsWin = (st, list, o = {}) =>
  win({ st, count: list.length, body: rows(list), ...o });

// ---------- screens ----------
const screens = [];
const add = (id, title, html) => screens.push({ id, title, html });
const sheet = (title, lead, inner) =>
  `<div class="S"><h2>${title}</h2>${lead ? `<p class="lead">${lead}</p>` : ""}${inner}</div>`;
const lab = (l, n = "") =>
  `<div class="lab">${l}${n ? `<i>${n}</i>` : ""}</div>`;
const frag = (inner) =>
  `<div class="W"><div class="col" style="width:720px;padding:0">${inner}</div></div>`;

// main window, lobby
add("01-idle", "Лобби готово к поиску", friendsWin(L.idle, F({ sasha: SAME })));
add(
  "02-wait",
  "Лобби: ожидание места, галочка снята",
  friendsWin(
    L.wait,
    F({ misha: { pt: true }, kolya: { s: "3 : 1", pt: true } })
  )
);
add(
  "03-any",
  "Лобби: ожидание места, игра на другом сервере",
  friendsWin(
    L.any,
    F({
      misha: { pt: true },
      kolya: { s: "3 : 1", pt: true },
      sasha: { m: "Dust II", s: "1 : 4", ...SAME },
    })
  )
);
add(
  "04-together",
  "Лобби: все на одном сервере",
  friendsWin(
    L.together,
    F({ misha: { s: "7 : 5", ...SAME }, kolya: { s: "7 : 5", ...SAME } })
  )
);

// every lobby state, as the state block shows it
const LF = (k, l, n) => lab(l, n) + frag(state(L[k]));
add(
  "05-lobby-states",
  "Лобби: все состояния",
  sheet(
    "Лобби: все состояния",
    "Те же шаги, что у подключения к другу: ожидание, подключение, на сервере. Красный — ожидание, жёлтый — подключение, зелёный — готово. Времени и процентов нет: у Steam их нет. Галочка «Ждать на другом сервере» стоит под кнопкой лобби и по умолчанию включена.",
    LF("idle", "Готово к поиску", "карты и участники выбраны") +
      LF(
        "search",
        "Ожидание места · сервера лобби нет",
        "подходит любой сервер карт лобби"
      ) +
      LF(
        "wait",
        "Ожидание места · галочка снята",
        "сервер лобби полон; ожидание в меню"
      ) +
      LF(
        "any",
        "Ожидание места · галочка включена",
        "по умолчанию; попытки перехода продолжаются"
      ) +
      LF("hold", "Текущий сервер — сервер лобби", "переход не нужен") +
      LF("conn", "Подключение", "команда отправлена в CS2") +
      LF("together", "Все на одном сервере") +
      LF("over", "Матч завершён", "поиск заново") +
      LF("alone", "Лобби без друзей", "заменяет закрепление карт")
  )
);

// plain join
add(
  "06-join",
  "Подключение к другу",
  friendsWin(J.wait, F({ kolya: { run: "wait" } }))
);
const JF = (k, l, n, f) => lab(l, n) + frag(state(J[k]) + rows([f]));
add(
  "07-join-states",
  "Подключение: все состояния и строки",
  sheet(
    "Подключение к другу: все состояния",
    "«Подключиться» у друга или сервера останавливает лобби; карты и галочка лобби сохраняются. В строке остаётся кнопка «Отменить»; статус — в блоке состояния сверху.",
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
      JF("pause", "Друг не в casual", "попытка ждёт его возвращения", {
        ...BASE.kolya,
        m: "",
        st: "Главное меню",
        run: "pause",
      }) +
      lab("Подключение к карте", "кнопка у карты на вкладке «Серверы»") +
      frag(state(J.map)) +
      lab(
        "Строки без подключения",
        "участник лобби вне casual остаётся в списке"
      ) +
      frag(
        rows([
          { ...BASE.sasha, m: "Dust II", s: "1 : 4", ...SAME },
          { ...BASE.misha, m: "", st: "Главное меню", why: "вне casual" },
        ])
      )
  )
);

// servers tab
const prime = (t, d = false) =>
  `<span class="prime ${d ? "doubt" : ""}">${t}</span>`;
const mrow = (name, line, b, open = false, dim = false) =>
  `<div class="row ${dim ? "dim" : ""}"><span class="chev">${I(open ? "chevD" : "chevR")}</span><div class="t"><b>${name}</b><span>${line}</span></div>${b}</div>`;
const srow = (name, line, b, dim = false) =>
  `<div class="row srv ${dim ? "dim" : ""}"><div class="t"><b>${name}</b><span>${line}</span></div>${b}</div>`;
const primeOnly = `<span class="cb"></span>Только Prime`;
const serversBody = `<span class="muted" style="margin-bottom:-14px">обновлено в 00:13:47 · игроков в поиске: 1 214</span><div class="rows">
  ${mrow("Dust II", `${servers(12)} ${prime("Prime 2")} · <span class="here">текущая карта</span>`, btn("Подключиться", "off"), true, true)}
  ${srow("Раунд 5 · 3 : 1", `${prime("Prime")} · Миша, Коля · <span class="pt">сервер лобби</span>`, btn("Подключиться", "pri"))}
  ${srow("Раунд 6 · 1 : 4", '<span class="here">текущий сервер</span>', btn("Подключиться", "off"), true)}
  ${srow("Раунд 3 · 1 : 1", prime("Prime?", true), btn("Подключиться", "pri"))}
  ${srow("Счёта пока нет", "новый матч", btn("Подключиться", "pri"))}
  ${srow("Итог 8 : 4", "матч завершён", btn("Подключиться", "off"), true)}
  ${mrow("Mirage", servers(9), btn("Подключиться", "pri"))}
  ${mrow("Inferno", `${servers(8)} ${prime("Prime 1")}`, btn("Подключиться", "pri"))}
  ${mrow("Nuke", servers(5), btn("Подключиться", "pri"))}
</div>`;
add(
  "08-servers",
  "Серверы по картам",
  win({
    st: L.any,
    tab: "servers",
    count: 6,
    right: primeOnly,
    body: serversBody,
  })
);

const src = (name, line, num, b) =>
  `<div class="row"><div class="t"><b>${name}</b><span>${line}</span></div><span class="num">${num}</span>${b}</div>`;
const sourcesBody = `<div style="display:flex;flex-direction:column;gap:22px;margin-top:-4px">
  <div><span class="sec">Источники игроков</span><div class="rows" style="margin-top:6px">
    ${src("Пул", "игроки из матчей casual за последние две недели", "1 214", btn("Очистить"))}
    <div class="row" style="padding-left:0"><div class="t"><b style="color:#8b929a;font-weight:400;font-size:13.5px">Удалить из пула:</b></div>${btn("Всех")}${btn("Без Prime: 312")}${btn("Отмена")}</div>
    ${src("Друзья игроков пула", `<span class="st conn" style="font-weight:400">${spin}чтение: 12 из 40</span>`, "3 480", btn("Прочитать", "off"))}
    ${src("Друзья друзей", "прочитано 24.11", "860", btn("Прочитать"))}
  </div></div>
  <div><span class="sec">Ключ Steam Web API</span><div class="rows" style="margin-top:6px">
    <div class="row"><div class="t"><b>Ключ сохранён</b><span>Списки друзей читаются только по кнопке «Прочитать».</span></div>${btn("Изменить")}</div>
    <div class="row"><span class="field wide">Ключ Steam Web API (32 символа)</span>${btn("Сохранить", "pri")}${btn("Удалить")}</div>
  </div></div></div>`;
add(
  "09-sources",
  "Серверы: источники игроков и ключ",
  win({
    st: L.any,
    tab: "servers",
    count: 6,
    right: primeOnly,
    body: sourcesBody,
  })
);

// account
const accBody = `<div style="display:flex;flex-direction:column;gap:22px">
  <div class="profile">${av(P.me)}<div class="t"><b>Игрок</b><span><span class="dot"></span>Токен действует до 27.11, 13:42</span></div>${btn("Обновить друзей")}</div>
  <div class="rows">
    <div class="row"><div class="t"><b>Токен Steam</b><span>Действует около суток. Новый токен — со страницы токена в Steam.</span></div>${btn("Новый токен")}</div>
    <div class="row"><div class="t"><b>SteamID</b><span>Берётся из токена</span></div></div>
    <div class="row"><div class="t"><b>Ключ Steam Web API вместо токена</b><span>Не истекает; SteamID64 тогда вводится вручную.</span></div>${btn("Ввести ключ")}</div>
  </div></div>`;
add(
  "10-account",
  "Аккаунт",
  win({ st: L.idle, tab: "account", count: 6, right: "", body: accBody })
);

const setup = `<div class="setup">
  <div class="s"><span class="stepn on">1</span><div class="t"><b>Страница токена в Steam</b><span>Страница может открыться чёрной, это не ошибка.</span></div>${btn("Открыть в Steam", "pri")}</div>
  <div class="s"><span class="stepn">2</span><div class="t"><b>Всё содержимое страницы — в это поле</b><span>Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.</span><span class="field">Содержимое страницы токена</span></div></div>
  <div class="s"><span class="stepn">3</span><div class="t"><b>SteamID</b><span>Берётся из токена. С ключом API SteamID64 вводится вручную.</span></div></div>
  <div class="end"><span class="lk">Токен или ключ API: как получить</span><span style="flex:1"></span>${btn("Загрузить друзей", "off")}</div></div>`;
add(
  "11-first-start",
  "Первый запуск",
  win({
    st: {
      cap: "Лобби",
      title: "Нужен токен Steam",
      sub: "Лобби и подключение доступны после загрузки списка друзей.",
      st: steps(LS, -1, ""),
      b: btn("Начать поиск", "off"),
    },
    lobby: { showMode: false },
    tab: "account",
    right: "",
    body: setup,
    gsi: "waiting",
  })
);

add(
  "12-empty",
  "Друзей в casual нет",
  win({
    st: {
      cap: "Лобби",
      title: "Dust II",
      sub: "Участников нет: поиск свободного места на серверах Dust II.",
      st: steps(LS, -1, ""),
      b: btn("Начать поиск", "pri"),
    },
    lobby: { showMode: false },
    body: `<div class="empty">${I("users")}<b>Друзей в casual нет</b>Лобби работает и без друзей: поиск идёт по картам лобби.</div>`,
  })
);

// notices, on the same ground
const note = (k, ic, t, d, b = "") =>
  frag(
    `<div class="note ${k}">${I(ic)}<div class="t"><b>${t}</b>${d}</div>${b}</div>`
  );
const x = `<button class="btn sq">${I("close")}</button>`;
add(
  "13-notices",
  "Уведомления",
  sheet(
    "Уведомления",
    "Одно уведомление за раз, над блоком состояния, на том же фоне: значок, текст, действие. Без плашек и рамок.",
    lab("Нет связи") +
      note(
        "err",
        "offline",
        "Нет связи со Steam",
        "Список друзей не загружен: Steam не ответил.",
        btn("Повторить") + x
      ) +
      lab("Токен истёк", "подключение не начинается") +
      note(
        "err",
        "alert",
        "Токен Steam истёк",
        "Подключение и лобби недоступны до нового токена.",
        btn("Новый токен", "pri") + x
      ) +
      lab("Токен отклонён", "попытки остановлены") +
      note(
        "err",
        "alert",
        "Steam отклонил токен",
        "Подключение остановлено. Нужен новый токен.",
        btn("Новый токен", "pri") + x
      ) +
      lab("Токен скоро истечёт") +
      note(
        "warn",
        "alert",
        "Токен истекает через 12 мин",
        "Новый токен — со страницы токена в Steam.",
        btn("Новый токен") + x
      ) +
      lab("Слишком много запросов") +
      note(
        "err",
        "alert",
        "Steam просит подождать",
        "Слишком много запросов. Повтор — чуть позже.",
        x
      ) +
      lab("Список друзей пуст") +
      note(
        "info",
        "info",
        "Steam не вернул список друзей",
        "Возможно, список скрыт настройками приватности.",
        btn("Приватность") + x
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
    ic: `<span class="spin" style="color:#1a9fff"></span>`,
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
  friendsWin(C.offer, F(), { gsi: "waiting" })
);
const ft = (g, upd = "") =>
  `<div class="W foot-only" style="height:auto">${footer(g, upd)}</div>`;
add(
  "15-launch-footer",
  "Запуск CS2, подвал, обновления",
  sheet(
    "Запуск CS2, подвал и обновления",
    "Запуск CS2 показан в блоке состояния, без окна поверх страницы. Подвал: связь с CS2 слева, обновления и версия справа.",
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
      lab("Обновления") +
      ft("active", "<span>Проверка обновлений…</span>") +
      ft(
        "active",
        '<span class="hi">Доступно обновление 1.0.1</span><span class="lk">Установить</span>'
      ) +
      ft(
        "active",
        '<span class="hi">Установить 1.0.1? Приложение перезапустится</span><span class="lk">Да</span><span class="lk">Нет</span>'
      ) +
      ft(
        "active",
        '<span>Загрузка 1.0.1</span><span class="pb"><i style="width:40%"></i></span><span>12 из 30 МБ</span>'
      ) +
      ft(
        "active",
        "<span>1.0.1 загружено, установка после подключения</span>"
      ) +
      ft(
        "active",
        '<span>Не удалось загрузить 1.0.1</span><span class="lk">Повторить</span>'
      )
  )
);

// tutorial: one step, the card is lifted over the window
const pop = `<div class="pop" style="left:240px;top:338px;width:504px"><div class="cnt">6 из 11<span class="tr"><i style="width:54.5%"></i></span></div><h3>Карты лобби</h3><p>Поиск сервера идёт только по отмеченным картам. Участники лобби попадают на один сервер одной из этих карт.</p><span class="keys">Enter — дальше, Backspace — назад, Esc — пропустить.</span><div class="btns">${btn("Пропустить")}${btn("Назад")}${btn("Дальше", "pri")}</div></div>`;
add(
  "16-tutorial",
  "Обучение: шаг про карты",
  friendsWin(L.idle, F({ sasha: SAME }), {
    lobby: { glow: "glow" },
    extra: pop,
  })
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

// the pages, the style and the fonts (Steam's Motiva Sans from the app's own assets) go into OUT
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
  const fonts = path.join(here, "..", "..", "ui", "public", "assets", "fonts");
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
export {
  screens,
  state,
  rows,
  row,
  L,
  J,
  C,
  BASE,
  SAME,
  lob,
  tabs,
  filter,
  footer,
  steps,
  LS,
  btn,
  sq,
  I,
  prime,
  mrow,
  srow,
  note,
  x as closeBtn,
  frag,
  F,
  sheet,
  lab,
};
