/** Identity's confirmation page (C7, doors 11 and 12): shows one act, as the
 *  system reads it for the person logged in, and confirms it with a touch of
 *  their passkey, bound to what was shown. It asks for nothing else, and what
 *  it shows is only ever text. */

import { copy, device, limited, NO_ANSWER, old, part, press, tell, type Told, when } from "./passkey";
import { type Proposal, say, time, touches, type Words } from "./proposal";

type Reasons = { name: string; message?: Words }[];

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
  /** What an agent proposes: the act is then the one proposed. */
  proposal?: Proposal;
  /** The answer it would have now, where it would be refused. */
  refused?: { reasons?: Reasons };
  /** What to know before it is recorded, by its code. */
  warnings?: { code: string; constraint?: string }[];
};

type Done = Told & {
  invitation?: string;
  partly?: boolean;
  reasons?: Reasons;
  /** Of an approval: what became of the action approved. */
  carried_out?: Told & { reasons?: Reasons };
};

const act = new URLSearchParams(location.hash.slice(1)).get("act") ?? "";
let seen: Shown = {};

const WARNED: Record<string, string> = {
  correction_retracted: "What is taken back was a correction. The value it had corrected does not come back with this.",
  old_gap: "Something that must be there was missing before this already, and still is after it.",
  old_violation: "A rule was not kept here before this already, and still is not after it.",
};

/** Why a rule refused it, a paragraph each. */
function because(reasons: Reasons | undefined, at: string): void {
  part(at).replaceChildren(
    ...(reasons ?? []).map((r) => {
      const p = document.createElement("p");
      say(p, r.message ?? { text: `Refused by the rule ${r.name}.` });
      return p;
    }),
  );
}

/** The value stands apart from the page's own words, whichever way it is
 *  written. `id`: which one it is, since two may have one name. */
