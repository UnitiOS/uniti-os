// The pages of the prototype: the nine page patterns, the signals, the inputs.
// Each gives the markup of the region inside the frame.
"use strict";

const ICONS = {
  lock: '<rect x="3.5" y="7" width="9" height="6.5" rx="1"/><path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2"/>',
  broken: '<path d="M3 6h10M3 10h10M10 3 6 13"/>',
  clock: '<circle cx="8" cy="8" r="5.7"/><path d="M8 4.8V8l2.2 1.6"/>',
  stop: '<path d="M5.6 2.2h4.8l3.4 3.4v4.8l-3.4 3.4H5.6l-3.4-3.4V5.6z"/><path d="M8 5v3.4M8 10.8v.1"/>',
  pencil: '<path d="m3 13 .6-2.8 7-7 2.2 2.2-7 7z"/>',
  key: '<circle cx="5.3" cy="10.7" r="2.8"/><path d="m7.4 8.6 5.6-5.6M10.6 5.4l1.8 1.8"/>',
  swap: '<path d="M3 5.5h9M9.5 3 12 5.5 9.5 8M13 10.5H4M6.5 8 4 10.5 6.5 13"/>',
  lang: '<circle cx="8" cy="8" r="5.7"/><path d="M2.3 8h11.4M8 2.3c3.2 3.4 3.2 8 0 11.4M8 2.3c-3.2 3.4-3.2 8 0 11.4"/>',
  tag: '<path d="M2.5 2.5h5l6 6-5 5-6-6z"/><path d="M5.3 5.3v.1"/>',
  copy: '<rect x="5.5" y="5.5" width="8" height="8" rx="1"/><path d="M10.5 5.5v-3h-8v8h3"/>',
  bar: '<path d="M2.5 8h11" stroke-width="5"/>',
  pin: '<path d="M8 10v4M4.5 10h7l-1.3-2V3H5.800v5z"/>',
  search: '<circle cx="7" cy="7" r="4.2"/><path d="m10.2 10.2 3.3 3.3"/>',
  inbox: '<path d="M2.5 9.5 4.5 3h7l2 6.5v3.500h-11z"/><path d="M2.5 9.5H6l.8 1.5h2.400l.8-1.500h3.5"/>',
  home: '<path d="m2.5 7.5 5.5-5 5.5 5M4 6.5v7h8v-7"/>',
  list: '<path d="M2.5 4h11M2.5 8h11M2.5 12h11"/>',
  check: '<path d="m3 8.5 3.3 3.3L13 4.8"/>',
  up: '<path d="M8 13V3.5M4 7l4-4 4 4"/>',
  plus: '<path d="M8 3v10M3 8h10"/>',
  close: '<path d="m4 4 8 8M12 4l-8 8"/>',
  person: '<circle cx="8" cy="5.3" r="2.6"/><path d="M2.8 13.6c.6-3 2.6-4.4 5.2-4.400s4.6 1.4 5.2 4.4"/>',
  lens: '<circle cx="8" cy="8" r="5.5"/><circle cx="8" cy="8" r="2"/>',
};
const icon = (n) => `<svg class="i" viewBox="0 0 16 16" aria-hidden="true">${ICONS[n]}</svg>`;
const rp = (n) => (n < 0 ? "−" : "") + "Rp " + Math.abs(n).toLocaleString("en-US");
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const day = (d) => `${+d.slice(8)} ${MONTHS[+d.slice(5, 7) - 1]}`;
const item = (id) => ITEMS.find((i) => i.id === id);
const sig = (k, label) => `<button type="button" class="sig ${SIGNALS[k].look}" data-sig="${k}">${icon(SIGNALS[k].icon)}${label || SIGNALS[k].label}</button>`;
const calc = (text) => `<button type="button" class="calc" data-explain aria-label="${text}, explain">${text}</button>`;
const status = (s) => `<span class="st s${STATUSES.indexOf(s)}">${s}</span>`;
const each = (list, f) => list.map(f).join("");

// The rentals as known now, or as they were known on 3 December.
function rentals(then) {
  if (!then) return RENTALS;
  return RENTALS.filter((r) => r.recorded <= THEN).map((r) => ({ ...r, ...r.then, late: false }));
}
const total = (r) => (r.total === "none" ? sig("none") : calc(rp(r.total)));
const deposit = (r) => (r.deposit === "closed" ? sig("closed") : rp(r.deposit));

