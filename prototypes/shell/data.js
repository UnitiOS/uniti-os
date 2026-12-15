// The sample organisation of the prototype: a camera rental shop in Bandung.
// Made-up people, things, and numbers. Today is Wednesday, 16 December 2026.
"use strict";

const TODAY = "2026-12-16";
const THEN = "2026-12-03"; // the one past the prototype knows

const ITEMS = [
  { id: "a1", name: "Cinema camera A1", rate: 850000 },
  { id: "a2", name: "Cinema camera A2", rate: 850000 },
  { id: "pl", name: "Prime lens set", rate: 600000 },
  { id: "dr", name: "Drone", rate: 500000 },
  { id: "le", name: "LED light 600 W", rate: 350000 },
  { id: "gi", name: "Gimbal", rate: 250000 },
];

// The choice list "status", in the model's order.
const STATUSES = ["Booked", "Out", "Returned", "Settled"];

// deposit: a number, or "closed" where the reader may not read it.
// total: a number, or "none" where it cannot be computed.
const RENTALS = [
  { no: "R-0219", customer: "Ratna Wulandari", item: "le", from: "2026-12-18", until: "2026-12-21", status: "Booked", total: 1050000, deposit: 500000, recorded: "2026-12-15" },
  { no: "R-0218", customer: "PT Cakra Film", item: "a1", from: "2026-12-17", until: "2026-12-22", status: "Booked", total: 4250000, deposit: "closed", recorded: "2026-12-14" },
  { no: "R-0217", customer: "Dewi Anggraini", item: "dr", from: "2026-12-15", until: "2026-12-17", status: "Out", total: 1000000, deposit: 1000000, recorded: "2026-12-12" },
  { no: "R-0216", customer: "Yusuf Maulana", item: "gi", from: "2026-12-14", until: "2026-12-18", status: "Out", total: 1000000, deposit: 500000, recorded: "2026-12-11" },
  { no: "R-0215", customer: "PT Cakra Film", item: "pl", from: "2026-12-12", until: "2026-12-17", status: "Out", total: 3000000, deposit: "closed", recorded: "2026-12-09" },
  { no: "R-0214", customer: "Budi Santoso", item: "a2", from: "2026-12-10", until: "2026-12-15", status: "Out", total: 5525000, deposit: 2000000, recorded: "2026-12-01", late: true, then: { status: "Booked", total: 4000000 } },
  { no: "R-0213", customer: "Ratna Wulandari", item: "gi", from: "2026-12-09", until: "2026-12-12", status: "Returned", total: 750000, deposit: 500000, recorded: "2026-12-05" },
  { no: "R-0212", customer: "Budiman Hartono", item: "le", from: "2026-12-08", until: "2026-12-11", status: "Returned", total: "none", deposit: 500000, recorded: "2026-12-02", then: { status: "Booked", total: "none" } },
  { no: "R-0211", customer: "Yusuf Maulana", item: "dr", from: "2026-12-05", until: "2026-12-08", status: "Settled", total: 1500000, deposit: 1000000, recorded: "2026-12-01", then: { status: "Booked", total: 1500000 } },
  { no: "R-0210", customer: "Dewi Anggraini", item: "pl", from: "2026-12-02", until: "2026-12-06", status: "Settled", total: 2400000, deposit: 1000000, recorded: "2026-11-30", then: { status: "Out", total: 2400000 } },
];

const PEOPLE = [
  { name: "Budi Santoso", kind: "Customer", known: "Last rental R-0214, out now" },
  { name: "Budi Prakoso", kind: "Customer", known: "Last rental R-0177, September" },
  { name: "Budiman Hartono", kind: "Customer", known: "Last rental R-0212, returned" },
  { name: "Ratna Wulandari", kind: "Customer", known: "Next rental R-0219, 18 Dec" },
  { name: "Dewi Anggraini", kind: "Customer", known: "Last rental R-0217, out now" },
  { name: "Yusuf Maulana", kind: "Customer", known: "Last rental R-0216, out now" },
  { name: "PT Cakra Film", kind: "Customer", known: "Company, 2 rentals open" },
];

const PROPOSALS = [
  { id: "p1", what: "Give R-0216 a discount of 10%", by: "Agent: Booking helper", for: "Yusuf Maulana", amount: -100000, why: "Four rentals this quarter; the rate card allows 10% from the fourth." },
  { id: "p2", what: "Move R-0219 to 19 December", by: "Agent: Booking helper", for: "Ratna Wulandari", amount: 0, why: "A message of 15 December says the shoot starts a day later." },
  { id: "p3", what: "Return the deposit of R-0213", by: "Dimas Pratama", for: "Ratna Wulandari", amount: -500000, why: "The gimbal came back whole on 12 December." },
  { id: "p4", what: "Settle R-0212", by: "Agent: Booking helper", for: "Budiman Hartono", amount: 0, why: "Returned on 11 December.", refused: "The total of R-0212 cannot be computed yet, and a rental is settled only with a total." },
];

