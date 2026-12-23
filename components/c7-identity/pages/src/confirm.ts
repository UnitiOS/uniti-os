/** Identity's confirmation page (C7, doors 11 and 12): shows one act, as the
 *  system reads it for the person logged in, and confirms it with a touch of
 *  their passkey, bound to what was shown. It asks for nothing else, and what
 *  it shows is only ever text. */

import { copy, device, limited, NO_ANSWER, old, part, press, tell, type Told, when } from "./passkey";

type Words = { text: string; language?: string };

type Shown = Told & {
  organisation?: string;
  person?: string;
  act?: Words;
  definition?: Words;
  parts?: { label: Words; concept: Words; name: string; id: string }[];
  /** How many passkeys end with it, and of the one revoked, which. */
  revokes?: string;
  passkey?: { made: string; last: boolean };
  /** It is about the person who confirms. */
  own?: boolean;
  reason?: string;
  shown?: string;
};

type Done = Told & { invitation?: string; partly?: boolean; reasons?: { name: string; message?: Words }[] };

const act = new URLSearchParams(location.hash.slice(1)).get("act") ?? "";
let seen: Shown = {};

/** Words, marked with their language where it is not the page's. */
function say(at: HTMLElement, of: Words | undefined): void {
  at.textContent = of?.text ?? "";
  if (of?.language) at.lang = of.language;
  else at.removeAttribute("lang");
}

/** `id`: which one it is, since two may have one name. */
function row(label: Words, value: string, concept?: Words, id?: string): void {
  const [dt, dd] = [document.createElement("dt"), document.createElement("dd")];
  say(dt, label);
  dd.textContent = value;
  if (concept !== undefined) {
    const kind = document.createElement("span");
    say(kind, concept);
    dd.append(" (", kind, ")");
  }
  if (id !== undefined) {
    const which = document.createElement("span");
    which.className = "soft which";
    which.textContent = id;
    dd.append(which);
  }
  part("parts").append(dt, dd);
}

function why(told: Told): string {
  switch (told.code) {
    case "slowed":
      return `This did not work too many times in a row: ${told.message?.text ?? "wait a little"}.`;
    case "not_recognised":
      return "This is not a passkey of the person logged in here. Nothing was done.";
    case "closed":
      return "There is nothing to confirm here: it was confirmed already, is too old, was asked for by someone else, or is about a passkey that is revoked. If you confirmed an invitation and have no link of it, invite the person again.";
    case "confirmation_closed":
      return "A part of this is closed to you, so you cannot confirm it. Nothing was done.";
    case "recording_unknown":
      return "It is not known whether this was done. Wait a little, then open this page again: it is not done twice.";
    case "writing_closed":
      return "The system has stopped recording, and whoever runs it must look at it first.";
    default:
      return limited(told) ?? NO_ANSWER;
  }
}

/** It cannot be confirmed: what is left is to go back. */
function cannot(): void {
  const focused = document.activeElement === part("confirm");
  part("confirm").hidden = true;
  part("leave").textContent = "Back to the system";
  if (focused) part("what").focus();
}

/** Nothing can be confirmed: why, and the way on. Its heading is given the
 *  focus, so that who cannot see the page is told. */
function nothing(told: Told): void {
  const known = told.code === "closed" || told.code === "confirmation_closed";
  part("act").hidden = true;
  part("nothing").hidden = false;
  part("none").textContent = known ? "Nothing to confirm" : "This could not be read";
  part("why").textContent = why(told);
  part("again").hidden = known;
  part("none").focus();
}

/** What ends with the act, said before it is confirmed. */
function ending(of: Shown): string {
  const whom = of.parts?.[0]?.name ?? "this person";
  if (of.passkey) {
    if (of.own) {
      const then = of.passkey.last
        ? "It is your only passkey: you can log in again only if an administrator invites you again."
        : "You log in again with another passkey.";
      return `This passkey stops working, and you are logged out everywhere, here too. ${then}`;
    }
    const then = of.passkey.last ? ` It is the only passkey ${whom} has: to let them in again, invite them again.` : "";
    return `This passkey stops working, and ${whom} is logged out everywhere.${then}`;
  }
  if (!of.revokes || of.revokes === "0") return "";
  const all = of.revokes === "1" ? "a passkey, which stops" : `${of.revokes} passkeys, which stop`;
  return `${whom} has ${all} working when you confirm: they are logged out everywhere, and come in only with the new link. Do this if ${whom} lost their passkeys.`;
}

/** Shows what stands there now: whether it can be confirmed, and what to say
 *  where it cannot. */
