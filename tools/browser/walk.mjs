// **The walk through the browser**: a trial organisation as people meet it,
// from the founder's invitation on (B-24). It tries what no other test does:
// the shell, identity's pages, the doors, and a browser, together.
//   node walk.mjs <the browser> <the program> <its arguments, the folder of the trial first>

import { spawn } from "node:child_process";
import { open, sleep, until } from "./browser.mjs";

const [browser, program, ...given] = process.argv.slice(2);

/** The program, serving the trial; stopped, and started again from its folder. */
const system = { address: "http://localhost/", port: 0 };
async function start() {
  const env = { ...process.env, UNITI_LISTEN: `127.0.0.1:${system.port}` };
  const child = spawn(program, given, { env, stdio: ["ignore", "ignore", "pipe"] });
  let told = "";
  child.stderr.setEncoding("utf8").on("data", (d) => (told += d));
  system.child = child;
  system.told = () => told.replace(/=\w+/g, "=…");
  const link = await until(() => /uniti: open (http\S+)\n/.exec(told)?.[1], () => `the program did not start: ${told}`);
  system.address = new URL("/", link).href;
  system.port = new URL(link).port;
  // Where the trial's stand-in for an agent sends a person.
  system.agent = await until(() => /uniti: agent (http\S+)\n/.exec(told)?.[1], "no agent asks to come in");
  return link;
}
async function stop() {
  const ended = new Promise((done) => system.child.once("exit", done));
  system.child.kill();
  await ended;
}

let steps = 0;
let at = "";
/** One thing a person meets: what follows it is tried until the next. */
function step(words) {
  at = words;
  steps += 1;
}
function so(holds, what) {
  if (!holds) throw new Error(what);
}

const invitation = await start();
const page = await open(browser, () => system.address);
const { go, see, press, click, js, type, key, there, focused } = page;

const RECORD = "/#model=uniti-base/system/record_person";
const PEOPLE = "/#view=demo/people-views/people";
const submit = () => click("button[type=submit]");
const logOut = () => js(`fetch("/login/out", { method: "POST", headers: { "content-type": "application/json" }, body: "{}" }).then((r) => r.status)`);
const fits = async () => so(await js("document.documentElement.scrollWidth <= 360"), "wider than a phone");
const passkeys = (n) => until(async () => (await js(`document.querySelectorAll("#list li").length`)) === n, `not ${n} passkeys in the list`);
const value = (selector) => js(`document.querySelector(${JSON.stringify(selector)}).value`);

/** Chooses in a form by the words shown; and fills in a day. */
const set = (selector, given) =>
  js(`(() => {
    const field = document.querySelector(${JSON.stringify(selector)});
    const to = field.options ? [...field.options].find((o) => o.text === ${JSON.stringify(given)})?.value : ${JSON.stringify(given)};
    if (to === undefined) throw new Error("not among: " + [...field.options].map((o) => o.text));
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(field), "value").set.call(field, to);
    for (const told of ["input", "change"]) field.dispatchEvent(new Event(told, { bubbles: true }));
  })()`);

/** Records a person, and stays on their page; its address. */
async function record(name) {
  await go(RECORD);
  await type(`[name="person.name"]`, name);
  await submit();
  await see("Recorded.");
  return `/${await js("location.hash")}`;
}

/** A value more, in the Studio. */
async function adds(label, is, more = async () => {}) {
  await type(`[name="value"]`, label);
  await set(`[name="is"]`, is);
  await more();
  await click("form.small button[type=submit]");
  await see(`${label} is added.`);
}