const PAGES = {};

// ---- List (generated from the concept)
PAGES.list = {
  title: "Rentals",
  html(s) {
    const q = (s.q || "").toLowerCase();
    const key = s.sort || "no";
    const sign = s.sort && !s.desc ? 1 : -1;
    const of = (r) => ({ item: item(r.item).name, when: r.from, status: STATUSES.indexOf(r.status), total: r.total === "none" ? -1 : r.total })[key] ?? r[key];
    const rows = rentals(s.then)
      .filter((r) => (!s.status || r.status === s.status) && (r.no + r.customer + item(r.item).name).toLowerCase().includes(q))
      .sort((a, b) => (of(a) < of(b) ? -sign : of(a) > of(b) ? sign : 0));
    const th = (k, t, num) => `<th ${num ? 'class="num"' : ""} ${key === k ? `aria-sort="${sign < 0 ? "descending" : "ascending"}"` : ""}><button data-sort="${k}">${t}${key === k ? (sign < 0 ? " ↓" : " ↑") : ""}</button></th>`;
    const picked = s.picked || [];
    const row = (r) => `<tr class="${picked.includes(r.no) ? "picked" : ""}">
      <td class="pick"><input type="checkbox" data-pick="${r.no}" aria-label="Pick ${r.no}" ${picked.includes(r.no) ? "checked" : ""}></td>
      <td data-c="no"><a href="#detail">${r.no}</a></td><td data-c="customer">${r.customer}</td><td data-c="item">${item(r.item).name}</td>
      <td data-c="when"><span class="when">${day(r.from)} to ${day(r.until)}</span></td>
      <td data-c="status">${status(r.status)}${r.late ? ' <span class="late">1 day late</span>' : ""}</td>
      <td class="num opt">${deposit(r)}</td><td class="num" data-c="total">${total(r)}</td></tr>`;
    return `<div class="head"><h1>Rentals</h1>${sig("prefs")}
      <div class="acts"><a class="btn main" href="#form">${icon("plus")}Record a rental</a></div></div>
    <div class="sheet">
      <div class="filters"><label>Status <select data-filter="status"><option value="">Any</option>${each(STATUSES, (x) => `<option ${s.status === x ? "selected" : ""}>${x}</option>`)}</select></label>
        <label><span class="hide">Search these rentals</span><input data-filter="q" placeholder="Search these rentals" value="${s.q || ""}"></label></div>
      ${rows.length
        ? `<div class="scroll"><table class="rows"><thead><tr><th class="pick"><span class="hide">Pick</span></th>${th("no", "Rental")}${th("customer", "Customer")}${th("item", "Item")}${th("when", "Period")}${th("status", "Status")}<th class="num">Deposit</th>${th("total", "Total due", 1)}</tr></thead><tbody>${each(rows, row)}</tbody></table></div>`
        : `<div class="empty"><h2>No rental matches</h2><p>Nothing fits this search and status together.</p><button class="btn" data-clear>Show all rentals</button></div>`}
      ${picked.length
        ? `<div class="foot picked-bar">${picked.length} picked<span class="acts"><button class="btn small" data-writes data-say="${picked.length} marked returned">Mark returned</button><button class="btn small" data-unpick>Clear</button></span></div>`
        : `<div class="foot">${rows.length} of ${rentals(s.then).length} rentals<span class="acts"><button class="btn small" disabled>Previous</button><button class="btn small" disabled>Next</button></span></div>`}
    </div>`;
  },
};

