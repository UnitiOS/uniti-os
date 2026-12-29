/** What identity's pages share: a question of the system, answered by the
 *  person's device. */

export type Told = {
  outcome?: string;
  code?: string;
  question?: string;
  ask?: string;
  message?: { text: string };
};

export const NO_ANSWER = "The system did not answer, or something in it failed. Try again.";

/** Too much, or too many failures: this was not looked at, and how long to
 *  wait. What was sent before it may have been done. */
export const limited = (told: Told): string | undefined =>
  ["rate_limit", "held_back", "slowed"].includes(told.code ?? "")
    ? `Not tried: ${told.message?.text ?? "too many requests; wait a little"}.`
    : undefined;

/** What a device says that has one already. */
export const HELD = "This device holds a passkey of yours for this address already. Log in with it.";

/** An instant of the system's, in the time of the reader. */
export const when = (instant: string): string =>
  new Intl.DateTimeFormat("en-GB", { dateStyle: "long", timeStyle: "short" }).format(new Date(instant));

export const part = (id: string): HTMLElement => {
  const found = document.getElementById(id);
  if (!found) throw new Error(id);
  return found;
};

export async function tell<T extends Told>(path: string, body: object): Promise<T> {
  try {
    const answer = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(30_000),
    });
    return (await answer.json()) as T;
  } catch {
    return {} as T;
  }
}

/** Whether the browser knows passkeys as these pages ask for them. */
export const old = (): boolean =>
  typeof PublicKeyCredential === "undefined" || !("parseRequestOptionsFromJSON" in PublicKeyCredential);

/** Asks the system for a question, the device for its answer, and gives it
 *  back: what was told, or words, where the device gave none. */
export async function device<T extends Told>(ask: () => Promise<Told>, how: "make" | "show", to: string): Promise<T | Told | string> {
  const asked = await ask();
  if (asked.outcome !== "asked" || asked.ask === undefined) return asked;
  const question = JSON.parse(asked.ask);
  let shown: Credential | null;
  try {
    shown =
      how === "make"
        ? await navigator.credentials.create({ publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(question) })
        : await navigator.credentials.get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(question) });
  } catch (e) {
    if (e instanceof DOMException && e.name === "InvalidStateError") {
      return HELD;
    }
    return "No passkey was used: it was cancelled, took too long, or this device has none for this address.";
  }
  if (!shown) return NO_ANSWER;
  const answer = JSON.stringify((shown as PublicKeyCredential).toJSON());
  return tell<T>(to, { question: asked.question, answer });
}

/** One at a time; the button keeps the focus while it is waited for.
 *  `closed`: whether it is, for a reason of the page's own, which opens it. */
export function press(id: string, act: () => Promise<string | undefined>, closed = () => false): void {
  const button = part(id);
  button.addEventListener("click", async () => {
    if (button.getAttribute("aria-disabled") === "true") return;
    button.setAttribute("aria-disabled", "true");
    part("said").textContent = "Follow what your device asks.";
    part("said").textContent = (await act()) ?? "";
    if (!closed()) button.removeAttribute("aria-disabled");
  });
}

/** Selected where the browser lets no page copy. */
export async function copy(): Promise<string> {
  const link = part("link") as HTMLTextAreaElement;
  try {
    await navigator.clipboard.writeText(link.value);
    return "The link is copied.";
  } catch {
    link.select();
    return "The link is selected: copy it with your keyboard.";
  }
}
