// The shell draws the sample pages of the page description (F-35), and never
// leaves out a locked signal; a form becomes the call the doors read. The
// samples are data, read from the component that composes pages.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { renderToStaticMarkup } from "react-dom/server";
import { call, marked } from "../src/call";
import { all, of as comesIn, send } from "../src/drafts";
import { outcome } from "../src/outcome";
import { Framed } from "../src/frame";
import { read, written } from "../src/link";
import { Shown, time } from "../src/parts";
import { Pattern } from "../src/pattern";

const sample = (name) => JSON.parse(readFileSync(`../c13-presentation/page/samples/${name}.json`, "utf8"));
const drawn = (of) =>
  renderToStaticMarkup(
    <Framed of={of.frame}>
      <Pattern of={of} done={() => {}} />
    </Framed>,
  );
const count = (text, part) => text.split(part).length - 1;

/** Every text a page holds, but its codes and addresses. */
function labels(of, into = []) {
  if (Array.isArray(of)) of.forEach((x) => labels(x, into));
  else if (of && typeof of === "object") {
    for (const [key, x] of Object.entries(of)) {
      if (key === "text" && typeof x === "string") into.push(x);
      else labels(x, into);
    }
  }
  return into;
}
/** The signals of a page; that of a row's title stands in its cell. */
const signals = (of) =>
  count(JSON.stringify(of, (key, x) => (key === "rows" ? x.map(({ signal: _, ...row }) => row) : x)), '"signal":');

for (const name of ["list", "list-of-a-view-module", "detail", "form", "form-to-confirm", "form-of-two", "form-of-a-setting", "detail-with-a-setting", "list-found", "list-of-passkeys"]) {
  test(`the sample ${name} is drawn, whole`, () => {
    const page = sample(name);
    const html = drawn(page);
    for (const text of labels(page)) {
      const written = text.replaceAll("&", "&amp;").replaceAll("'", "&#x27;");
      assert.ok(html.includes(written), `${name} leaves out ${JSON.stringify(text)}`);
    }
    assert.equal(count(html, 'class="signal '), signals(page), "every locked signal, once");
    assert.equal(count(html, "<h1>"), 1);
  });
}

test("a view module changes its page, and the shell needs nothing new", () => {
  const page = sample("list-of-a-view-module");
  page.frame.title.text = "Rekan kerja";
  page.regions.columns.reverse();
  page.regions.rows.forEach((r) => r.cells.reverse());
  const html = drawn(page);
  assert.ok(html.includes("Rekan kerja"));
  assert.ok(html.indexOf("E-mail") < html.indexOf("Colleague</button>"));
});

test("a value is never blank, and one not known is said to be so", () => {
  const cell = (of) => renderToStaticMarkup(<Shown cell={of} />);
  assert.match(cell({ empty: true }), /None/);
  assert.match(cell({ values: [{ colour: "red" }] }), /cannot show/);
  assert.match(cell({ signal: { code: "of_a_later_version", text: { text: "Held back." } } }), /Held back\./);
  assert.equal(cell({ values: [{ number: "1234567.50" }] }), "1,234,567.50");
  assert.equal(cell({ values: [{ number: "12345678901234567890.123456789012345678" }] }), "12,345,678,901,234,567,890.123456789012345678");
  // In the time zone it is written in, wherever the browser is.
  assert.match(time("2026-12-01T00:30:00+07:00", "en"), /Dec 1, 2026.*12:30/);
});

const KEY = "8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11";

test("a form becomes the call of its kind of action", () => {
  const { regions: form } = sample("form");
  const sent = call(form, { "person.name": ["Budi"], "person.email": [""] }, "", "+07:00", KEY);
  assert.deepEqual(sent, { request_key: KEY, entities: { person: [{ given: { name: { text: "Budi" } } }] } });

  const [input] = form.groups[0].items;
  const of = (type, text, more = {}) => {
    const one = { ...form, entities: [{ name: "person", on: "x" }], groups: [{ ...form.groups[0], items: [{ ...input, type, ...more }] }] };
    const [person] = call(one, { "person.name": text }, "Asked for", "+07:00", KEY).entities.person;
    assert.equal(person.id, "x");
    return person.given.name;
  };
  assert.deepEqual(of("yes_no", ["no"]), { yes_no: false });
  assert.deepEqual(of("instant", ["2026-12-24T09:30"]), { instant: "2026-12-24T09:30:00+07:00" });
  assert.deepEqual(of("choice", ["a/b/c"]), { choice: "a/b/c" });
  assert.deepEqual(of("text", ["a", "", "b"], { many: true }), [{ text: "a" }, { text: "b" }]);
});