// ---- Detail (generated from the concept)
PAGES.detail = {
  title: "Rental R-0214",
  html(s) {
    const r = rentals(s.then).find((x) => x.no === "R-0214");
    const tab = s.tab || "rental";
    const tabs = { rental: "Rental", invoice: "Invoicing", points: "Loyalty points", history: "History" };
    const facts = (list) => `<dl class="facts">${each(list, ([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`)}</dl>`;
    const past = (when, what) => `<li><span class="soft">${when}</span><div>${what}</div></li>`;
    const body = {
      rental: () => facts([
        ["Customer", '<a href="#detail">Budi Santoso</a>'], ["Telephone", "0812 5550 0147"], ["Identity number", sig("redacted")],
        ["Item", "Cinema camera A2"], ["Period", "10 Dec to 15 Dec 2026, 5 days"], ["Daily rate", s.then ? "Rp 800,000" : "Rp 850,000"],
        ["Deposit", "Rp 2,000,000"], ["Purchase price of the item", sig("closed")], ["Asuransi alat", `Ya ${sig("otherlang")}`]]),
      invoice: () => facts([["Invoice", '<a href="#document">INV-0231</a>, not sent yet'], ["Paid", "Rp 2,000,000, the deposit"], ["Left to pay", calc(s.then ? "Rp 2,000,000" : "Rp 3,525,000")]]),
      points: () => facts([["Points earned", calc(s.then ? "40" : "55")], ["Level", "Regular"]]),
      history: () => `<ul class="hist">${s.then ? "" :
        past("10 Dec, 10:05", "<b>Handed over</b> by Sari Lestari<br>Status from <del>Booked</del> to Out") +
        past("9 Dec, 16:40", '<b>Daily rate corrected</b> by Dimas Pratama<br>From <del>Rp 800,000</del> to Rp 850,000, holding from 1 Dec<br><span class="soft">Reason: the December rate list was not entered yet</span>')}
        ${past("1 Dec, 09:12", "<b>Rental recorded</b> by Sari Lestari")}</ul>`,
    }[tab]();
    const other = (no, what, sum) => `<li><a href="#detail">${no}</a> ${what} <span class="end">${calc(sum)}</span></li>`;
    return `<div class="head"><h1>Rental R-0214</h1>${status(r.status)}${s.then ? "" : '<span class="late">1 day late</span>'}
      <div class="acts"><button class="btn main" data-say="R-0214 marked returned">Mark returned</button><button class="btn" data-writes data-say="Extend opens its form">Extend</button></div></div>
    <div class="two"><div class="stack">
      <section class="sheet"><div class="tabs" role="tablist" aria-label="Parts of the rental">${each(Object.entries(tabs), ([k, t]) => `<button role="tab" aria-selected="${k === tab}" data-tab="${k}">${t}</button>`)}</div><div class="box" role="tabpanel">${body}</div></section>
      <section class="sheet box"><h2>Other rentals of Budi Santoso</h2><ul class="plainlist">${other("R-0188", "Prime lens set", "Rp 1,800,000")}${other("R-0151", "Gimbal", "Rp 500,000")}</ul></section>
    </div><div class="stack">
      <section class="sheet box"><h2>Total due</h2><div class="big">${calc(s.then ? "Rp 4,000,000" : "Rp 5,525,000")}</div>${s.then ? "" : '<p class="soft">Rent Rp 4,250,000 and a late fee of Rp 1,275,000</p>'}</section>
      ${s.then ? "" : `<section class="note prop"><div>${sig("proposal")}</div><h3>Waive the late fee</h3><p>Booking helper proposes it: the shop was closed on 15 December.</p><div><a class="btn small" href="#handle">Look at the proposal</a></div></section>`}
    </div></div>`;
  },
};

// ---- Form (generated from the kind of action)
PAGES.form = {
  title: "Record a rental",
  html(s) {
    const f = { customer: "", item: "a1", from: TODAY, until: "2026-12-19", deposit: "500,000", ...s.form };
    const days = Math.round((Date.parse(f.until) - Date.parse(f.from)) / 864e5);
    const e = {};
    if (!(days > 0)) e.until = `The rental ends after it starts. Choose a day after ${day(f.from)}.`;
    if (f.item === "a1" && days > 0 && f.from < "2026-12-22" && f.until > "2026-12-17") e.item = "Cinema camera A1 is booked from 17 to 22 December (<span class='when'>R-0218</span>). Cinema camera A2 is free once <span class='when'>R-0214</span> is back.";
    if (s.sent && !f.customer) e.customer = "Choose who rents.";
    const wrong = Object.keys(e).length;
    const rented = item(f.item);
    if (s.recorded) {
      return `<div class="head"><h1>Record a rental</h1></div><div class="note good" role="status"><h2>${icon("check")} Rental R-0220 recorded</h2><p>${f.customer} rents ${rented.name} from ${day(f.from)} to ${day(f.until)}.</p><div><a class="btn" href="#list">See all rentals</a> <button class="btn" data-again>Record another</button></div></div>`;
    }
    const err = (k) => (e[k] ? `<div class="err" id="e-${k}">${icon("stop")}<span>${e[k]}</span></div>` : "");
    const bad = (k) => (e[k] ? `aria-invalid="true" aria-describedby="e-${k}"` : "");
    return `<div class="head"><h1>Record a rental</h1></div><div class="two">
    <form class="form" novalidate data-form>
      ${s.sent ? `<div class="note stop" role="alert"><h3>Not recorded yet</h3><p>${wrong === 1 ? "One field needs a change, marked below." : `${wrong} fields need a change, marked below.`}</p></div>` : ""}
      <section class="sheet box"><fieldset><legend>Who and what</legend>
        <div class="field"><span class="lab" id="l-c">Customer</span><button type="button" class="picked-ref" data-find="customer" aria-labelledby="l-c v-c" ${bad("customer")}>${icon("search")}<span id="v-c">${f.customer || "Find a customer"}</span>${f.customer ? '<span class="soft">Change</span>' : ""}</button>${err("customer")}</div>
        <div class="field"><label for="f-item">Item</label><select id="f-item" data-f="item" ${bad("item")}>${each(ITEMS, (i) => `<option value="${i.id}" ${i.id === f.item ? "selected" : ""}>${i.name}</option>`)}</select>${err("item")}</div></fieldset></section>
      <section class="sheet box"><fieldset><legend>When and how much</legend><div class="row">
        <div class="field"><label for="f-from">First day</label><input id="f-from" type="date" data-f="from" value="${f.from}"></div>
        <div class="field"><label for="f-until">Back by</label><input id="f-until" type="date" data-f="until" value="${f.until}" ${bad("until")}><span class="help">This day is not charged</span>${err("until")}</div></div>
        <div class="field"><label for="f-dep">Deposit</label><div class="join"><span>Rp</span><input id="f-dep" inputmode="numeric" data-f="deposit" value="${f.deposit}"></div></div>
        <div class="field"><label for="f-note">Note <span class="soft">(optional)</span></label><textarea id="f-note" rows="2" data-f="note">${f.note || ""}</textarea></div></fieldset></section>
      <div class="head sticky"><button class="btn main">Record the rental</button><a class="btn" href="#list">Cancel</a></div>
    </form>
    <aside class="stack" aria-label="Side information"><section class="sheet box"><h2>It will cost</h2><div class="big">${days > 0 ? rp(days * rented.rate) : "–"}</div><p class="soft">${days > 0 ? `${days} ${days === 1 ? "day" : "days"} at ${rp(rented.rate)} a day` : "Choose the days first"}</p></section>
      <section class="sheet box"><h2>${rented.name} this month</h2><ul class="plainlist">${each(RENTALS.filter((r) => r.item === f.item), (r) => `<li>${day(r.from)} to ${day(r.until)}<span class="end soft">${r.customer}</span></li>`)}</ul></section></aside></div>`;
  },
};

// ---- Board
PAGES.board = {
  title: "Rentals by status",
  html(s) {
    const at = (r) => (s.moved || {})[r.no] || r.status;
    const card = (r) => `<article class="card ${s.waiting === r.no ? "prop" : ""}" draggable="true" data-card="${r.no}">
      <div class="r"><a href="#detail">${r.no}</a>${r.late && at(r) === "Out" ? '<span class="late">1 day late</span>' : `<span class="soft">until ${day(r.until)}</span>`}</div>
      <div>${r.customer}</div><div class="soft">${item(r.item).name}</div><div>${total(r)}</div>
      ${s.waiting === r.no ? `<div>${sig("proposal", "Waits for approval")}</div>` : `<label><span class="hide">Status of ${r.no}</span><select data-move="${r.no}">${each(STATUSES, (x) => `<option ${x === at(r) ? "selected" : ""}>${x}</option>`)}</select></label>`}</article>`;
    const lane = (st) => {
      const rs = rentals(s.then).filter((r) => at(r) === st);
      return `<section class="lane" data-lane="${st}" aria-label="${st}"><h2>${st}<span>${rs.length}</span></h2>${each(rs, card)}</section>`;
    };
    return `<div class="head"><h1>Rentals by status</h1><p class="soft">Drag a card to change its status, or choose the status on the card.</p></div>
    ${s.refused ? `<div class="note stop" role="alert" style="margin-bottom:1rem"><h3>${s.refused} stays where it was</h3><p>Its total cannot be computed yet, and a rental is settled only with a total. Record the daily rate first.</p></div>` : ""}
    <div class="board">${each(STATUSES, lane)}</div>`;
  },
};

// ---- Calendar
const EVENTS = {
  "14-9": ["", "Yusuf Maulana", "Gimbal out"], "15-10": ["", "Dewi Anggraini", "Drone out"], "15-16": ["back", "Budi Santoso", "Camera A2 due back"],
  "17-9": ["", "PT Cakra Film", "Camera A1 out"], "17-11": ["back", "PT Cakra Film", "Lens set back"], "17-15": ["back", "Dewi Anggraini", "Drone back"],
  "18-9": ["", "Ratna Wulandari", "LED light out"], "18-14": ["back", "Yusuf Maulana", "Gimbal back"], "19-9": ["prop", "Ratna Wulandari", "Proposal: light out"],
};
PAGES.calendar = {
  title: "Pick-ups and returns",
  html() {
    const days = [14, 15, 16, 17, 18, 19, 20];
    const name = (d) => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][d - 14];
    const cell = (d, h) => {
      const e = EVENTS[`${d}-${h}`];
      return e
        ? `<div class="cell"><a class="ev ${e[0]}" href="${e[0] === "prop" ? "#handle" : "#detail"}"><b>${e[1]}</b>${e[2]}</a></div>`
        : `<button class="slot" data-slot="2026-12-${d}" aria-label="Record a rental from ${name(d)} ${d}, ${h}:00">+ Record</button>`;
    };
    return `<div class="head"><h1>Pick-ups and returns</h1><div class="acts"><span class="seg" role="radiogroup" aria-label="Show">${each(["Day", "Week", "Month"], (x) => `<label><input type="radio" name="cal" ${x === "Week" ? "checked" : ""}>${x}</label>`)}</span></div><p class="soft">14 to 20 December 2026. Choose an empty hour to record a rental from that day.</p></div>
    <div class="sheet scroll"><div class="cal"><div class="h d"></div>${each(days, (d) => `<div class="d ${d === 16 ? "now" : ""}">${name(d)} ${d}</div>`)}
    ${each([9, 10, 11, 13, 14, 15, 16], (h) => `<div class="h">${h}:00</div>${each(days, (d) => cell(d, h))}`)}</div></div>`;
  },
};

