/** Identity's page of a person's own passkeys (C7, door 10): those they have,
 *  one more, and the way to revoke one, which is confirmed on the
 *  confirmation page as any act that ends access. */

import { copy, device, HELD, limited, NO_ANSWER, old, part, press, tell, type Told, when } from "./passkey";

type Mine = Told & { of?: { id: string; made: string; used: string }[] };

/** What the second step answers: a question to make a passkey. */
let question: Told | undefined;

function why(told: Told): string {
  switch (told.code) {
    case "not_recognised":
      return "This is not a passkey of yours, or it took too long. No passkey was added.";
    case "recording_unknown":
      return "It is not known whether the passkey was added. Wait a little, then open this page again.";
    default:
      return limited(told) ?? NO_ANSWER;
  }
}

/** Asks for the link of the act, and goes there: nothing is done by it. */
async function revoke(id: string): Promise<string | undefined> {
  const body = { request_key: crypto.randomUUID(), entities: { passkey: [{ id, given: {} }] } };
  const told = await tell<Told & { link?: string }>("/api/confirm/uniti-base/system/revoke_passkey", body);
  if (told.outcome !== "to_confirm" || !told.link?.startsWith("/confirm#")) return NO_ANSWER;
  location.assign(told.link);
  return undefined;
}

function item(of: { id: string; made: string; used: string }): HTMLLIElement {
  const li = document.createElement("li");
  const words = document.createElement("div");
  const [made, used] = [document.createElement("p"), document.createElement("p")];
  made.textContent = `Made ${when(of.made)}`;
  made.id = `made-${of.id}`;
  used.textContent = `Last used ${when(of.used)}`;
  used.className = "soft";
  words.append(made, used);
  const button = document.createElement("button");
  button.type = "button";
  button.className = "plain";
  button.textContent = "Revoke";
  button.setAttribute("aria-describedby", made.id);
  button.addEventListener("click", async () => {
    part("said").textContent = (await revoke(of.id)) ?? "";
  });
  li.append(words, button);
  return li;
}

/** Shows those there are now. */
async function show(): Promise<string | undefined> {
  const told = await tell<Mine>("/passkeys/list", {});
  if (told.code === "not_recognised") {
    location.replace("/login#passkeys");
    return undefined;
  }
  if (told.outcome !== "passkeys" || !told.of) return NO_ANSWER;
  part("passkeys").hidden = false;
  part("second").hidden = true;
  part("linked").hidden = true;
  (part("link") as HTMLTextAreaElement).value = "";
  part("advice").textContent =
    told.of.length === 1
      ? "You log in with one passkey. Add a second, on another device: if you lose the only one, an administrator must invite you again."
      : "You can log in with each of these. If you lose a device, revoke its passkey.";
  part("list").replaceChildren(...told.of.map(item));
  return undefined;
}

async function first(): Promise<string | undefined> {
  const told = await device(() => tell("/passkeys/ask", {}), "show", "/passkeys/shown");
  if (typeof told === "string") return told;
  if (told.outcome !== "asked") return why(told);
  question = told;
  part("passkeys").hidden = true;
  part("second").hidden = false;
  part("next").focus();
  return undefined;
}

/** The same showing, used for a link in place of a passkey here. */
async function elsewhere(): Promise<string | undefined> {
  if (!question?.question) return NO_ANSWER;
  const told = await tell<Told & { link?: string }>("/passkeys/link", { question: question.question });
  question = undefined;
  part("second").hidden = true;
  if (told.outcome !== "link" || !told.link) {
    const words = await show();
    part("yours").focus();
    return words ?? why(told);
  }
  part("linked").hidden = false;
  (part("link") as HTMLTextAreaElement).value = `${location.origin}/login#passkey=${told.link}`;
  part("is-link").focus();
  return undefined;
}

async function second(): Promise<string | undefined> {
  const asked = question;
  if (!asked) return NO_ANSWER;
  const told = await device(async () => asked, "make", "/passkeys/add");
  // The device kept none: the same question may be asked of it again.
  if (told === HELD) return "There is a passkey of yours in that place already. Choose another place.";
  if (typeof told === "string") return told;
  question = undefined;
  const words = await show();
  part("yours").focus();
  return told.outcome === "added" ? (words ?? "The passkey is added. You can log in with it from now on.") : why(told);
}

if (old()) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part("said").textContent = (await show()) ?? "";
  press("add", first);
  press("make", second);
  press("elsewhere", elsewhere);
  part("copy").addEventListener("click", async () => {
    part("said").textContent = await copy();
  });
  part("seen").addEventListener("click", async () => {
    part("said").textContent = (await show()) ?? "";
    part("yours").focus();
  });
  part("stop").addEventListener("click", async () => {
    question = undefined;
    part("said").textContent = (await show()) ?? "No passkey was added.";
    part("yours").focus();
  });
  // From where a page of the shell offers to add one: as if the button here were
  // pressed, once, so that the page opened again asks nothing by itself.
  if (location.hash === "#add" && !part("passkeys").hidden) {
    history.replaceState(null, "", location.pathname);
    part("add").focus();
    part("add").click();
  }
}
