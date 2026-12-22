/** Identity's login page (C7), apart from the shell: a passkey shown, or made
 *  with an invitation. It keeps nothing: what begins is a cookie this script
 *  cannot read. The invitation stands after the `#`, which a browser never
 *  sends in an address. */

type Told = {
  outcome?: string;
  code?: string;
  question?: string;
  ask?: string;
  message?: { text: string };
};

const part = (id: string): HTMLElement => {
  const found = document.getElementById(id);
  if (!found) throw new Error(id);
  return found;
};

const said = new URLSearchParams(location.hash.slice(1));
const invitation = said.get("invitation");

async function tell(path: string, body: object): Promise<Told> {
  try {
    const answer = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(30_000),
    });
    return (await answer.json()) as Told;
  } catch {
    return {};
  }
}

const NO_ANSWER = "The system did not answer, or something in it failed. Try again.";

/** Why it was refused, in words for this page. */
function why(told: Told): string {
  switch (told.code) {
    case "slowed":
      return `This did not work too many times in a row: ${told.message?.text ?? "wait a little"}.`;
    case "not_recognised":
      return invitation === null
        ? "This passkey is not known here. Try another one, or ask an administrator for a new invitation."
        : "This invitation was used already, or is too old. If you made your passkey, log in with it; otherwise ask for a new invitation.";
    case "recording_unknown":
      return "It is not known whether your passkey was kept. Wait a little, then log in with it, or open your invitation again: a second one is made only if the first was not kept.";
    default:
      return NO_ANSWER;
  }
}

/** Asks the system for a question, the device for its answer, and gives it
 *  back. What to say where it did not come to that. */
async function through(ask: () => Promise<Told>, device: (question: unknown) => Promise<Credential | null>, to: string): Promise<string | undefined> {
  const asked = await ask();
  if (asked.outcome !== "asked" || asked.ask === undefined) return why(asked);
  let shown: Credential | null;
  try {
    shown = await device(JSON.parse(asked.ask));
  } catch (e) {
    if (e instanceof DOMException && e.name === "InvalidStateError") {
      return "This device holds a passkey of yours for this address already. Log in with it.";
    }
    return "No passkey was used: it was cancelled, took too long, or this device has none for this address.";
  }
  if (!shown) return NO_ANSWER;
  const answer = JSON.stringify((shown as PublicKeyCredential).toJSON());
  const told = await tell(to, { question: asked.question, answer });
  if (told.outcome !== "logged_in") return why(told);
  // Only ever a place of the shell's: what stands after its `#`.
  location.replace(`/#${said.get("to") ?? ""}`);
  return undefined;
}

const make = () =>
  through(
    () => tell("/login/invited", { invitation }),
    (q) =>
      navigator.credentials.create({
        publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(q as PublicKeyCredentialCreationOptionsJSON),
      }),
    "/login/register",
  );

const show = () =>
  through(
    () => tell("/login/ask", {}),
    (q) =>
      navigator.credentials.get({
        publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(q as PublicKeyCredentialRequestOptionsJSON),
      }),
    "/login/answer",
  );

/** One at a time; the button keeps the focus while it is waited for. */
function press(id: string, act: () => Promise<string | undefined>): void {
  const button = part(id);
  button.addEventListener("click", async () => {
    if (button.getAttribute("aria-disabled") === "true") return;
    button.setAttribute("aria-disabled", "true");
    part("said").textContent = "Follow what your device asks.";
    const words = await act();
    part("said").textContent = words ?? "";
    button.removeAttribute("aria-disabled");
    // An invitation that no longer works leaves the way of a passkey made.
    if (words !== undefined && invitation !== null) part("log-in").hidden = false;
  });
}

// Another link opened in this tab changes only what stands after the `#`.
addEventListener("hashchange", () => location.reload());

if (typeof PublicKeyCredential === "undefined" || !("parseRequestOptionsFromJSON" in PublicKeyCredential)) {
  part("said").textContent = "This browser is too old for passkeys. Use a newer one.";
} else {
  part(invitation === null ? "log-in" : "invited").hidden = false;
  if (invitation !== null) document.title = "Make your passkey — Uniti OS";
  press("make", make);
  press("show", show);
}
