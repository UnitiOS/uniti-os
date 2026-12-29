/** Identity's page "allow this client" (C7, door 9): a client sent a person
 *  here, and they say whether its agent may work for them, with a touch of
 *  their passkey, bound to what was shown. What the client says of itself is
 *  told as its own claim, and only ever as text. Nothing leads away from here
 *  before the person pressed. */

import { device, limited, NO_ANSWER, old, part, press, tell, type Told, when } from "./passkey";

type Comes = Told & {
  organisation?: string;
  person?: string;
  /** What it calls itself, where it does. */
  name?: string;
  /** What it is known by. */
  host?: string;
  /** The host it goes back to; none: this computer. */
  goes?: string;
  changed?: boolean;
  /** The ends to choose from; or the one that stands. */
  ends?: string[];
  stands?: string;
  shown?: string;
  /** Where one goes who does not allow it. */
  denied?: string;
  /** It cannot be asked so: of whom, or with what error, and the way back. */
  wrong?: string;
  error?: string;
  to?: string;
  reasons?: { name: string; message?: { text: string } }[];
};

const asks = location.search.slice(1);
let seen: Comes = {};

/** How long each end offered is from now, in words. */
function long(end: string): string {
  const hours = Math.max(1, Math.round((Date.parse(end) - Date.now()) / 3_600_000));
  const [n, one] = hours < 24 ? [hours, "hour"] : [Math.round(hours / 24), "day"];
  return `${n} ${one}${n === 1 ? "" : "s"}`;
}

/** The end of what is chosen: apart, for a phone cuts what a list holds. */
function chosen(): void {
  const end = (part("until") as HTMLSelectElement).value;
  part("end").textContent = end === "" ? "" : `Until ${when(end)}`;
}

/** The value stands apart from the page's own words, whichever way it is
 *  written: what a client claims turns or joins none of them. */
function row(label: string, value: string, after = ""): void {
  const [dt, dd, of] = [document.createElement("dt"), document.createElement("dd"), document.createElement("bdi")];
  dt.textContent = label;
  of.textContent = value;
  dd.append(of, after);
  part("parts").append(dt, dd);
}

function paragraphs(at: string, all: string[]): void {
  part(at).replaceChildren(
    ...all.map((words) => {
      const p = document.createElement("p");
      p.textContent = words;
      return p;
    }),
  );
}

/** How long the button to allow stays closed once the page is seen: a press
 *  meant for what stood there before allows nothing. */
const REST = 500;
let resting: ReturnType<typeof setTimeout> | undefined;
let asking = false;

function rest(): void {
  part("allow").setAttribute("aria-disabled", "true");
  clearTimeout(resting);
  resting = setTimeout(() => {
    resting = undefined;
    if (!asking) part("allow").removeAttribute("aria-disabled");
  }, REST);
}

/** Away to the client, once pressed. */
function leave(to: string | undefined): void {
  if (to !== undefined) location.replace(to);
}

/** Nothing can be allowed: why, and the ways on. */
function nothing(title: string, why: string, ways: { to?: string | undefined; again?: boolean } = {}): void {
  part("asks").hidden = true;
  part("nothing").hidden = false;
  part("none").textContent = title;
  part("why").textContent = why;
  part("back").hidden = ways.to === undefined;
  part("back").onclick = () => leave(ways.to);
  part("again").hidden = !ways.again;
  document.title = `${title} — Uniti OS`;
  part("none").focus();
}

const CANNOT = "This agent cannot come in";

function why(told: Told): string {
  switch (told.code) {
    case "not_recognised":
      return "This is not a passkey of the person logged in here. Nothing was allowed.";
    case "confirmation_closed":
      return "A part of this is closed to you, so you cannot allow it. Nothing was allowed.";
    case "recording_unknown":
      return "It is not known whether this was allowed. Wait a little, then start again from the agent: nothing is allowed twice.";
    case "writing_closed":
      return "The system has stopped recording, and whoever runs it must look at it first.";
    default:
      return limited(told) ?? NO_ANSWER;
  }
}