// ---- Timeline
PAGES.timeline = {
  title: "Items over time",
  html(s) {
    const days = [...Array(21)].map((_, i) => i + 2);
    const weekend = (d) => [5, 6, 12, 13, 19, 20].includes(d);
    const bar = (r) => {
      const a = +r.from.slice(8), b = Math.min(+r.until.slice(8) + (r.late ? 2 : 0), 23);
      return `<a href="#detail" class="barr s${STATUSES.indexOf(r.status)} ${r.late ? "late" : ""}" style="grid-column:${a} / ${b}" title="${r.no}, ${r.customer}, ${r.status}">${r.late ? "Late: " : ""}${r.customer}</a>`;
    };
    const line = (i) => `<div class="line"><b style="grid-row:1">${i.name}</b>${each(days, (d) => `<span class="${weekend(d) ? "we" : ""}" style="grid-row:1;grid-column:${d}"></span>`)}${each(rentals(s.then).filter((r) => r.item === i.id), bar)}</div>`;
    return `<div class="head"><h1>Items over time</h1><p class="soft">2 to 22 December 2026. Read only.</p></div>
    <div class="sheet scroll"><div class="tl"><div class="line"><b>Item</b>${each(days, (d) => `<span class="day ${d === 16 ? "now" : ""}">${d}</span>`)}</div>${each(ITEMS, line)}</div></div>
    <p class="soft" style="margin-top:.8rem">Outlined: booked. Filled: out. Red: late. Grey: returned.</p>`;
  },
};