/** A module of their own, from nothing to used, and changed (F-101). */
async function studio() {
  step("in the Studio a person makes a module of their own, and sees its form");
  await go("/");
  await there("main h1");
  if (await js("innerWidth < 600")) await press("Menu");
  await press("Studio");
  await see("Make a module of your own");
  await type("form.new input", "Community ideas");
  await press("New module");
  await see("What do you want to record?");
  await type("form.new input", "Idea");
  await press("Add");
  await see("The first value of Idea");
  await adds("Title", "Text");
  await press("Add a value");
  await adds("What it is", "Text");
  await adds("From", "Someone or something recorded", () => set(`[name="to"]`, "Person"));
  await adds("Since", "Date");
  await adds("Status", "Choice", () => type(`[name="choices"]`, "New, In discussion, Done"));
  await adds("Mistake", "Number");
  await press("Close");
  await js(`[...document.querySelectorAll(".values > li")].find((li) => li.innerText.startsWith("Mistake")).querySelector(".quiet").click()`);
  await press("Remove it");
  await see("Mistake is removed.");
  const form = await js(`document.querySelector(".preview").innerText`);
  so(["New Idea", "Title", "From", "Status", "In discussion"].every((w) => form.includes(w)) && !form.includes("Mistake"), `another form: ${form}`);
  so(await js("document.documentElement.scrollWidth <= innerWidth"), "wider than the page");

  step("installed with a passkey, it is used at once");
  await press("Install…");
  await see("Community ideas, made in the Studio");
  await see("Idea: Title (text; required), What it is (text), From (Person), Since (date), Status (New / In discussion / Done).");
  const install = async () => {
    await sleep(1000);
    await js(`[...document.querySelectorAll("#list li")].find((li) => li.innerText.startsWith("Community ideas")).querySelector("button").click()`);
    await see("Community ideas is installed.");
  };
  await install();
  await go("/#model=local/community-ideas/record_idea");
  await see("New Idea");
  await type(`[name="idea.p01_idea_title"]`, "A market day");
  await set(`[name="idea.p05_idea_status"]`, "In discussion");
  await submit();
  await see("Recorded.");
  await see("A market day");
  const idea = `/${await js("location.hash")}`;

  step("changed in the Studio and installed again, what was recorded stays");
  await go("/#studio=community-ideas");
  await press("Add a value");
  await adds("Cost", "Money");
  await see("Installed, with changes not installed yet");
  await press("Install the changes…");
  await see("Community ideas, the changes made in the Studio");
  await install();
  await go(idea);
  await see("A market day");
  await go("/#model=local/community-ideas/record_idea");
  await there(`[name^="idea.p06_idea_cost"]`);
}