async function show(): Promise<{ open: boolean; words?: string }> {
  const told = await tell<Shown>("/confirm/show", { act });
  if (told.code === "not_recognised") {
    location.replace(`/login#confirm=${act}`);
    return { open: false };
  }
  if (told.outcome !== "shown") {
    nothing(told);
    return { open: false };
  }
  part("act").hidden = false;
  part("nothing").hidden = true;
  seen = told;
  part("organisation").textContent = told.organisation ?? "";
  say(part("what"), told.act);
  say(part("means"), told.definition);
  part("parts").replaceChildren();
  for (const p of told.parts ?? []) row(p.label, p.name, p.concept, p.id);
  if (told.passkey) row({ text: "Passkey" }, `Made ${when(told.passkey.made)}`);
  if (told.reason) row({ text: "Reason" }, told.reason);
  row({ text: "Confirmed by" }, `${told.person ?? ""}, who is logged in here`);
  document.title = `Confirm: ${told.act?.text ?? ""} — Uniti OS`;
  // Nobody invites themselves again: who confirms has a passkey.
  if (told.own && !told.passkey) {
    cannot();
    part("add-one").hidden = false;
    return { open: false, words: "You log in here already. To make another passkey, add it with the one you have." };
  }
  part("ends").textContent = ending(told);
  return { open: true };
}

async function confirm(): Promise<string | undefined> {
  const ask = () => tell("/confirm/ask", { act, shown: seen.shown ?? "" });
  const told = await device<Done>(ask, "show", "/confirm/answer");
  if (typeof told === "string") return `${told} Nothing was done.`;
  if (told.code === "closed" || told.code === "confirmation_closed") {
    nothing(told);
    return undefined;
  }
  if (told.code === "confirmation_changed") {
    const now = await show();
    return now.open ? "This has changed since it was shown. Look at it again before you confirm it." : now.words;
  }
  if (told.code === "not_recognised") {
    // The passkey, or the session, which may have ended meanwhile: then the
    // login page, and back.
    const now = await show();
    return now.open ? why(told) : now.words;
  }
  if (told.outcome === "recorded" || told.outcome === "first_result") {
    finish(told);
    return undefined;
  }
  if (told.outcome === "rejected") {
    refused(told);
    return undefined;
  }
  return why(told);
}

/** A rule refused it: said as plainly as what was done, and in its place, so
 *  that nothing read before is taken for the outcome. */
function refused(told: Done): void {
  part("act").hidden = true;
  part("refused").hidden = false;
  part("is-refused").textContent = `Not done: ${seen.act?.text ?? ""}`;
  for (const r of told.reasons ?? []) {
    const p = document.createElement("p");
    say(p, r.message ?? { text: `Refused by the rule ${r.name}.` });
    part("reasons").append(p);
  }
  let still = "Nothing was changed.";
  if (told.partly) {
    still = "The invitation is recorded, but it has no link, and nobody can use it: the passkeys this person has could not be revoked.";
  } else if (seen.passkey) {
    still = "The passkey still works, and nobody was logged out.";
    if (seen.own && seen.passkey.last) still += " To revoke it, add another passkey first.";
  }
  part("still").textContent = still;
  part("to-passkeys").hidden = !(seen.own && seen.passkey);
  document.title = `Not done: ${seen.act?.text ?? ""} — Uniti OS`;
  part("is-refused").focus();
}

function finish(told: Done): void {
  part("act").hidden = true;
  part("done").hidden = false;
  part("is-done").textContent = `Done: ${seen.act?.text ?? ""}`;
  document.title = `Done: ${seen.act?.text ?? ""} — Uniti OS`;
  if (seen.passkey) {
    part("after").textContent = seen.own ? "The passkey is revoked. You are logged out everywhere." : "The passkey is revoked, and its holder is logged out everywhere.";
  }
  if (told.invitation !== undefined) {
    part("hand-over").hidden = false;
    const whom = seen.parts?.[0]?.name ?? "the person invited";
    part("to-whom").textContent = `Give this link to ${whom} yourself. The system sends nothing.`;
    (part("link") as HTMLTextAreaElement).value = `${location.origin}/login#invitation=${told.invitation}`;
  }
  part("is-done").focus();
}

addEventListener("hashchange", () => location.reload());

if (old()) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part("said").textContent = (await show()).words ?? "";
  part("again").addEventListener("click", () => location.reload());
  press("confirm", confirm);
  part("copy").addEventListener("click", async () => {
    part("said").textContent = await copy();
  });
}