// ---- Composed page
const BARS = [["Jul", 31, 8], ["Aug", 36, 9], ["Sep", 28, 12], ["Oct", 41, 11], ["Nov", 44, 14], ["Dec", 22, 6]];
function barChart() {
  const x = (i) => 48 + i * 92, y = (v) => 180 - v * 2.7;
  return `<svg class="chart" viewBox="0 0 600 205" role="img" aria-label="Income by month in million rupiah: ${BARS.map((b) => `${b[0]} ${b[1] + b[2]}`).join(", ")}">
    ${each([0, 20, 40, 60], (v) => `<line class="ax" x1="32" x2="596" y1="${y(v)}" y2="${y(v)}"/><text x="24" y="${y(v) + 4}" text-anchor="end">${v}</text>`)}
    ${BARS.map(([m, a, b], i) => `<rect class="b1" x="${x(i)}" width="56" y="${y(a)}" height="${a * 2.7}"/><rect class="b2" x="${x(i)}" width="56" y="${y(a + b)}" height="${b * 2.7 - 2}"/><text class="v" x="${x(i) + 28}" y="${y(a + b) - 6}" text-anchor="middle">${a + b}</text><text x="${x(i) + 28}" y="200" text-anchor="middle">${m}</text>`).join("")}</svg>`;
}
function lineChart() {
  const y = (v) => 190 - v * 3.6, months = ["Jul", "Aug", "Sep", "Oct", "Nov"];
  const line = (k, vs) => `<polyline class="${k}" points="${vs.map((v, i) => `${40 + i * 50},${y(v)}`).join(" ")}"/>`;
  return `<svg class="chart" viewBox="0 0 320 220" role="img" aria-label="Days out per month, July to November: cameras 34, 37, 31, 43, 46; drone 18, 16, 20, 13, 11">
    ${each([0, 20, 40], (v) => `<line class="ax" x1="30" x2="250" y1="${y(v)}" y2="${y(v)}"/><text x="22" y="${y(v) + 4}" text-anchor="end">${v}</text>`)}
    ${line("l1", [34, 37, 31, 43, 46])}${line("l2", [18, 16, 20, 13, 11])}<text class="v" x="250" y="${y(46) + 4}">Cameras</text><text class="v" x="250" y="${y(11) + 4}">Drone</text>
    ${months.map((m, i) => `<text x="${40 + i * 50}" y="210" text-anchor="middle">${m}</text>`).join("")}</svg>`;
}
PAGES.composed = {
  title: "Shop today",
  html() {
    const back = (no, who, when, late) => `<li><a href="#detail">${no}</a> ${who} <span class="end ${late ? "late" : ""}">${when}</span></li>`;
    return `<div class="head"><h1>Shop today</h1><p class="soft">Wednesday, 16 December 2026</p></div><div class="grid">
    <section class="sheet box w4 lead"><div class="head"><h2>Coming back</h2></div><ul class="plainlist">${back("R-0214", "Budi Santoso, Cinema camera A2", "1 day late", true)}${back("R-0215", "PT Cakra Film, Prime lens set", "Tomorrow, 11:00")}${back("R-0217", "Dewi Anggraini, Drone", "Tomorrow, 15:00")}${back("R-0216", "Yusuf Maulana, Gimbal", "Friday, 14:00")}</ul></section>
    <section class="sheet box w2"><h2>Waiting for you</h2><ul class="plainlist">${each(PROPOSALS.slice(0, 3), (p) => `<li><a href="#handle">${p.what}</a></li>`)}</ul></section>
    <section class="sheet box w2"><h2>Income this month</h2><div class="big">${calc("Rp 28,450,000")}</div><p class="cmp up">${icon("up")}<span>12% more than 1 to 16 November</span></p></section>
    <section class="sheet box w2 half"><h2>Items out</h2><div class="big">${calc("4 of 6")}</div><p class="soft">One is a day late</p></section>
    <section class="sheet box w2 half"><h2>Deposits held</h2><div>${sig("closed")}</div></section>
    <section class="sheet box w4"><div class="head"><h2>Income by month</h2>${sig("behind")}</div><div class="key"><span><i></i>Cameras and lenses</span><span><i class="k2"></i>Everything else</span></div>${barChart()}<p class="soft">In million rupiah. December so far.</p></section>
    <section class="sheet box w2"><h2>Days out each month</h2>${lineChart()}</section></div>`;
  },
};