/** Shows what is asked now; whether it can be allowed. */
async function show(): Promise<boolean> {
  const told = await tell<Comes>("/authorize/show", { asks });
  if (told.code === "not_recognised") {
    location.replace(`/login#allow=${encodeURIComponent(asks)}`);
    return false;
  }
  if (told.outcome === "nowhere") {
    const words =
      told.wrong === "return"
        ? "Whoever sent you here asks to go back to an address that the agent does not name as its own. That may be an attempt to get in through you. Nothing was allowed."
        : "Whoever sent you here is no agent that this system knows. Nothing was allowed.";
    nothing(CANNOT, words);
    return false;
  }
  if (told.outcome === "wrong") {
    nothing(CANNOT, `The agent asked in a way that this system does not take (${told.error ?? ""}). Nothing was allowed.`, { to: told.to });
    return false;
  }
  if (told.outcome !== "shown") {
    nothing("This could not be read", why(told), { again: true });
    return false;
  }
  seen = told;
  part("nothing").hidden = true;
  part("asks").hidden = false;
  part("organisation").textContent = told.organisation ?? "";
  part("who").textContent = told.name
    ? "The agent chose its name itself, and any other could choose the same."
    : "The agent gives no name.";
  part("parts").replaceChildren();
  if (told.name) row("It calls itself", told.name);
  row("It comes from", told.host ?? "");
  row("It goes back to", told.goes ?? "This computer");
  row("It would work for", told.person ?? "", ", logged in here");
  const warned: string[] = [];
  if (told.goes === undefined) warned.push("Any program on this computer may be the one that asks. Allow it only if you started this here yourself, just now.");
  if (told.changed) warned.push("Since you last allowed it, it changed the addresses it may go back to. If you did not expect that, do not allow it.");
  part("not-yours").hidden = told.goes === undefined;
  part("warned").hidden = warned.length === 0;
  paragraphs("warned", warned);
  part("stands").hidden = told.stands === undefined;
  if (told.stands !== undefined) {
    part("stands").textContent = `You allowed it before, until ${when(told.stands)}. That end stays: allowed now, it only comes in once more.`;
  }
  part("ends-when").hidden = told.ends === undefined;
  part("until").replaceChildren(...(told.ends ?? []).map((end) => new Option(long(end), end)));
  chosen();
  rest();
  return true;
}

async function allow(): Promise<string | undefined> {
  asking = true;
  try {
    return await allowed();
  } finally {
    asking = false;
  }
}

async function allowed(): Promise<string | undefined> {
  const until = seen.stands === undefined ? (part("until") as HTMLSelectElement).value : "";
  const ask = () => tell("/authorize/ask", { asks, shown: seen.shown ?? "", until });
  const told = await device<Comes>(ask, "show", "/authorize/answer");
  if (typeof told === "string") return `${told} Nothing was allowed.`;
  if (told.outcome === "allowed") {
    leave((told as Comes).to);
    return "Allowed. You go back to the agent.";
  }
  if (told.outcome === "rejected") {
    nothing("Not allowed", "The system refused to record it:", { to: seen.denied });
    paragraphs("reasons", ((told as Comes).reasons ?? []).map((r) => r.message?.text ?? `Refused by the rule ${r.name}.`));
    return undefined;
  }
  if (told.code === "confirmation_changed") {
    return (await show()) ? "This has changed since it was shown. Look at it again before you allow it." : undefined;
  }
  // The passkey, or the session, which may have ended meanwhile: then the
  // login page, and back.
  if (told.code === "not_recognised") return (await show()) ? why(told) : undefined;
  return why(told);
}

if (old()) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part("again").addEventListener("click", () => location.reload());
  part("deny").addEventListener("click", () => leave(seen.denied));
  part("until").addEventListener("change", chosen);
  press("allow", allow, () => resting !== undefined);
  // Seen again: from another tab or window, or gone back to.
  document.addEventListener("visibilitychange", rest);
  addEventListener("pageshow", rest);
  addEventListener("focus", rest);
  await show();
}