// The explanation of a number: the sentence shapes are the system's own.
const EXPLAIN = {
  total: {
    title: "Total due of R-0214", value: "Rp 5,525,000",
    rule: "Total due = rent + late fee", from: "Rental, version 1.2.0",
    steps: [
      { label: "Rent", value: "Rp 4,250,000", how: "days × daily rate", steps: [
        { label: "Days", value: "5 days", how: "from 10 Dec up to, not including, 15 Dec", fact: "Recorded by Sari Lestari, 1 Dec 2026 at 09:12" },
        { label: "Daily rate of Cinema camera A2", value: "Rp 850,000", how: "a fact, corrected", fact: "Corrected by Dimas Pratama, 9 Dec 2026 at 16:40. It said Rp 800,000" },
      ] },
      { label: "Late fee", value: "Rp 1,275,000", how: "days late × daily rate × 1.5", clause: "Rental terms, clause 7.2", steps: [
        { label: "Days late", value: "1 day", how: "15 Dec to today, not yet returned" },
        { label: "Daily rate of Cinema camera A2", value: "Rp 850,000", how: "as above" },
      ] },
    ],
  },
  totalThen: {
    title: "Total due of R-0214", value: "Rp 4,000,000",
    rule: "Total due = rent + late fee", from: "Rental, version 1.2.0",
    steps: [
      { label: "Rent", value: "Rp 4,000,000", how: "days × daily rate", steps: [
        { label: "Days", value: "5 days", how: "from 10 Dec up to, not including, 15 Dec", fact: "Recorded by Sari Lestari, 1 Dec 2026 at 09:12" },
        { label: "Daily rate of Cinema camera A2", value: "Rp 800,000", how: "a fact, as known on 3 Dec", fact: "Recorded by Dimas Pratama, 2 Jan 2026 at 08:30" },
      ] },
      { label: "Late fee", value: "Rp 0", how: "not late" },
    ],
  },
};

// The closed list of locked signals (C13, part F, point 6).
const SIGNALS = {
  closed: { label: "Closed to you", icon: "lock", look: "closed", title: "This value is closed to you",
    text: "It is there, and someone else may read it. Deposits of companies are open to the owner and the bookkeeper.", act: "Ask Hendra Wijaya for access" },
  none: { label: "Cannot be computed", icon: "broken", look: "warn", title: "This number cannot be computed",
    text: "The daily rate of LED light 600 W has no value for 8 to 11 December. Record the rate, and the total appears.", act: "Record the rate" },
  behind: { label: "As of 10:42, 3 new facts", icon: "clock", look: "time", title: "Computed a moment ago",
    text: "This report was computed as of position 48,210. Three facts that matter to it were recorded since.", act: "Compute again" },
  refused: { label: "Would be refused now", icon: "stop", look: "stop", title: "This proposal would be refused now",
    text: "The total of R-0212 cannot be computed yet, and a rental is settled only with a total." },
  proposal: { label: "Proposal", icon: "pencil", look: "proposal", title: "A proposal, not yet a fact",
    text: "Booking helper, an agent, proposed this on 16 December at 08:05. Nothing changes until a person approves it.", act: "Open the proposal" },
  confirm: { label: "Needs your confirmation", icon: "key", look: "proposal", title: "Only you can confirm this",
    text: "Approving opens a page of its own, where you confirm with your fingerprint or your device." },
  changed: { label: "Numbers changed since this was written", icon: "swap", look: "warn", title: "The numbers have changed since this text was written",
    text: "When Sari wrote it on 14 December, the total was Rp 4,250,000. It is Rp 5,525,000 now.", act: "Compare then and now" },
  translation: { label: "Translation", icon: "lang", look: "plain", title: "This text is a translation",
    text: "The Indonesian text is the one that binds. This English one was confirmed by Hendra Wijaya on 2 November 2026.", act: "Read the Indonesian text" },
  transbehind: { label: "Translation behind", icon: "lang", look: "warn", title: "The translation is behind its original",
    text: "Clause 7.2 changed in Indonesian on 1 December 2026. This English text is from before.", act: "Read the Indonesian text" },
  label: { label: "Shown as Client", icon: "tag", look: "plain", title: "Client is called Customer in its card",
    text: "Customer: a person or a company that rents from us. This page shows it under another name.", act: "Open the card" },
  copied: { label: "Copied from outside", icon: "copy", look: "plain", title: "Copied by Dimas Pratama from a text from outside",
    text: "The source is a file, \"Standard rental terms 2025\", attached on 4 October 2026.", act: "Open the file" },
  then: { label: "As we knew it on 3 Dec 2026", icon: "clock", look: "time", title: "You are looking at the past",
    text: "This page shows what was recorded up to the end of 3 December 2026. Later corrections are left out.", act: "Go back to now" },
  redacted: { label: "Redacted", icon: "bar", look: "closed", title: "This value was redacted",
    text: "Hendra Wijaya removed it on 20 November 2026, at the customer's request. That it was there stays recorded." },
  otherlang: { label: "Indonesian", icon: "lang", look: "plain", title: "Shown in Indonesian",
    text: "This label has no English text yet, so it is shown in a language it has." },
  prefs: { label: "2 of your preferences no longer apply", icon: "pin", look: "warn", title: "Two of your preferences no longer apply",
    text: "You had hidden the columns Fax and Branch. The new version of Rental no longer has them.", act: "Clear them" },
};
