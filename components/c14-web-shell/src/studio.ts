/** What the Studio asks of the drafts (F-101): every draft, one, and one step
 *  of it. Nothing of a draft is kept here: each answer is the whole of it. */

import { ask } from "./doors";

export type Kind = "text" | "number" | "money" | "date" | "yes_no" | "choice" | "reference";

export type Value = {
  name: string;
  label: string;
  means?: string;
  is: Kind;
  choices?: string[];
  to?: string;
  required: boolean;
  personal: boolean;
  installed: boolean;
};

export type Thing = { name: string; label: string; means?: string; title?: string; installed: boolean; values: Value[] };

export type Head = { module: string; label: string; changed: boolean; installed?: string };

export type Draft = Head & { things: Thing[] };

export type Other = { address: string; label: string };

/** A draft, what it lacks before it can be installed, and what its values may
 *  point to outside it. */
export type Whole = { outcome: "draft"; draft: Draft; lacks: string[]; others: Other[] };

export type Step =
  | { do: "begin"; label: string }
  | { do: "discard"; module: string }
  | { do: "add_thing"; module: string; label: string; means?: string }
  | { do: "say_thing"; module: string; thing: string; label: string; means?: string }
  | { do: "remove_thing"; module: string; thing: string }
  | {
      do: "add_value";
      module: string;
      thing: string;
      label: string;
      means?: string;
      is: Kind;
      choices?: string[];
      to?: string;
      required: boolean;
      personal: boolean;
    }
  | { do: "say_value"; module: string; value: string; label: string; means?: string }
  | { do: "add_choice"; module: string; value: string; choice: string }
  | { do: "remove_value"; module: string; value: string };

/** A sentence, in place of what was asked for. */
export type Not = { outcome: "not"; why: string };

type Said = { outcome?: string; why?: string; code?: string; message?: { text: string } } | undefined;

const LOST: Not = { outcome: "not", why: "The system did not answer. Look whether it was changed, then try again." };

function not(said: Said): Not {
  if (!said) return LOST;
  if (said.code === "not_recognised") return { outcome: "not", why: "You are no longer logged in. Open this page again to log in." };
  return { outcome: "not", why: said.why ?? said.message?.text ?? LOST.why };
}

export async function drafts(): Promise<{ outcome: "drafts"; of: Head[] } | Not> {
  const said = (await ask("/api/drafts", {})) as Said;
  return said?.outcome === "drafts" ? (said as { outcome: "drafts"; of: Head[] }) : not(said);
}

export async function draft(module: string): Promise<Whole | Not> {
  const said = (await ask("/api/drafts/open", { module })) as Said;
  return said?.outcome === "draft" ? (said as Whole) : not(said);
}

export async function step(of: Step): Promise<Whole | { outcome: "discarded" } | Not> {
  const said = (await ask("/api/drafts/step", of)) as Said;
  if (said?.outcome === "draft") return said as Whole;
  return said?.outcome === "discarded" ? { outcome: "discarded" } : not(said);
}

/** The address of the Studio, or of one draft in it. */
export const studio = (module?: string): string => (module === undefined ? "#studio" : `#studio=${module}`);

/** Whether an address is the Studio's: the draft it names, or "". */
export function inStudio(hash: string): string | undefined {
  return new URLSearchParams(hash.replace(/^#/, "")).get("studio") ?? undefined;
}