// ---- Flow of steps
PAGES.flow = {
  title: "New staff member",
  html(s) {
    const now = s.step ?? 1;
    const step = (i, t, text, body) => `<li class="${i < now ? "done" : i === now ? "doing" : ""}" ${i === now ? 'aria-current="step"' : ""}><span class="mark">${i < now ? icon("check") : ""}</span><div><h2>${t}</h2><p class="soft">${text}</p>${i === now ? `<div class="sheet box">${body}</div>` : ""}</div></li>`;
    return `<div class="head"><h1>New staff member: Intan Permata</h1><p class="soft">${now < 4 ? `Step ${now + 1} of 4` : "All four steps are done"}</p></div><ol class="steps">
    ${step(0, "Agree on the contract", "Signed on 14 December 2026", "")}
    ${step(1, "Choose the role", now > 1 ? "Counter, from 2 January 2027" : "What Intan may see and do follows from it", `<div class="row"><div class="field"><label for="w1">Role</label><select id="w1"><option>Counter</option><option>Technician</option><option>Bookkeeper</option></select></div><div class="field"><label for="w2">From</label><input id="w2" type="date" value="2027-01-02"></div></div><button class="btn main" style="margin-top:1rem" data-step="2">Record the role</button>`)}
    ${step(2, "Invite to sign in", now > 2 ? "Invited on 16 December 2026" : "Intan gets a link by e-mail and makes a passkey", '<p>The invitation opens on a page of its own, outside this one.</p><button class="btn main" style="margin-top:1rem" data-step="3">Open the invitation page</button>')}
    ${step(3, "Hand over the shop key", now > 3 ? "Recorded by Sari Lestari" : "Recorded by whoever hands it over", '<button class="btn main" data-step="4">Record the handover</button>')}</ol>`;
  },
};

