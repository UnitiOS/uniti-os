/** Identity's login page (C7), apart from the shell: a passkey shown, or made
 *  with an invitation. It keeps nothing: what begins is a cookie this script
 *  cannot read. The invitation stands after the `#`, which a browser never
 *  sends in an address. */

import { device, limited, NO_ANSWER, old, part, press, tell, type Told } from "./passkey";

const said = new URLSearchParams(location.hash.slice(1));
const invitation = said.get("invitation");
/** Made by the person themselves, where they are logged in. */
const link = said.get("passkey");

const USED = "This link was used already, or is older than 10 minutes. If you made your passkey here, log in with it; otherwise make a new link where you are logged in.";

/** Why it was refused, in words for this page. */
function why(told: Told): string {
  switch (told.code) {
    case "not_recognised":
      if (link !== null) return USED;
      return invitation === null
        ? "This passkey is not known here. Try another one, or ask an administrator for a new invitation."
        : "This invitation was used already, or is too old. If you made your passkey, log in with it; otherwise ask for a new invitation.";
    case "recording_unknown":
      if (link !== null) return "It is not known whether your passkey was kept. Wait a little, then log in with it. If it is not known here, make a new link where you are logged in.";
      return "It is not known whether your passkey was kept. Wait a little, then log in with it, or open the link again: a second one is made only if the first was not kept.";
    default:
      return limited(told) ?? NO_ANSWER;
  }
}

/** Where a person was going: a page of the shell's, their own passkeys, an
 *  act to confirm, or an agent to allow, with what it asks. */
function onward(): string {
  if (said.has("passkeys")) return "/passkeys";
  if (said.has("modules")) return "/modules";
  const asks = said.get("allow");
  if (asks !== null) return `/authorize?${asks}`;
  const act = said.get("confirm");
  return act !== null && /^[0-9a-f]{32}$/.test(act) ? `/confirm#act=${act}` : `/#${said.get("to") ?? ""}`;
}

async function through(ask: () => Promise<Told>, how: "make" | "show", to: string): Promise<string | undefined> {
  const told = await device(ask, how, to);
  if (typeof told === "string") return told;
  if (told.outcome !== "logged_in") return why(told);
  location.replace(onward());
  return undefined;
}

const make = () => through(() => tell("/login/invited", { invitation }), "make", "/login/register");
const here = () => through(() => tell("/login/linked", { link }), "make", "/login/added");
const show = () => through(() => tell("/login/ask", {}), "show", "/login/answer");

/** An invitation that no longer works leaves the way of a passkey made. */
async function come(act: () => Promise<string | undefined>): Promise<string | undefined> {
  const words = await act();
  if (words !== undefined && (invitation ?? link) !== null) part("log-in").hidden = false;
  if (words === USED) part("another").hidden = true;
  return words;
}

// Another link opened in this tab changes only what stands after the `#`.
addEventListener("hashchange", () => location.reload());

if (old()) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part(link !== null ? "another" : invitation === null ? "log-in" : "invited").hidden = false;
  if ((invitation ?? link) !== null) document.title = "Make your passkey — Uniti OS";
  press("make", () => come(make));
  press("make-here", () => come(here));
  press("show", () => come(show));
}
