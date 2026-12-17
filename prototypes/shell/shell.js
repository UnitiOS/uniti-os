// The frame of the prototype, and what answers a person's hand. The viewer
// (index.html) says how to look in the address: #list?mode=dark&size=large.
"use strict";

const $ = (q, at = document) => at.querySelector(q);
const root = document.documentElement;
const state = {}; // by page: what the person did on it
let page = "composed";
let then = false;
let look = {};

const BRANDS = { blue: "#1f4e9e", plum: "#7b2d5b", yellow: "#f2c200" };

function light(hex) {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}
function contrast(a, b) {
  const [x, y] = [light(a), light(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

// The organisation's one colour, where it can be read (4.5 : 1 on the sheet
// and on the page); elsewhere the system's own colour takes its place.
function brand() {
  const c = BRANDS[look.brand];
  const dark = look.mode === "dark";
  for (const p of ["--brand", "--on-brand", "--brand-wash", "--brand-paper"]) root.style.removeProperty(p);
  if (!c) return true;
  if (contrast(c, "#ffffff") >= 4.5) root.style.setProperty("--brand-paper", c);
  const grounds = dark ? ["#17211d", "#0d1512"] : ["#ffffff", "#e8eeea"];
  if (grounds.some((g) => contrast(c, g) < 4.5)) return false;
  root.style.setProperty("--brand", c);
  root.style.setProperty("--on-brand", dark ? "#0d1512" : "#ffffff");
  root.style.setProperty("--brand-wash", `color-mix(in oklab, ${c} ${dark ? 24 : 14}%, ${grounds[0]})`);
  return true;
}

function tell() {
  root.toggleAttribute("data-then", then);
  const kept = brand();
  if (parent !== window) parent.postMessage({ page, then, kept }, "*");
}

function read() {
  const [p, q] = location.hash.slice(1).split("?");
  if (q !== undefined) {
    look = Object.fromEntries(new URLSearchParams(q));
    then = look.time === "then";
  }
  if (PAGES[p]) page = p;
  root.dataset.mode = look.mode || "light";
  root.dataset.density = look.density || "normal";
  root.dataset.size = look.size || "normal";
  tell();
}

function frame() {
  const n = then ? 0 : PROPOSALS.length - ((state.handle || {}).gone || []).length;
  const count = n ? `<span class="count">${n}<span class="hide"> waiting</span></span>` : "";
  const link = (p, extra = "") => `<a href="#${p}" ${p === page ? 'aria-current="page"' : ""}>${PAGES[p].title}${extra}</a>`;
  const tab = (p, i, t, extra = "") => `<a href="#${p}" ${p === page ? 'aria-current="page"' : ""}>${icon(i)}${t}${extra}</a>`;
  $("#top").innerHTML = `<a class="org" href="#composed"><span class="logo">${icon("lens")}</span><span class="word">Lensa Bandung</span></a>
    <button class="find" data-find="all">${icon("search")}<span>Find<span class="rest"> a customer, a rental, an item</span></span><kbd>Ctrl K</kbd></button><span class="spacer"></span>
    <button class="topbtn line" data-time><span class="hide">Time shown: </span>${icon("clock")}${then ? "3 Dec" : "Now"}</button>
    <button class="topbtn" data-say="Your own page opens"><span class="hide">You: </span>${icon("person")}<span class="word">Sari Lestari</span></button>`;
  $("#band").innerHTML = then ? `${icon("clock")}As we knew it on 3 December 2026 <span>Later corrections are left out. You can read, not record.</span><button data-now>Back to now</button>` : "";
  $("#nav").innerHTML = `<h2>Work</h2>${link("composed")}${link("handle", count)}${link("flow")}${link("document")}
    <h2>Rental</h2>${link("list")}${link("detail")}${link("form")}
    <h2>Views</h2>${link("board")}${link("calendar")}${link("timeline")}
    <h2>Prototype</h2>${link("signals")}${link("inputs")}`;
  $("#tabs").innerHTML = tab("composed", "home", "Today") + tab("handle", "inbox", "To handle", count) + tab("list", "list", "Rentals") + tab("form", "plus", "Record");
}

// A currency never parts from its number at the end of a line.
const unbroken = (html) => html.replace(/Rp (?=\d)/g, "Rp\u00a0");

// In the past nothing is recorded; a page whose past the sample does not hold says so.
const HAS_PAST = ["list", "detail", "board", "timeline"], NO_TIME = ["signals", "inputs"];
function past() {
  for (const b of document.querySelectorAll("#main .btn.main, #main [data-writes]")) b.setAttribute("aria-disabled", "true");
  for (const m of document.querySelectorAll("#main [data-move]")) m.disabled = true;
  if (HAS_PAST.includes(page) || NO_TIME.includes(page)) return;
  $("#main").insertAdjacentHTML("afterbegin", `<p class="note gap">This page still shows today: the prototype holds the past only for ${HAS_PAST.map((p) => `<a href="#${p}">${PAGES[p].title}</a>`).join(", ")}.</p>`);
}

// Draws the page again, keeping the focus and the place in a text.
function draw() {
  const a = document.activeElement;
  const keep = a && $("#main").contains(a) && [...a.attributes].find((x) => /^(data-(f|filter|sort|tab|pick|choose|move)|id)$/.test(x.name));
  const at = keep && a.selectionStart;
  frame();
  $("#main").innerHTML = unbroken(PAGES[page].html({ ...state[page], then }));
  if (then) past();
  document.title = `${PAGES[page].title}, Lensa Bandung`;
  const b = keep && $(`#main [${keep.name}="${keep.value}"]`);
  if (b) {
    b.focus({ preventScroll: true });
    try { b.setSelectionRange(at, at); } catch { /* not a text */ }
  }
}
const set = (more) => { state[page] = { ...state[page], ...more }; draw(); };

let quiet;
function say(text) {
  $("#said").textContent = text;
  clearTimeout(quiet);
  quiet = setTimeout(() => { $("#said").textContent = ""; }, 3500);
}

const pop = $("#pop");
const shut = () => { if (pop.matches(":popover-open")) pop.hidePopover(); };
function open(el, html) {
  const r = el.getBoundingClientRect();
  pop.innerHTML = html;
  pop.showPopover();
  const h = pop.offsetHeight;
  pop.style.left = `${Math.max(16, Math.min(r.left, innerWidth - pop.offsetWidth - 16))}px`;
  pop.style.top = `${r.bottom + 8 + h > innerHeight ? Math.max(8, r.top - h - 8) : r.bottom + 8}px`;
  $("button", pop)?.focus({ preventScroll: true });
}

function explain(shown) {
  const e = { "Rp 5,525,000": EXPLAIN.total, "Rp 4,000,000": EXPLAIN.totalThen }[shown] || {
    title: "This number", value: shown, rule: "Explained the same way", from: "Rental, version 1.2.0",
    steps: [{ label: "In the prototype", value: "", how: "only the total of R-0214 has its full explanation" }],
  };
  const step = (s) => `<li><div class="r"><span>${s.label}</span><span>${s.value}</span></div><div>${s.how}</div>${s.clause ? `<div class="soft">By ${s.clause}</div>` : ""}${s.fact ? `<div class="src">${s.fact}</div>` : ""}${s.steps ? `<ul>${s.steps.map(step).join("")}</ul>` : ""}</li>`;
  $("#drawer").innerHTML = unbroken(`<header><div><h2 id="drawer-title">${e.title}</h2><div class="big">${e.value}</div></div><button class="btn small" data-close aria-label="Close">${icon("close")}</button></header>
    <div class="body"><p><b>${e.rule}</b><br><span class="soft">${e.from}</span></p><ul class="trace">${e.steps.map(step).join("")}</ul></div>`);
  $("#drawer").showModal();
}

let finding = "all";
function find(q = "") {
  const d = $("#finder");
  const numbers = RENTALS.slice(0, 6).map((r) => ({ name: r.no, known: r.customer }));
  const hits = [...PEOPLE, ...(finding === "all" ? numbers : [])].filter((p) => p.name.toLowerCase().includes(q.toLowerCase())).slice(0, 6);
  const hit = (n) => {
    const i = n.toLowerCase().indexOf(q.toLowerCase());
    return q ? `${n.slice(0, i)}<mark>${n.slice(i, i + q.length)}</mark>${n.slice(i + q.length)}` : n;
  };
  if (!d.open) {
    d.innerHTML = `<label class="hide" for="q">Search</label><input id="q" autocomplete="off" placeholder="${finding === "all" ? "Find a customer, a rental, an item" : "Find a customer"}"><ul></ul>`;
    d.showModal();
  }
  $("ul", d).innerHTML = hits.map((p) => `<li><button data-found="${p.name}"><span>${hit(p.name)}</span><span class="soft">${p.known}</span></button></li>`).join("") || '<li class="soft none">Nothing is called that. Try a part of the name.</li>';
}

function move(no, to) {
  const s = state.board || {};
  if (then) return say("You are looking at the past. Go back to now to record.");
  if (no === "R-0212" && to === "Settled") return set({ refused: no });
  set({ moved: { ...s.moved, [no]: to }, refused: null, waiting: to === "Settled" ? no : s.waiting });
  say(to === "Settled" ? `${no}: settling waits for approval` : `${no}: ${to.toLowerCase()}`);
}

// What a press does, by the mark it carries.
const PRESS = {
  sig(t, k) {
    const s = SIGNALS[k];
    const act = k === "then" ? "data-now" : `data-say="${s.act}: opens in the real shell"`;
    open(t, `<h3>${s.title}</h3><p>${s.text}</p>${s.act ? `<button class="btn small" ${act}>${s.act}</button>` : ""}`);
  },
  explain: (t) => explain(t.textContent.replace("\u00a0", " ")),
  close: () => $("#drawer").close(),
  say: (t, text) => { shut(); say(text); },
  time: (t) => open(t, '<div class="timeset"><h3>Look at the past</h3><p class="soft">The page shows what was recorded up to the end of a day.</p><button class="btn" data-now>Now</button><button class="btn" data-then>3 December 2026</button></div>'),
  now: () => { then = false; shut(); tell(); draw(); },
  then: () => { then = true; shut(); tell(); draw(); },
  find: (t, what) => { finding = what; find(); },
  found(t, name) {
    $("#finder").close();
    if (finding === "customer") set({ form: { ...(state.form || {}).form, customer: name } });
    else if (finding === "all") location.hash = "detail";
  },
  sort: (t, k) => set({ sort: k, desc: (state.list || {}).sort === k && !state.list.desc }),
  tab: (t, k) => set({ tab: k }),
  clear: () => set({ q: "", status: "" }),
  unpick: () => set({ picked: [] }),
  again: () => { state.form = {}; draw(); },
  slot(t, from) {
    const until = new Date(Date.parse(from) + 2 * 864e5).toISOString().slice(0, 10);
    state.form = { form: { item: "gi", from, until } };
    location.hash = "form";
  },
  step: (t, n) => set({ step: +n }),
  decline: (t, id) => { set({ gone: [...((state.handle || {}).gone || []), id] }); say("Declined. The one who proposed it is told."); },
  approve() {
    const { gone = [], chosen } = state.handle;
    set({ gone: [...gone, ...chosen], chosen: [] });
    say(`Confirmed once. ${chosen.length} ${chosen.length === 1 ? "approval" : "approvals"} recorded.`);
  },
};
document.addEventListener("click", (ev) => {
  const t = ev.target.closest("button, a");
  if (!t) return;
  if (t.getAttribute("aria-disabled") === "true") {
    ev.preventDefault();
    return say("You are looking at the past. Go back to now to record.");
  }
  const k = Object.keys(PRESS).find((x) => x in t.dataset);
  if (k) PRESS[k](t, t.dataset[k]);
});
document.addEventListener("input", (ev) => {
  const t = ev.target;
  if (t.dataset.filter) set({ [t.dataset.filter]: t.value });
  else if (t.dataset.f) set({ form: { ...(state.form || {}).form, [t.dataset.f]: t.value } });
  else if (t.id === "q") find(t.value);
});
document.addEventListener("change", (ev) => {
  const t = ev.target, d = t.dataset;
  const flip = (list = [], x) => (list.includes(x) ? list.filter((y) => y !== x) : [...list, x]);
  if (d.pick) set({ picked: flip((state.list || {}).picked, d.pick) });
  else if (d.choose) set({ chosen: flip((state.handle || {}).chosen, d.choose) });
  else if (d.move) move(d.move, t.value);
});
document.addEventListener("submit", (ev) => {
  ev.preventDefault();
  if (then || !("form" in ev.target.dataset)) return;
  set({ sent: true });
  if (!$("#main [aria-invalid]")) set({ recorded: true });
  scrollTo(0, 0);
  ($("#main [aria-invalid]") || $("#main")).focus();
});
document.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === "k") { ev.preventDefault(); finding = "all"; find(); }
  const tab = ev.target.closest?.("[role=tab]");
  if (tab && /^Arrow(Left|Right)$/.test(ev.key)) (ev.key === "ArrowRight" ? tab.nextElementSibling : tab.previousElementSibling)?.focus();
});
const lane = (ev) => ev.target.closest?.("[data-lane]");
document.addEventListener("dragstart", (ev) => { const c = ev.target.closest?.("[data-card]"); if (c) ev.dataTransfer.setData("text", c.dataset.card); });
document.addEventListener("dragover", (ev) => { if (lane(ev)) { ev.preventDefault(); lane(ev).classList.add("over"); } });
document.addEventListener("dragleave", (ev) => lane(ev)?.classList.remove("over"));
document.addEventListener("drop", (ev) => { if (lane(ev)) { ev.preventDefault(); move(ev.dataTransfer.getData("text"), lane(ev).dataset.lane); } });
for (const d of document.querySelectorAll("dialog")) d.addEventListener("click", (ev) => { if (ev.target === d) d.close(); });

// Where a page is wider than the screen, it opens on today.
function toToday() {
  const d = $("#main .scroll .now"), at = d && d.closest(".scroll");
  if (at) at.scrollLeft += d.getBoundingClientRect().left - at.getBoundingClientRect().left - at.clientWidth * 0.6;
}
addEventListener("hashchange", () => {
  const was = page;
  read();
  shut();
  draw();
  if (was !== page) { toToday(); scrollTo(0, 0); $("#main").focus({ preventScroll: true }); }
});
read();
draw();
toToday();