// ---- Document
PAGES.document = {
  title: "Invoice INV-0231",
  html() {
    const row = (what, ...n) => `<tr><td>${what}</td>${each(n, (x) => `<td class="num">${x}</td>`)}</tr>`;
    return `<div class="head"><h1>Invoice INV-0231</h1><div class="acts"><button class="btn main" data-say="Issuing opens the confirmation page">Issue the invoice</button><button class="btn" data-say="The file opens as a preview">See it as a file</button></div></div>
    <div class="two"><article class="paper"><div class="lh"><span class="org"><span class="logo">${icon("lens")}</span>Lensa Bandung</span><span class="soft">Jalan Contoh 12, Bandung<br>16 December 2026</span></div>
    <h2 style="font-size:1.6rem">Invoice INV-0231</h2><p>To Budi Santoso, for rental R-0214.</p>
    <div class="scroll"><table><thead><tr><th>What</th><th class="num">Days</th><th class="num">A day</th><th class="num">Amount</th></tr></thead><tbody>${row("Cinema camera A2, 10 to 15 December", "5", "Rp 850,000", "Rp 4,250,000")}${row("Returned late", "1", "Rp 1,275,000", "Rp 1,275,000")}<tr class="total"><td colspan="3">Total due</td><td class="num">Rp 5,525,000</td></tr></tbody></table></div>
    <p>The deposit of Rp 2,000,000 is taken off when the camera is back.</p>
    <div class="clause"><h3>Why a late fee</h3><p>Rental terms, clause 7.2: an item returned after the agreed day is charged one and a half times its daily rate for every day.</p></div>
    <p>Thank you for renting with us again, Budi. We look forward to seeing the film.</p></article>
    <aside class="stack" aria-label="About this document"><section class="sheet box stack"><h2>Before you issue it</h2><div>${sig("changed")}<p class="soft" style="margin-top:.4rem">The thank-you note was written before the late fee.</p></div><div>${sig("transbehind")}<p class="soft" style="margin-top:.4rem">Clause 7.2, quoted in the invoice.</p></div></section><section class="sheet box"><h2>Who it goes to</h2><p>The invoice is composed as Budi Santoso would read it. A part closed to Budi stops it.</p></section></aside></div>`;
  },
};

// ---- Things to handle
PAGES.handle = {
  title: "To handle",
  html(s) {
    const left = PROPOSALS.filter((p) => !(s.gone || []).includes(p.id));
    const chosen = left.filter((p) => (s.chosen || []).includes(p.id));
    const card = (p) => `<article class="prop-card"><input type="checkbox" data-choose="${p.id}" aria-label="Choose: ${p.what}" ${chosen.includes(p) ? "checked" : ""} ${p.refused ? "disabled" : ""}><div><h2>${p.what}</h2><p>${p.why}</p><p class="soft">${p.by}, for ${p.for}</p></div><div class="amt">${p.amount ? rp(p.amount) : ""}</div><div class="bot">${sig(p.refused ? "refused" : "confirm")}<button class="btn small" data-writes data-decline="${p.id}">Decline</button></div></article>`;
    return `<div class="head"><h1>To handle</h1><p class="soft">Proposals change nothing until you approve them.</p></div><div class="stack" style="max-width:56rem">
    ${each(left, card) || '<div class="sheet empty"><h2>Nothing waits for you</h2><p>New proposals appear here by themselves.</p><a class="btn" href="#composed">Go to Shop today</a></div>'}
    ${chosen.length ? `<div class="head sticky"><button class="btn main" data-approve>${icon("key")}Approve ${chosen.length} with one confirmation</button><span>Together ${rp(chosen.reduce((a, p) => a + p.amount, 0))}</span></div>` : ""}</div>`;
  },
};