test("an amount is sent with its unit, and is read back before it is", () => {
  const page = sample("form");
  const [input] = page.regions.groups[0].items;
  const units = ["IDR", "USD"].map((u) => ({ address: u, label: { text: u } }));
  page.regions.groups[0].items = [{ ...input, type: "number", units }];
  const sent = (text) => call(page.regions, { "person.name": [text] }, "", "+07:00", KEY).entities.person[0].given;
  assert.deepEqual(sent("500000"), { name: { number: "500000", unit: { IDR: "1" } } });
  assert.deepEqual(sent("12.50 USD"), { name: { number: "12.50", unit: { USD: "1" } } });
  // A unit chosen and no number typed says nothing.
  assert.deepEqual(sent(" USD"), {});
  assert.match(drawn(page), /<option value="IDR" selected="">/);
});

test("a form that changes someone says whom", () => {
  const page = sample("form");
  const concept = { text: "Person" };
  page.regions.entities[0] = { name: "person", on: KEY, shown: { entity: KEY, concept, title: "Budi" } };
  assert.match(drawn(page), /Person: Budi/);
});

test("a refusal marks its field, or none", () => {
  const { regions: form } = sample("form");
  const at = (reason) => marked(form, { name: "r", ...reason })?.given;
  const person = { new: "person", place: "1" };
  assert.equal(at({ entity: person, part: { address: "uniti-base/system/email" } }), "email");
  assert.equal(at({ part: { name: "name" } }), "name");
  assert.equal(at({ entity: person }), undefined);
  assert.equal(at({ entity: { signal: "closed" }, part: { name: "nothing" } }), undefined);
});

test("what may be recorded is never told as not recorded, nor the other way", () => {
  const { regions: form } = sample("form");
  const fault = (code, again) => ({ outcome: "fault", code, again, request: "7" });
  assert.match(outcome(form, { outcome: "no_answer" }, false).unknown, /as it is/);
  assert.match(outcome(form, fault("recording_unknown", "after_wait"), false).unknown, /as it is/);
  // Refused for good, and never "wait"; but what was sent before may stand.
  const closed = fault("writing_closed", "person_needed");
  assert.match(outcome(form, closed, false).refused[0].words.text, /whoever runs it/);
  assert.match(outcome(form, closed, true).unknown, /whoever runs it/);
  assert.match(outcome(form, fault("system_error", "as_is"), false).refused[0].words.text, /sent again/);
  assert.ok(outcome(form, fault("system_error", "as_is"), true).unknown);

  // Not judged at all, as a login that ran out: the first may stand.
  const door = { outcome: "refused", code: "not_recognised" };
  assert.ok(outcome(form, door, true).unknown);
  assert.ok(outcome(form, door, false).refused);

  const warnings = [{ code: "old_gap", entity: KEY, part: { address: "uniti-base/system/email" } }, { code: "of_later" }];
  const told = outcome(form, { outcome: "recorded", new: [{ entity: "person", id: KEY }], warnings }, false);
  assert.match(told.recorded, /^Recorded\. .*still is: E-mail \(8c21f0d4\)\. Warning: of_later\./);
  assert.deepEqual(told.to, { model: "uniti/party/Person", on: KEY });
  assert.equal(outcome(form, { outcome: "rejected", reasons: [], warnings }, false).refused.length, 2);
  // A rule that refuses for two things, in the same words: said once.
  const twice = ["a", "b"].map(() => ({ by: "constraint", name: "demo/boat-hire/rented_once_a_day", stage: "5", again: "after_change", message: { text: "Rented out already." } }));
  assert.equal(outcome(form, { outcome: "rejected", reasons: twice }, false).refused.length, 1);
});