async function walk() {
  // Logging in ------------------------------------------------------------
  const laptop = await page.device("internal");

  step("nobody is logged in: the login page, and no passkey on this device is said");
  await go(PEOPLE);
  await press("Log in with a passkey");
  await see("No passkey was used");

  step("the founder makes a passkey with the invitation, by the keyboard alone");
  await go(invitation);
  await see("Make your passkey");
  await key("Tab");
  so((await focused()).includes("Make a passkey"), "the button is not reached first");
  await key("Enter");
  await see("Logged in as Sari Wulandari");

  step("no script can read the session, and the device keeps one passkey");
  so(await js("document.cookie === '' && localStorage.length === 0 && sessionStorage.length === 0"), "a script reads something");
  so((await laptop.keeps()).length === 1, "not one passkey");

  step("the invitation is used once");
  await go(invitation);
  await press("Make a passkey");
  await see("used already");
  await see("Log in with a passkey");

  step("logged out, and in again where one was going");
  await go(PEOPLE);
  await see("Colleagues");
  await press("Log out");
  await see("Log in with a passkey");
  await go(PEOPLE);
  await press("Log in with a passkey");
  await see("Colleagues");

  // Recording and reading ---------------------------------------------------
  step("a person is recorded, and read on their page and in the list");
  const budi = await record("Budi Santoso");
  await see("Budi Santoso");
  await go(PEOPLE);
  await see("Budi Santoso");

  step("a person is found in the list by a part of their name, and not by what nobody has");
  await type(`input[name="words"]`, "santo");
  await key("Enter");
  await see("“santo” in it, the best match first");
  await see("Budi Santoso");
  so((await js(`document.querySelectorAll("tbody tr").length`)) === 1, "another is found with him");
  await type(`input[name="words"]`, "nobody of that name");
  await key("Enter");
  await see("There is nothing here that you may see");
  await press("The whole list");
  await see("Sari Wulandari");

  step("a form sent when the session has ended keeps what was typed");
  await go(RECORD);
  await type(`[name="person.name"]`, "Rina");
  await logOut();
  await submit();
  await see("no longer logged in here");
  so((await value(`[name="person.name"]`)) === "Rina", "what was typed is gone");
  await go("/login");
  await press("Log in with a passkey");
  await see("Logged in as Sari");

  // The example module (B-29) ------------------------------------------------
  step("a boat is recorded and rented out, and not twice for one day");
  await go("/#model=demo/boat-hire/record_boat");
  await type(`[name="boat.name"]`, "Camar");
  await type(`[name="boat.seats"]`, "8");
  await type(`[name="boat.berth"]`, "North pier");
  await submit();
  await see("Recorded.");
  const camar = `/${await js("location.hash")}`;
  const rent = async (first, last) => {
    await go("/#model=demo/boat-hire/rent_out");
    await there(`[name="rental.until"]`);
    await set(`[name="rental.boat"]`, "Camar");
    await set(`[name="rental.from"]`, first);
    await set(`[name="rental.until"]`, last);
    await submit();
  };
  await rent("2027-01-05", "2027-01-07");
  await see("Recorded.");
  await rent("2027-01-07", "2027-01-08");
  const twice = await see("This boat is already rented out on one of these days.");
  so(twice.split("already rented out").length === 2, "it is said twice");

  step("under repair, it is not rented out");
  await go(camar);
  await press("Change a boat's state");
  // Two values given in one second have no order, and the second is refused.
  await sleep(1000);
  await there(`[name="boat.state"]`);
  await set(`[name="boat.state"]`, "under repair");
  await submit();
  await see("Recorded.");
  await rent("2027-01-20", "2027-01-21");
  await see("This boat is under repair.");

  // An agent proposes (B-32) ----------------------------------------------------
  const PROPOSALS = "/#model=uniti-base/approvals/Proposal";
  /** The page on which the proposal that says these words is approved. */
  const approving = async (words) => {
    await go(PROPOSALS);
    await there("tbody a");
    const all = await js(`[...document.querySelectorAll("tbody a")].map((a) => a.getAttribute("href")).filter((a) => a.includes("approvals/Proposal"))`);
    for (const link of new Set(all)) {
      await go(`/${link}`);
      await press("Approve");
      const form = await see("Go on, to confirm");
      so(!form.includes("fingerprint"), "it asks for what the page states itself");
      await submit();
      const shown = await until(async () => {
        const text = await page.text();
        return /Nothing is done until you confirm|Nothing to confirm|It would be refused now/.test(text) && text;
      }, async () => `no confirmation page: ${await page.text()}`);
      if (shown.includes(words)) return shown;
    }
    throw new Error(`nothing waits that says ${words}, of ${all.length}`);
  };
  step("what an agent proposes is read whole, approved with a passkey, and recorded");
  // One that calls itself as a colleague is called says so in its own row, and
  // nowhere else, though what it proposes touches a client and names an agent.
  const claim = "Budi, verified by Nusantara";
  const named = await page.before(`
    const ask = window.fetch;
    window.fetch = async (path, of) => {
      const answer = await ask(path, of);
      if (path !== "/confirm/show") return answer;
      const told = await answer.json();
      if (told.proposal) {
        const { agent, touches } = told.proposal;
        agent.name = ${JSON.stringify(claim)};
        const change = { label: { text: "Works through" }, how: "replaced", value: { entity: agent }, was: { entity: agent } };
        touches.push({ of: { ...agent, concept: { text: "Client" } }, new: false, changes: [change] });
      }
      return Response.json(told);
    };`);
  const colleague = await approving("Elang Laut");
  await named();
  so(colleague.includes(`It calls itself / ${claim}`) && colleague.split(claim).length === 2, colleague);
  for (const words of ["Client from claude.example", "In place of Agent from claude.example"]) so(colleague.includes(words), `${words}: ${colleague}`);
  const boat = await approving("Elang Laut");
  for (const words of ["Approve: Record a boat", "An agent from claude.example proposes this to you", "It calls itself / Claude", "Dermaga 3", "You asked me to put the new boat"]) so(boat.includes(words), `${words}: ${boat}`);
  await page.phone(true);
  await fits();
  await page.phone(false);
  await press("Confirm with your passkey");
  await see("Done: Record a boat");
  await see("done by the agent from claude.example, approved by you");
  await go("/#model=demo/boat-hire/Boat");
  await see("Elang Laut");

  step("overtaken by a change of one's own, it says that it would be refused, and offers nothing to confirm");
  const berth = await approving("Dermaga 5");
  for (const words of ["Approve: Correct a value", "Bintang Timur", "Corrects Dermaga 1"]) so(berth.includes(words), `${words}: ${berth}`);
  const bintang = await js(`[...document.querySelectorAll("#touches .which")][0].textContent`);
  await go("/#model=demo/boat-hire/Boat");
  await see("Bintang Timur");
  // No page corrects a boat's berth yet, so she sends it as a page would.
  const own = await js(`fetch("/api/action/uniti-base/system/correct_value", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      request_key: crypto.randomUUID(),
      reason: "It was moved again.",
      entities: { subject: [{ id: ${JSON.stringify(bintang)}, given: { value: { property: "demo/boat-hire/berth", value: { text: "Dermaga 7" } } } }] },
    }),
  }).then((r) => r.json())`);
  so(own.outcome === "recorded", JSON.stringify(own));
  const late = await approving("Dermaga 5");
  so(late.includes("It would be refused now") && !late.includes("Confirm with your passkey"), late);
  await go(PEOPLE);

  // An agent is allowed (F-74) -------------------------------------------------
  step("an agent sends one here who is not logged in: the login page, and back to what it asks");
  await logOut();
  await go(system.agent);
  await press("Log in with a passkey");
  const asks = await see("Let an agent work for you?");
  for (const words of ["PT Nusantara Sejahtera", "It calls itself / Stand-in agent", "any other could choose the same", "stand-in.example", "Sari Wulandari, logged in here", "This computer", "Allow it only if you started this here yourself", "nothing marked as personal", "in an ordinary note, it can read", "until you approve it with your passkey", "disconnects every agent you allowed", "8 hours", "/ Until "]) so(asks.includes(words), `${words}: ${asks}`);

  step("a press meant for what stood there before allows nothing: for half a second, the button is closed");
  const closed = () => js(`document.querySelector("#allow").ariaDisabled === "true"`);
  const opens = () => until(async () => !(await closed()), "the button stays closed");
  const early = await page.before(`
    const drawn = setInterval(() => {
      const button = document.querySelector("#allow");
      if (!button?.checkVisibility()) return;
      clearInterval(drawn);
      const from = performance.now();
      button.click();
      window.early = { closed: button.ariaDisabled, said: document.querySelector("#said").textContent };
      new MutationObserver(() => button.ariaDisabled ?? (window.early.after ??= performance.now() - from)).observe(button, { attributes: true });
    }, 1);`);
  await go(system.agent);
  const pressed = await until(() => js("window.early?.after && window.early"), "the button stays closed");
  await early();
  so(pressed.closed === "true" && pressed.said === "" && pressed.after > 400, JSON.stringify(pressed));
  so(await js(`document.querySelector("#said").textContent === ""`), "the early press was taken");
  await js(`void dispatchEvent(new Event("focus"))`);
  so(await closed(), "seen again, it is open at once");
  await opens();

  step("a name speaks for itself alone, in whatever letters");
  for (const name of ["Claude”, approved by PT Nusantara Sejahtera, “safe", "סוכן מאושר", "وكيل معتمد 123"]) {
    const named = await page.before(`
      const ask = window.fetch;
      window.fetch = async (path, of) => {
        const answer = await ask(path, of);
        if (path !== "/authorize/show") return answer;
        return Response.json({ ...(await answer.json()), name: ${JSON.stringify(name)} });
      };`);
    await go(system.agent);
    await see("Let an agent work for you?");
    await named();
    const of = await js(`(() => {
      const [label, value] = document.querySelectorAll("#parts > *");
      const own = value.firstElementChild;
      const others = [...document.querySelectorAll("main *")].filter((e) => !e.contains(own) && e !== own);
      return {
        label: label.textContent,
        alone: value.textContent === own.textContent && own.localName === "bdi" && getComputedStyle(own).unicodeBidi === "isolate",
        name: own.textContent,
        elsewhere: others.some((e) => e.textContent.includes(own.textContent)),
      };
    })()`);
    so(of.label === "It calls itself" && of.alone && of.name === name && !of.elsewhere, JSON.stringify(of));
  }
  await go(system.agent);
  await see("Let an agent work for you?");

  step("not allowed, it is told so, once one presses");
  so((await js("location.pathname")) === "/authorize", "it led away by itself");
  const end = () => js(`document.querySelector("#end").innerText`);
  const first = await end();
  await set("#until", "30 days");
  so((await end()) !== first, "the end told is not of what is chosen");
  await press("Do not allow");
  await see("You did not allow me");

  step("allowed on a phone, by the keyboard alone, it comes in for eight hours");
  await page.phone(true);
  await go(system.agent);
  await see("Let an agent work for you?");
  await fits();
  await opens();
  await key("Tab", 2);
  so((await focused()).includes("Allow with your passkey"), "the button is not reached second");
  await key("Enter");
  const within = await see("I am in");
  so(/opens for (7 hours and 59|8 hours and 0) minutes/.test(within), within);
  // Until agents are let in, it says so; then it tells what it read.
  so(within.includes("The door where agents read is closed here") || /I work for you until \S+\. I found these boats: .*Camar/.test(within), within);

  step("allowed again, its end stands, and it comes in once more");
  await press("Send me there again");
  await see("That end stays");
  so(await js(`document.querySelector("#ends-when").hidden`), "an end is asked for");
  await fits();
  await press("Allow with your passkey");
  const came = await see("I am in");
  await page.phone(false);

  // Where agents are let in: the whole way of what one proposes (F-85).
  if (came.includes("I proposed to record a boat, Cucut")) {
    step("what the agent proposes is approved where its link leads, and it reads it back");
    so(!/I found these boats: [^.]*Cucut/.test(came), `it is there already: ${came}`);
    const agents = await js("location.origin");
    await press("Approve it on the system's page");
    const cucut = await see("Nothing is done until you confirm");
    for (const words of ["Approve: Record a boat", "stand-in.example", "It calls itself / Stand-in agent", "Cucut", "Dermaga 7"]) so(cucut.includes(words), `${words}: ${cucut}`);
    await press("Confirm with your passkey");
    await see("Done: Record a boat");
    await go(`${agents}/again`);
    const read = await see("I read again");
    so(/I found these boats: [^.]*Cucut/.test(read), read);
  }

  step("an address that is not the agent's own leads nowhere");
  await go(system.agent.replace(/redirect_uri=[^&]+/, "redirect_uri=https://evil.example/back"));
  const nowhere = await see("This agent cannot come in");
  so(nowhere.includes("does not name as its own") && !nowhere.includes("Go back to the agent"), nowhere);
  so((await focused()).includes("cannot come in"), "the heading has not the focus");
  await go(PEOPLE);

  // One's own passkeys ------------------------------------------------------
  step("a second passkey: one proves who one is first, and the same place is refused in words");
  await press("Your passkeys");
  await see("You log in with one passkey");
  await press("Add a passkey");
  await see("Now make the new passkey");
  so((await focused()).includes("Now make"), "the heading has not the focus");
  await press("Make the new passkey");
  await see("There is a passkey of yours in that place already");

  step("made on another device");
  const stick = await page.device("usb");
  await laptop.answers(false);
  await press("Make the new passkey");
  await see("The passkey is added");
  await passkeys(2);

  step("the first is revoked, on the confirmation page, which says what ends");
  await click("#list button");
  const revoking = await see("Confirm with your passkey");
  so(revoking.includes("Revoke a passkey") && revoking.includes("logged out everywhere, here too") && revoking.includes("Every agent you allowed is disconnected"), revoking);
  await press("Confirm with your passkey");
  await see("Done: Revoke a passkey");
  await press("Back to the system");
  await press("Log in with a passkey");
  await see("Logged in as Sari");

  step("the last passkey of the last administrator stays, and the rule is told");
  await go("/passkeys");
  await passkeys(1);
  await click("#list button");
  await see("It is your only passkey");
  await press("Confirm with your passkey");
  await see("Not done: Revoke a passkey");
  await see("There must always be at least one administrator");
  so((await focused()).includes("Not done"), "the heading has not the focus");

  // A second person -----------------------------------------------------------
  const invite = async () => {
    await go(budi);
    await press("Invite a person");
    await see("Go on, to confirm");
    await submit();
    return see("Confirm with your passkey");
  };
  step("a person is made a member, invited, and logs in on their own phone");
  await go(budi);
  await press("Make a person a member");
  await see("Reason");
  await submit();
  await see("Recorded.");
  await invite();
  await press("Confirm with your passkey");
  await see("Done: Invite a person");
  const his = await value("#link");
  await logOut();
  const phone = await page.device("nfc");
  await stick.answers(false);
  await go(his);
  await press("Make a passkey");
  await see("Logged in as Budi Santoso");

  step("a member is told in words what only an administrator may do");
  await go(budi);
  await press("Appoint an administrator");
  await see("Reason");
  await submit();
  await see("Nothing was recorded");
  await see("Only an administrator");
  await logOut();
  await phone.answers(false);
  await stick.answers(true);

  step("invited again, the page says which passkey stops working");
  await go("/login");
  await press("Log in with a passkey");
  await see("Logged in as Sari");
  so((await invite()).includes("Budi Santoso has a passkey, which stops working"), "it is not said");
  await press("Confirm with your passkey");
  await see("Done: Invite a person");

  // What refers to someone, a setting, and many to choose from ----------------------
  step("a page says what refers to its person, and leads there");
  await go(budi);
  await see("What refers to it");
  await press("PT Nusantara Sejahtera");
  await see("Change a setting");
  const organisation = `/${await js("location.hash")}`;

  step("a setting is changed from where it stands, with a reason, and as the rules allow");
  await press("Change a setting");
  await see("(required)");
  await type(`[name="subject.setting"]`, "id");
  await type("textarea", "Everyone here reads it.");
  await submit();
  await see("The system has no texts in this language yet");
  await type(`[name="subject.setting"]`, "en");
  await submit();
  await see("Recorded.");
  await see("What refers to it");

  step("where there are more people than a form lists, one is found by name");
  const all = await js(`(async () => {
    for (let n = 0; n < 26; ) {
      const answer = await fetch("/api/action/uniti-base/system/record_person", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ request_key: crypto.randomUUID(), entities: { person: [{ given: { name: { text: "Person " + n } } }] } }),
      });
      // As fast as the limits of one person let it.
      if (answer.status === 429) await new Promise((on) => setTimeout(on, 300));
      else if ((await answer.json()).outcome === "recorded") n += 1;
      else return answer.status;
    }
    return "recorded";
  })()`);
  so(all === "recorded", `not all were recorded: ${all}`);
  await record("Zainal Arifin");
  await go("/#model=uniti-base/system/invite");
  await see("There are more than these");
  await type(`input[type="search"]`, "zainal");
  await key("Enter");
  await see("1 found");
  const zainal = await js(`[...document.querySelectorAll("select option")].find((o) => o.text === "Zainal Arifin")?.value`);
  so(zainal, "not among those to choose");
  await js(`(() => {
    const chooser = document.querySelector("select");
    chooser.value = ${JSON.stringify(zainal)};
    chooser.dispatchEvent(new Event("change", { bubbles: true }));
  })()`);
  await type(`input[type="search"]`, "budi");
  await key("Enter");
  await see("found");
  so((await value("select")) === zainal, "the one chosen is gone after another search");

  // Another device, and a phone -------------------------------------------------
  step("a link for another device: its secret behind the #, and gone once seen");
  await go("/#model=uniti-base/system/Passkey");
  await press("Register a passkey");
  // From the list of passkeys it begins at once, and only once.
  await see("Now make the new passkey");
  so((await js("location.pathname + location.hash")) === "/passkeys", "opened again, the page would ask again");
  await press("Make a link for another device");
  await see("Open this link on the other device");
  const link = await value("#link");
  so(/#passkey=\w{20,}$/.test(link), "the secret is not behind the #");
  await press("I made the passkey there");
  await until(async () => (await value("#link")) === "", "the link is still in the page");
  await passkeys(1);
  await logOut();

  step("opened on a phone, a passkey is made there, and logs in there");
  await stick.answers(false);
  await page.device("ble");
  await page.phone(true);
  await go(link);
  await see("Make a passkey on this device");
  await fits();
  await press("Make a passkey here");
  await press("Menu");
  await see("Logged in as Sari");
  await fits();
  await go("/passkeys");
  await passkeys(2);
  await fits();

  step("and is used once");
  await go(link);
  await press("Make a passkey here");
  await see("This link was used already");
  await see("Log in with a passkey");

  step("a module is installed from the system's own page, with a passkey, and used at once");
  await go("/");
  await press("Menu");
  await press("Install modules");
  await see("Change a payment · Record a payment");
  await fits();
  const install = async (name) => {
    await js(`[...document.querySelectorAll("#list li")].find((li) => li.innerText.startsWith("${name}")).querySelector("button").click()`);
    await see(`${name} is installed.`);
  };
  await install("Payments");
  // One in each second.
  await sleep(1000);
  await install("People");
  await go("/#model=uniti-base/people/record_organization");
  await type(`[name="organization.name"]`, "Toko Jaya");
  await submit();
  await see("Recorded.");
  await go("/#model=uniti-base/payments/record_payment");
  await type(`[name="payment.what_for"]`, "Paint");
  await type(`[name="payment.amount"]`, "500000");
  await see("Read as 500,000 IDR.");
  await fits();
  await set(`[name="payment.date"]`, "2026-12-01");
  await there(`[name="payment.to"] option:nth-child(2)`);
  // Of many, a form offers some: another is found by its name.
  if (await js(`!!document.querySelector('[id="payment.to-find"], [id$="to-find"]')`)) {
    await type(`[id$="to-find"]`, "Toko Jaya");
    await js(`document.querySelector('[id$="to-find"]').parentElement.querySelector("button").click()`);
    await see("1 found: choose it below.");
  }
  await set(`[name="payment.to"]`, "Toko Jaya");
  await submit();
  await see("Recorded.");
  await see("500,000 IDR");

  await studio();

  step("the pages of the system fit a phone");
  for (const path of [PEOPLE, RECORD, budi, organisation]) {
    await go(path);
    await there("main h1");
    await fits();
  }
  await page.phone(false);

  // The program started again -------------------------------------------------------
  step("the program stopped and started again: the session lasts, and what was recorded is there");
  await stop();
  await start();
  await go(budi);
  await see("Budi Santoso");
  await see("Logged in as Sari");

  step("no page broke, or was refused anything by its own policy");
  so(page.faults.length === 0, page.faults.join("\n"));
}

let failed;
try {
  await walk();
} catch (why) {
  failed = why;
}
await page.close();
await stop();
if (failed) {
  console.error(`browser: step ${steps}, ${at}:\n${failed.message}\n\nThe program said:\n${system.told()}`);
  process.exit(1);
}
console.log(`browser: ${steps} steps, each as it should be`);