// ---- The catalogue of signals
PAGES.signals = {
  title: "All signals",
  html() {
    return `<div class="head"><h1>All signals</h1><p class="soft">Every mark the system puts on a page. No view can hide one, and each opens its explanation.</p></div>
    <div class="sheet box"><h2>A recorded fact, and a computed number</h2><p>Rp 850,000 is recorded. ${calc("Rp 5,525,000")} is computed, so it opens how it was reached.</p></div>
    <div class="sheet scroll" style="margin-top:var(--gap)"><table class="tall"><thead><tr><th>The mark</th><th>What it says when opened</th></tr></thead><tbody>${each(Object.keys(SIGNALS), (k) => `<tr><td>${sig(k)}</td><td><b>${SIGNALS[k].title}</b><br><span class="soft">${SIGNALS[k].text}</span></td></tr>`)}</tbody></table></div>`;
  },
};

// ---- The inputs, one for each type of value
PAGES.inputs = {
  title: "All inputs",
  html() {
    const field = (id, label, input) => `<div class="field"><label for="${id}">${label}</label>${input}</div>`;
    const rows = [["Cinema camera A2", 5], ["Prime lens set", 5]];
    return `<div class="head"><h1>All inputs</h1><p class="soft">One for each type of value, and the two larger ones.</p></div><form class="form" style="max-width:56rem"><section class="sheet box"><div class="row">
    ${field("i1", "Text", '<input id="i1" value="Handle with care">')}
    ${field("i2", "Money", '<div class="join"><select aria-label="Currency"><option>IDR</option><option>USD</option></select><input id="i2" inputmode="decimal" value="850,000"></div>')}
    ${field("i3", "Number with a unit", '<div class="join"><input id="i3" inputmode="decimal" value="2.4"><select aria-label="Unit"><option>kg</option><option>g</option></select></div>')}
    <div class="field"><span class="lab">Yes or no</span><span class="seg" role="radiogroup" aria-label="Yes or no"><label><input type="radio" name="yn" checked>Yes</label><label><input type="radio" name="yn">No</label></span></div>
    ${field("i5", "Date", '<input id="i5" type="date" value="2026-12-16">')}
    ${field("i6", "Date and time", '<input id="i6" type="datetime-local" value="2026-12-16T09:30"><span class="help">Time in Bandung (WIB)</span>')}
    ${field("i7", "Choice", `<select id="i7">${each(STATUSES, (x) => `<option>${x}</option>`)}</select>`)}
    <div class="field"><span class="lab" id="l8">Reference</span><button type="button" class="picked-ref" data-find="ref" aria-labelledby="l8 v8">${icon("search")}<span id="v8">Budi Santoso</span><span class="soft">Change</span></button></div>
    ${field("i9", "With a mistake", `<input id="i9" inputmode="numeric" value="-3" aria-invalid="true" aria-describedby="e9"><div class="err" id="e9">${icon("stop")}<span>The number of days is 1 or more.</span></div>`)}</div></section>
    <section class="sheet box"><h2>Several rows</h2><div class="scroll"><table class="tall"><thead><tr><th>Item</th><th>Days</th><th>Condition</th><th><span class="hide">Remove</span></th></tr></thead><tbody>${each(rows, (r) => `<tr><td><div class="field"><input aria-label="Item" value="${r[0]}"></div></td><td><div class="field"><input aria-label="Days" value="${r[1]}" style="min-width:4rem"></div></td><td><div class="field"><select aria-label="Condition"><option>Good</option><option>Worn</option></select></div></td><td><button type="button" class="btn small" aria-label="Remove ${r[0]}">${icon("close")}</button></td></tr>`)}</tbody></table></div><button type="button" class="btn small" style="margin-top:.8rem">${icon("plus")}Add a row</button></section>
    <section class="sheet box"><h2>Formatted text</h2><div class="rich"><div class="bar"><button type="button"><b>Bold</b></button><button type="button"><i>Italic</i></button><button type="button">Heading</button><button type="button">List</button><button type="button">Link</button></div><div contenteditable="true" role="textbox" aria-multiline="true" aria-label="Formatted text">An item returned after the agreed day is charged <b>one and a half times</b> its daily rate.</div></div></section></form>`;
  },
};
