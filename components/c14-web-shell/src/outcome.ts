/** What an answer to a form says, in words (F-50). Two things are never
 *  mistaken: what may be recorded is never told as not recorded, and what is
 *  recorded never looks as if it failed. */

import { key, marked } from "./call";
import type { Answer, Told, Warning } from "./doors";
import type { Form, Label, Link } from "./page";

/** Of what was refused, the input it marks, by its key, and why. */
export type Refused = { at?: string; words: Label; login?: true }[];

export type Outcome =
  | { recorded: string; to?: Link | undefined }
  | { refused: Refused }
  /** It may be recorded: only the very same is sent again. */
  | { unknown: string; login?: true };

const WAIT = "Wait a little, then send it again as it is: it will not be recorded twice.";
const NOBODY = "You are no longer logged in here, or someone else is. Log in as yourself, in a new tab, then come back and send this again: it is still here.";
const PERSON = "The system has stopped recording, and whoever runs it must look at it first.";

/** `resent`: what was sent may be recorded already, from the time before. */
export function outcome(of: Form, answer: Answer, resent: boolean): Outcome {
  switch (answer.outcome) {
    case "recorded": {
      const words = ["Recorded.", ...(answer.warnings ?? []).map((w) => warned(of, w))];
      return { recorded: words.join(" "), to: made(of, answer.new) };
    }
    case "first_result":
      return { recorded: "Recorded.", to: acted(of) };
    case "no_answer":
      // Only a link was asked for: nothing can have been recorded.
      return of.confirm ? { refused: [{ words: { text: "The system did not answer. Nothing was done: try again." } }] } : { unknown: WAIT };
    case "fault": {
      const person = answer.again === "person_needed";
      const request = answer.request === undefined ? "" : ` For whoever runs the system: request ${answer.request}.`;
      if (resent || answer.code === "recording_unknown") {
        return { unknown: (person ? `${PERSON} Then send it again as it is: it will not be recorded twice.` : WAIT) + request };
      }
      return { refused: [{ words: { text: (person ? PERSON : "Something in the system failed. It may be sent again.") + request } }] };
    }
    case "rejected": {
      const refused: Refused = answer.reasons.map((r) => {
        const at = marked(of, r);
        const words = r.message ?? { text: `Refused by the rule ${r.name}.` };
        return at ? { at: key(at), words } : { words };
      });
      // One rule may refuse for several things at once, in the same words.
      const once = refused.filter((r, n) => n === refused.findIndex((o) => o.at === r.at && o.words.text === r.words.text));
      return { refused: [...once, ...(answer.warnings ?? []).map((w) => ({ words: { text: warned(of, w) } }))] };
    }
    case "to_confirm":
      return { refused: [{ words: { text: "Nothing was recorded: it awaits your confirmation." } }] };
    // Not judged at all this time: what was sent before may be recorded.
    default:
      if (answer.code === "not_recognised") {
        return resent ? { unknown: NOBODY, login: true } : { refused: [{ words: { text: NOBODY }, login: true }] };
      }
      if (resent) return { unknown: `${WAIT}${answer.message ? ` ${answer.message.text}.` : ""}` };
      return { refused: [{ words: answer.message ?? { text: `The system refused this (${answer.code}).` } }] };
  }
}

function warned(of: Form, w: Warning): string {
  const inputs = of.groups.flatMap((g) => g.items);
  const { address, name } = w.part ?? {};
  const part = inputs.find((i) => i.name === address)?.label.text ?? address ?? name ?? "";
  const what = part === "" ? "" : `: ${part}`;
  const where = whom(w.entity);
  switch (w.code) {
    case "old_gap":
      return `Something required was missing before, and still is${what}${where}.`;
    case "old_violation":
      return `A rule was not met before, and still is not: ${w.constraint ?? "not named"}${where}.`;
    case "correction_retracted":
      return `A correction was taken back, and no value is left there${what}${where}.`;
    default:
      return `Warning: ${w.code}${what}${where}.`;
  }
}

function whom(entity: Told | undefined): string {
  if (entity === undefined) return "";
  return typeof entity === "string" ? ` (${entity.slice(0, 8)})` : " (closed to you)";
}

/** Where what was recorded is seen: the one new entity, or the one acted on. */
function made(of: Form, all: { entity: string; id: string }[]): Link | undefined {
  const [one] = all;
  return one && all.length === 1 ? page(of, one.entity, one.id) : acted(of);
}

function acted(of: Form): Link | undefined {
  const one = of.entities.find((e) => e.on !== undefined);
  return one?.shown?.link ?? (one?.on === undefined ? undefined : page(of, one.name, one.on));
}

function page(of: Form, entity: string, on: string): Link | undefined {
  const model = of.groups.find((g) => g.items.some((i) => i.entity === entity))?.card?.address;
  return model === undefined ? undefined : { model, on };
}