test("words of another language say which, wherever they stand", () => {
  for (const name of ["list", "list-of-a-view-module", "detail", "form", "form-to-confirm", "form-of-two", "form-of-a-setting", "detail-with-a-setting", "list-found", "list-of-passkeys"]) {
    const page = sample(name);
    let n = 0;
    const foreign = (of) => {
      if (Array.isArray(of)) return of.forEach(foreign);
      if (!of || typeof of !== "object") return;
      for (const key of ["label", "title", "definition", "concept", "scope"]) if (of[key]?.text) [of[key].language, n] = ["id", n + 1];
      Object.values(of).forEach(foreign);
    };
    foreign(page);
    if (name === "form") {
      const [input] = page.regions.groups[0].items;
      page.regions.groups[0].items.push({ ...input, given: "size", type: "choice", choices: [{ address: "a", label: { text: "Besar", language: "id" } }] });
      assert.match(drawn(page), /Besar \(id\)/);
    }
    const bare = drawn(page).replaceAll(/<span lang="id">[^<]* <span class="other">[^<]*<\/span><\/span>/g, "");
    for (const text of ["Record a person", "Colleagues", "Person", "E-mail"]) {
      assert.ok(!bare.includes(`>${text}<`), `${name}: ${text}`);
    }
  }
});

test("a page's link goes into the address and back", () => {
  for (const place of [
    { link: { model: "uniti/party/Person", on: KEY } },
    { link: { view: "demo/people-views/people" }, after: KEY },
    { link: { model: "uniti/party/Person" }, search: "budi & sari/#1" },
    { link: { model: "a/b/change", on: KEY, property: "a/b/language" } },
  ]) {
    assert.deepEqual(read(written(place)), place);
  }
  assert.equal(read("#main"), undefined);
  assert.equal(read("#model=a/b/C&view=a/b/c"), undefined);
});

test("what one person sent never comes back to the next", async () => {
  const form = sample("form").regions;
  const here = "#model=uniti-base/system/record_person";
  globalThis.location = { hash: here };
  let sentAs;
  let answer;
  globalThis.fetch = (_, asked) => {
    sentAs = asked.headers["uniti-person"];
    return new Promise((r) => {
      answer = (said) => r({ json: async () => said });
    });
  };
  const refused = { outcome: "refused", code: "not_readable" };
  const sending = () => send(here, "Record a person", form, {}, () => assert.fail("told to the next"));

  comesIn("sari");
  let sent = sending();
  answer(refused);
  await sent;
  assert.equal(sentAs, "sari");
  assert.equal(all().size, 1, "it comes back to who sent it");

  sent = sending();
  comesIn("budi");
  assert.equal(all().size, 0);
  answer({ outcome: "recorded", new: [] });
  await sent;
  assert.equal(all().size, 0);
});

test("what is refused is sent anew, and only what may be recorded is sent again as it was", async () => {
  const form = sample("form").regions;
  const here = "#model=uniti-base/system/record_person";
  globalThis.location = { hash: here };
  comesIn("dewi");
  // A key has one result: a form refused keeps none of it, or its correction
  // would be refused as other content under the same key.
  const kept = async (said) => {
    globalThis.fetch = async () => {
      if (said === undefined) throw new Error("lost");
      return { json: async () => said };
    };
    await send(here, "Record a person", form, { request_key: KEY, entities: {} }, () => {});
    return all().get(here)?.sent?.call.request_key;
  };
  const reasons = [{ by: "code", name: "action_not_fitting_kind", stage: "3", again: "after_change" }];
  assert.equal(await kept({ outcome: "rejected", again: "after_change", reasons }), undefined);
  assert.equal(await kept({ outcome: "rejected", first: true, again: "after_change", reasons }), undefined);
  assert.equal(await kept({ outcome: "refused", code: "key_reused", again: "after_change" }), undefined);
  assert.equal(await kept(undefined), KEY);
});

