/** The forms being filled or sent, by the page each is on: **the one place
 *  that knows what became of what was sent**, whatever page is shown when the
 *  answer comes. In memory only, and never testimony (D-252). */

import type { Call, Filled } from "./call";
import { act, toConfirm } from "./doors";
import { read, written } from "./link";
import { outcome, type Refused } from "./outcome";
import type { Form, Link } from "./page";

export type Draft = {
  filled: Filled;
  reason: string;
  refused: Refused;
  /** Sent, and not known to be recorded: only the very same is sent again,
   *  under the same key, so that it is recorded once (D-97, F-32). */
  sent?: { call: Call; title: string; sending: boolean; words: string; login?: true | undefined };
  /** Refused after the person had left: it waits until they open it. */
  away?: { title: string };
};

export const EMPTY: Draft = { filled: {}, reason: "", refused: [] };

type Drafts = ReadonlyMap<string, Draft>;
let drafts: Drafts = new Map();
/** The person logged in, by their entity. */
let person: string | undefined;
const watching = new Set<() => void>();

export const all = (): Drafts => drafts;

export function watch(changed: () => void): () => void {
  watching.add(changed);
  return () => watching.delete(changed);
}

/** Who the page is of; what another filled is not theirs, and goes. */
export function of(who: string): void {
  if (person !== undefined && person !== who && drafts.size > 0) {
    drafts = new Map();
    watching.forEach((changed) => changed());
  }
  person = who;
}

/** Keeps a form as it is now; with none, forgets it. */
export function keep(here: string, draft?: Draft): void {
  const next = new Map(drafts);
  if (draft) next.set(here, draft);
  else next.delete(here);
  drafts = next;
  watching.forEach((changed) => changed());
}

/** The form's page is drawn: what waited for the person has reached them. */
export function opened(here: string): void {
  const { away, ...draft } = drafts.get(here) ?? EMPTY;
  if (away) keep(here, draft);
}

/** The form's page is gone: what was typed and not sent goes with it. */
export function closed(here: string): void {
  const draft = drafts.get(here);
  if (draft && !draft.sent && !draft.away) keep(here);
}

/** What the person is told on other pages, until each is settled. */
export function waiting(of: Drafts, here?: string): { words: string; form: string }[] {
  return [...of].flatMap(([form, { sent, away }]) => {
    if (form === here) return [];
    if (sent?.sending) return [{ words: `${sent.title}: being sent.`, form }];
    if (sent) return [{ words: `${sent.title}: it is not known whether this was recorded.`, form }];
    return away ? [{ words: `${away.title}: nothing was recorded.`, form }] : [];
  });
}

/** Recorded: what to say, and the page that shows it, where one does; or that
 *  the person has gone on to another page, and stays there. */
export type Done = (words: string, to: Link | undefined, left: boolean) => void;

export async function send(here: string, title: string, form: Form, call: Call, done: Done): Promise<void> {
  const draft = drafts.get(here) ?? EMPTY;
  if (draft.sent?.sending) return;
  const again = draft.sent !== undefined;
  const sender = person;
  keep(here, { ...draft, refused: [], sent: { call, title, sending: true, words: "" } });
  const answer = await (form.confirm ? toConfirm : act)(form.action, call, sender);
  // Someone else has come in meanwhile: nothing of it is theirs to see.
  if (sender !== person) return;
  if (answer.outcome === "to_confirm") {
    // A place of the system that gave this page, and no other.
    keep(here);
    const to = answer.link;
    if (to.startsWith("/confirm#")) setTimeout(() => location.assign(to));
    return;
  }
  const found = outcome(form, answer, again);
  // The address says where the person is; the page drawn follows it later.
  const now = read(location.hash)?.link;
  const left = now === undefined || place(now) !== here;
  if ("recorded" in found) {
    keep(here);
    done(left ? `${title}: ${found.recorded}` : found.recorded, found.to, left);
  } else if ("unknown" in found) {
    keep(here, { ...draft, refused: [], sent: { call, title, sending: false, words: found.unknown, login: found.login } });
  } else {
    const { sent: _, ...rest } = draft;
    keep(here, { ...rest, refused: found.refused, ...(left ? { away: { title } } : {}) });
  }
}

/** The page of a form, by which it is kept. */
export const place = (page: Link): string => written({ link: page });
