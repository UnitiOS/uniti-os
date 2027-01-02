/** Identity's page of the modules there are (C7, door 12; F-98): what each
 *  one does, and a button to install it, confirmed with a passkey. */

import { device, limited, NO_ANSWER, old, part, tell, type Told } from "./passkey";

/** `name`, `holds`: of a draft of the organisation's own, what is in it. */
type Module = { module: string; version: string; installed?: string; acts: string[]; name?: string; holds?: { label: string; values: string[] }[] };
type Modules = Told & { of?: Module[]; why?: string };

/** `uniti-base/boat-hire` is told as "Boat hire". */
const named = (m: Module): string => {
  if (m.name) return m.name;
  const name = (m.module.split("/")[1] ?? m.module).replaceAll("-", " ");
  return name.charAt(0).toUpperCase() + name.slice(1);
};

function why(told: Modules): string {
  switch (told.code) {
    case "not_recognised":
      return "This is not a passkey of yours, or it took too long. Nothing was installed.";
    case "confirmation_changed":
      return "It was changed after this page showed it, so nothing was installed. What it holds now is shown: read it, then try again.";
    case "recording_unknown":
      return "It is not known whether it was installed. Wait a little, then open this page again.";
    default:
      return limited(told) ?? told.why ?? NO_ANSWER;
  }
}

/** One at a time: every button waits for the one pressed. */
let busy = false;
async function install(m: Module): Promise<void> {
  if (busy) return;
  busy = true;
  part("said").textContent = "Follow what your device asks.";
  const told = await device<Modules>(() => tell("/modules/ask", { module: m.module, version: m.version }), "show", "/modules/install");
  let words = typeof told === "string" ? told : why(told);
  if (typeof told !== "string" && told.outcome === "installed") {
    words = (await show()) ?? `${named(m)} is installed. Its pages are in the menu of the system.`;
    part("all").focus();
  }
  if (typeof told !== "string" && told.code === "confirmation_changed") words = (await show()) ?? words;
  part("said").textContent = words;
  busy = false;
}

function item(m: Module): HTMLLIElement {
  const li = document.createElement("li");
  const words = document.createElement("div");
  const [name, does] = [document.createElement("p"), document.createElement("p")];
  name.textContent = m.holds ? `${named(m)}, ${m.installed ? "the changes made in the Studio" : "made in the Studio"}` : m.installed && m.installed !== m.version ? `${named(m)}, ${m.version} in place of ${m.installed}` : named(m);
  name.id = `name-${m.module}`;
  does.textContent = m.holds ? m.holds.map((t) => `${t.label}: ${t.values.join(", ")}.`).join(" ") : m.acts.join(" · ");
  does.className = "soft";
  words.append(name, does);
  li.append(words);
  if (m.installed === m.version) return li;
  const button = document.createElement("button");
  button.type = "button";
  button.className = "plain";
  button.textContent = m.installed ? "Update" : "Install";
  button.setAttribute("aria-describedby", name.id);
  button.addEventListener("click", () => void install(m));
  li.append(button);
  return li;
}

/** Shows what there is now. */
async function show(): Promise<string | undefined> {
  const told = await tell<Modules>("/modules/list", {});
  if (told.code === "not_recognised") {
    location.replace("/login#modules");
    return undefined;
  }
  if (told.outcome !== "modules" || !told.of) return NO_ANSWER;
  const there = (m: Module): boolean => m.installed === m.version;
  // One that the Studio sent here stands first.
  const asked = new URLSearchParams(location.hash.slice(1)).get("install");
  const open = told.of.filter((m) => !there(m)).sort((a, b) => Number(b.module === asked) - Number(a.module === asked));
  part("modules").hidden = false;
  part("none").hidden = open.length > 0;
  part("list").replaceChildren(...open.map(item));
  part("there").replaceChildren(...told.of.filter(there).map(item));
  return undefined;
}

part("said").textContent = (await show()) ?? "";
if (old()) part("said").textContent = "This browser is too old for passkeys, so nothing can be installed with it. Use a newer one.";