test("an entity is chosen by its name, and only the page proposes one", () => {
  const page = sample("form-of-two");
  const form = page.regions;
  const [organisation] = form.entities;
  const [one] = organisation.among.of;
  const sent = (filled) => call(form, filled, "", "+07:00", KEY).entities.organisation;
  assert.deepEqual(sent({}), [{ id: one.entity, given: {} }]);
  assert.match(drawn(page), /<option value="7e[^>]*selected=""[^>]*>PT Nusantara Sejahtera</);
  assert.deepEqual(sent({ organisation: [""] }), [{ given: {} }]);

  // The only one there, and not proposed: the shell chooses nothing itself.
  organisation.first = [];
  assert.deepEqual(sent({}), [{ given: {} }]);

  const two = { ...one, entity: KEY };
  const { title: _, ...hidden } = { ...one, entity: KEY.replace("8c", "9d") };
  hidden.signal = { code: "closed", text: { text: "Closed to you." } };
  organisation.among = { of: [one, two, hidden], more: true };
  assert.deepEqual(sent({ organisation: [KEY] }), [{ id: KEY, given: {} }]);
  assert.doesNotMatch(drawn(page), /type="search"/);
  assert.match(drawn(page), /Sejahtera \(7e1d3c5b\).*Sejahtera \(8c21f0d4\).*Organisation — Closed to you\..*There are more/);

  const invite = sample("form-to-confirm").regions;
  const [input] = invite.groups[0].items;
  input.first = [{ reference: input.among.of[0] }];
  const [invitation] = call(invite, {}, "", "+07:00", KEY).entities.invitation;
  assert.deepEqual(invitation.given.person, { entity: input.among.of[0].entity });
});

test("where there are more to choose from, they are searched by name", () => {
  const page = sample("form-to-confirm");
  assert.match(drawn(page), /Find another: Person.*type="search".*Search for another by its name/s);
});

test("a setting is sent with its property named", () => {
  const { regions } = sample("form-of-a-setting");
  const [subject] = call(regions, { "subject.setting": ["en"] }, "All read it.", "+07:00", KEY).entities.subject;
  const setting = { property: "uniti-base/system/language", value: { text: "en" } };
  assert.deepEqual(subject, { id: regions.entities[0].on, given: { setting } });
});

test("a list is searched by an address of its own, and says by what it was found", () => {
  const found = drawn(sample("list-found"));
  assert.match(found, /value="bud"/);
  assert.match(found, /“bud” in it, the best match first\. There are more than these/);
  assert.match(found, /The whole list/);
  assert.doesNotMatch(drawn(sample("list")), /best match/);
});

test("an act made on identity's own page leads there", () => {
  assert.match(drawn(sample("list-of-passkeys")), /href="\/passkeys#add"[^>]*>Register a passkey/);
});

test("what refers to an entity is told by property, and so is that nothing does", () => {
  const some = drawn(sample("detail"));
  assert.match(some, /Organisation —.*Members.*PT Nusantara Sejahtera.*property=uniti-base\/permissions\/members&amp;after=/s);
  assert.match(some, /nothing else recorded refers to it/);
  const none = drawn(sample("detail-with-a-setting"));
  assert.match(none, /Change a setting.*What refers to it.*nothing recorded refers to it/s);
});

test("an act to confirm goes on to the system's own page, and to no other", async () => {
  const form = { ...sample("form").regions, confirm: true };
  const here = "#model=uniti-base/system/invite";
  const went = [];
  globalThis.location = { hash: here, assign: (to) => went.push(to) };
  const asks = async (answer) => {
    let path;
    globalThis.fetch = async (to) => {
      path = to;
      if (!answer) throw new Error("no answer");
      return { json: async () => answer };
    };
    await send(here, "Invite", form, {}, () => assert.fail("nothing is recorded yet"));
    await new Promise((r) => setTimeout(r));
    assert.equal(path, `/api/confirm/${form.action}`);
  };
  await asks({ outcome: "to_confirm", link: "/confirm#act=1" });
  await asks({ outcome: "to_confirm", link: "/elsewhere/confirm#act=1" });
  assert.deepEqual(went, ["/confirm#act=1"]);
  await asks(undefined);
  assert.match(all().get(here).refused[0].words.text, /Nothing was done/);
});
