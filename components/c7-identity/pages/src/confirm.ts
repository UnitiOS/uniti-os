/** Identity's confirmation page (C7, doors 11 and 12): shows one act, as the
 *  system reads it for the person logged in, and confirms it with a touch of
 *  their passkey, bound to what was shown. It asks for nothing else, and what
 *  it shows is only ever text. */

import { device, NO_ANSWER, old, part, press, tell, type Told } from "./passkey";

type Shown = Told & {
  organisation?: string;
  person?: string;
  act?: string;
  definition?: string;
  parts?: { label: string; concept: string; name: string }[];
  reason?: string;
  shown?: string;
};

type Done = Told & { invitation?: string; reasons?: { name: string; message?: { text: string } }[] };

const act = new URLSearchParams(location.hash.slice(1)).get("act") ?? "";
let seen: Shown = {};

function row(label: string, value: string): void {
  const [dt, dd] = [document.createElement("dt"), document.createElement("dd")];
  dt.textContent = label;
  dd.textContent = value;
  part("parts").append(dt, dd);
}

function why(told: Told): string {
  switch (told.code) {
    case "slowed":
      return `This did not work too many times in a row: ${told.message?.text ?? "wait a little"}.`;
    case "not_recognised":
      return "This is not a passkey of the person logged in here. Nothing was done.";
    case "closed":
      return "There is nothing to confirm here: it was confirmed already, is too old, or was asked for by someone else.";
    case "confirmation_closed":
      return "A part of this is closed to you, so you cannot confirm it. Nothing was done.";
    case "recording_unknown":
      return "It is not known whether this was done. Wait a little, then confirm it again: it is not done twice.";
    case "writing_closed":
      return "The system has stopped recording, and whoever runs it must look at it first.";
    default:
      return NO_ANSWER;
  }
}

/** What stands there now; or why nothing does. */
async function show(): Promise<string | undefined> {
  const told = await tell<Shown>("/confirm/show", { act });
  if (told.code === "not_recognised") {
    location.replace(`/login#confirm=${act}`);
    return undefined;
  }
  part("act").hidden = told.outcome !== "shown";
  if (told.outcome !== "shown") return why(told);
  seen = told;
  part("organisation").textContent = told.organisation ?? "";
  part("what").textContent = told.act ?? "";
  part("means").textContent = told.definition ?? "";
  part("parts").replaceChildren();
  for (const p of told.parts ?? []) row(p.label, `${p.name} (${p.concept})`);
  if (told.reason) row("Reason", told.reason);
  row("Confirmed by", `${told.person ?? ""}, who is logged in here`);
  document.title = `Confirm: ${told.act ?? ""} — Uniti OS`;
  return undefined;
}

async function confirm(): Promise<string | undefined> {
  const ask = () => tell("/confirm/ask", { act, shown: seen.shown ?? "" });
  const told = await device<Done>(ask, "show", "/confirm/answer");
  if (typeof told === "string") return `${told} Nothing was done.`;
  if (told.code === "confirmation_changed") {
    return (await show()) ?? "This has changed since it was shown. Look at it again before you confirm it.";
  }
  if (told.outcome === "recorded" || told.outcome === "first_result") {
    finish(told);
    return undefined;
  }
  if (told.outcome === "rejected") {
    part("confirm").hidden = true;
    const reasons = ((told as Done).reasons ?? []).map((r) => r.message?.text ?? `Refused by the rule ${r.name}.`);
    return ["Nothing was done.", ...reasons].join(" ");
  }
  return why(told);
}

function finish(told: Done): void {
  part("act").hidden = true;
  part("done").hidden = false;
  part("is-done").textContent = `Done: ${seen.act ?? ""}`;
  if (told.invitation !== undefined) {
    part("hand-over").hidden = false;
    const whom = seen.parts?.[0]?.name ?? "the person invited";
    part("to-whom").textContent = `Give this link to ${whom} yourself. The system sends nothing.`;
    (part("link") as HTMLTextAreaElement).value = `${location.origin}/login#invitation=${told.invitation}`;
  }
  part("is-done").focus();
}

/** Selected where the browser lets no page copy. */
async function copy(): Promise<string> {
  const link = part("link") as HTMLTextAreaElement;
  try {
    await navigator.clipboard.writeText(link.value);
    return "The link is copied.";
  } catch {
    link.select();
    return "The link is selected: copy it with your keyboard.";
  }
}

addEventListener("hashchange", () => location.reload());

if (old()) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part("said").textContent = (await show()) ?? "";
  press("confirm", confirm);
  part("copy").addEventListener("click", async () => {
    part("said").textContent = await copy();
  });
}
