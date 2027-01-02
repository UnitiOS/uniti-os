/** The doors the shell asks, as any client (I-B5; F-50): paths of the server
 *  that gave it its page, and nothing else. */

import type { Call } from "./call";
import type { Place } from "./link";
import type { Label, Page } from "./page";

/** A place an answer names: told, or closed to the reader. */
export type Told = string | { signal: string };

export type Reason = {
  name: string;
  entity?: Told | { new: string; place: string };
  part?: { name?: string; address?: string };
  message?: Label;
};

export type Warning = {
  code: string;
  entity?: Told;
  part?: { name?: string; address?: string };
  constraint?: string;
};

export type Answer =
  | { outcome: "recorded"; new: { entity: string; id: string }[]; warnings?: Warning[] }
  | { outcome: "first_result" }
  /** `first`: told again, for the same request sent again. */
  | { outcome: "rejected"; first?: true; reasons: Reason[]; warnings?: Warning[] }
  | { outcome: "refused" | "closed" | "not_tried"; code: string; message?: Label }
  | { outcome: "fault"; code: string; again?: string; request?: string }
  /** Where the person confirms it. */
  | { outcome: "to_confirm"; link: string }
  /** No answer came: whether it was carried out is not known. */
  | { outcome: "no_answer" };

const OUTCOMES = ["recorded", "first_result", "rejected", "refused", "closed", "not_tried", "fault", "logged_out", "to_confirm", "drafts", "draft", "discarded", "not_made"];

/** How long an answer is waited for. */
const WAIT = 30_000;

/** What was answered; nothing, where no answer of the system came — also
 *  where something between it and the browser answered in its place. */
export async function ask(path: string, body: unknown, person?: string): Promise<unknown> {
  try {
    const answer = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json", ...(person === undefined ? {} : { "uniti-person": person }) },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(WAIT),
    });
    const said = await answer.json();
    return said?.frame || OUTCOMES.includes(said?.outcome) ? said : undefined;
  } catch {
    return undefined;
  }
}

/** With no link: the page a person begins at, which the system chooses. */
export async function page(place?: Place): Promise<Page | Answer> {
  const { link, ...part } = place ?? {};
  const answer = await ask("/api/page", { page: link, ...part });
  return (answer ?? { outcome: "no_answer" }) as Page | Answer;
}

/** `person`: whom the form was drawn for, so that it is never sent as
 *  another, who logged in meanwhile in this browser. */
export async function act(kind: string, call: Call, person?: string): Promise<Answer> {
  const answer = await ask(`/api/action/${kind}`, call, person);
  return (answer ?? { outcome: "no_answer" }) as Answer;
}

/** Asks where the person confirms an act: nothing is done by it. */
export async function toConfirm(kind: string, call: Call, person?: string): Promise<Answer> {
  const answer = await ask(`/api/confirm/${kind}`, call, person);
  return (answer ?? { outcome: "no_answer" }) as Answer;
}

/** Whether an answer says that no one is logged in here. */
export const nobody = (answer: Page | Answer): boolean => "code" in answer && answer.code === "not_recognised";

/** Ends the session of this browser, at once; false where it is not known. */
export async function logOut(): Promise<boolean> {
  const answer = (await ask("/login/out", {})) as { outcome?: string } | undefined;
  return answer?.outcome === "logged_out";
}