function row(label: Words, value: string, concept?: Words, id?: string): void {
  const [dt, dd, of] = [document.createElement("dt"), document.createElement("dd"), document.createElement("bdi")];
  say(dt, label);
  of.textContent = value;
  dd.append(of);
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
    case "not_recognised":
      return "This is not a passkey of the person logged in here. Nothing was done.";
    case "closed":
      return "There is nothing to confirm here: it was confirmed already, is too old, was asked for by someone else, waits for someone else to approve, or is about a passkey that is revoked. If you confirmed an invitation and have no link of it, invite the person again.";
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

/** Who proposes, in the page's own words: by where it comes from. The name it
 *  gave itself, which could be a colleague's, stands in a row of its own. */
function agent(of: Proposal): string {
  const from = of.agent.claims?.from;
  return from === undefined ? "agent" : `agent from ${from}`;
}

/** What ends with the act, said before it is confirmed. */
function ending(of: Shown): string {
  if (of.proposal) {
    if (of.refused) return "";
    return `Checked just now, it would be accepted. When you confirm, it is checked once more and recorded at once, exactly as it stands here: done by the ${agent(of.proposal)}, approved by you.`;
  }
  const whom = of.parts?.[0]?.name ?? "this person";
  if (of.passkey) {
    if (of.own) {
      const then = of.passkey.last
        ? "It is your only passkey: you can log in again only if an administrator invites you again."
        : "You log in again with another passkey.";
      return `This passkey stops working, and you are logged out everywhere, here too. Every agent you allowed is disconnected. ${then}`;
    }
    const then = of.passkey.last ? ` It is the only passkey ${whom} has: to let them in again, invite them again.` : "";
    return `This passkey stops working, and ${whom} is logged out everywhere. Every agent they allowed is disconnected.${then}`;
  }
  if (!of.revokes || of.revokes === "0") return "";
  const all = of.revokes === "1" ? "a passkey, which stops" : `${of.revokes} passkeys, which stop`;
  return `${whom} has ${all} working when you confirm: they are logged out everywhere, every agent they allowed is disconnected, and they come in only with the new link. Do this if ${whom} lost their passkeys.`;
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
  const of = told.proposal;
  part("touches").hidden = part("from-whom").hidden = of === undefined;
  if (of) {
    say(part("what"), { ...told.act, text: `Approve: ${told.act?.text ?? ""}` });
    part("from-whom").textContent = `An ${agent(of)} proposes this to you. Nothing of it is recorded yet.`;
    part("touches").replaceChildren(...touches(of));
    row({ text: "Proposed by" }, `An ${agent(of)}`, undefined, of.agent.id);
    if (of.agent.name) row({ text: "It calls itself" }, of.agent.name);
    row({ text: "Proposed on" }, time(of.proposed));
    if (of.name) row({ text: "What it calls this" }, of.name);
    if (of.reason) row({ text: "The reason it gives" }, of.reason);
  }
  if (told.reason) row({ text: of ? "Your reason" : "Reason" }, told.reason);
  row({ text: "Confirmed by" }, `${told.person ?? ""}, who is logged in here`);
  document.title = `Confirm: ${told.act?.text ?? ""} — Uniti OS`;
  // Nobody invites themselves again: who confirms has a passkey.
  if (told.own && !told.passkey) {
    cannot();
    part("add-one").hidden = false;
    return { open: false, words: "You log in here already. To make another passkey, add it with the one you have." };
  }
  part("ends").textContent = ending(told);
  const warned = [...new Set((told.warnings ?? []).map((w) => `${WARNED[w.code] ?? w.code}${w.constraint ? ` (${w.constraint})` : ""}`))];
  part("warned").hidden = warned.length === 0;
  part("warned").replaceChildren(
    ...warned.map((words) => {
      const p = document.createElement("p");
      p.textContent = words;
      return p;
    }),
  );
  const refused = told.refused !== undefined;
  part("now-refused").hidden = !refused;
  part("until").hidden = refused;
  if (refused) {
    because(told.refused?.reasons, "now-reasons");
    cannot();
    return { open: false };
  }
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
    if (seen.proposal) approved(told);
    else finish(told);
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
  because(told.reasons, "reasons");
  let still = "Nothing was changed.";
  if (seen.proposal && told.outcome !== "rejected") {
    // The approval is recorded, and used; the action it approved is not.
    because(told.carried_out?.reasons, "reasons");
    still = `Your approval is recorded, but what it approved was refused, and nothing else was changed. The agent may propose it anew.`;
  } else if (told.partly) {
    still = "The invitation is recorded, but it has no link, and nobody can use it: the passkeys this person has could not be revoked.";
  } else if (seen.passkey) {
    still = "The passkey still works. Nobody was logged out, and no agent disconnected.";
    if (seen.own && seen.passkey.last) still += " To revoke it, add another passkey first.";
  }
  part("still").textContent = still;
  part("to-passkeys").hidden = !(seen.own && seen.passkey);
  document.title = `Not done: ${seen.act?.text ?? ""} — Uniti OS`;
  part("is-refused").focus();
}

/** What became of the action approved, which is one of its own. */
function approved(told: Done): void {
  if (told.carried_out?.outcome === "rejected") return refused(told);
  const known = told.carried_out?.outcome === "recorded";
  const who = seen.proposal ? agent(seen.proposal) : "agent";
  part("after").textContent = known
    ? `It is recorded: done by the ${who}, approved by you.`
    : "Your approval is recorded. Whether what it approved is recorded too is not known here: look at it in the system before it is proposed anew.";
  finish(told, known ? "Done" : "Approved");
}

function finish(told: Done, word = "Done"): void {
  part("act").hidden = true;
  part("done").hidden = false;
  part("is-done").textContent = `${word}: ${seen.act?.text ?? ""}`;
  document.title = `${word}: ${seen.act?.text ?? ""} — Uniti OS`;
  if (seen.passkey) {
    part("after").textContent = seen.own
      ? "The passkey is revoked. You are logged out everywhere, and every agent you allowed is disconnected."
      : "The passkey is revoked. Its holder is logged out everywhere, and every agent they allowed is disconnected.";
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
