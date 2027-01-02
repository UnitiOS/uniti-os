/** What a form holds, as the call of its kind of action (F-50). The shell
 *  judges nothing: what is sent, the write gate accepts or refuses. */

import type { Reason } from "./doors";
import type { Form, Input, Value } from "./page";

/** Of each input, the texts typed or chosen: one, or several where the part
 *  takes several. */
export type Filled = Record<string, string[]>;

export type Call = {
  request_key: string;
  reason?: string;
  entities: Record<string, { id?: string; given: Record<string, unknown> }[]>;
};

export const key = (i: Input): string => `${i.entity}.${i.given}`;

/** What stands in a field before anything is typed: the entities the page
 *  proposes for it (D-255). */
export function proposed(first: Value[] | undefined): string[] {
  return (first ?? []).flatMap((v) => (v.reference ? [v.reference.entity] : []));
}

/** The offset of the organisation's time zone, from a time it wrote. */
export function offset(instant: string): string {
  return /(?:Z|[+-]\d\d:\d\d)$/.exec(instant)?.[0] ?? "Z";
}

/** A number typed with its unit: what is typed, and the unit after it. The
 *  first of the units stands until another is chosen. */
export function measured(i: Input, text: string): { number: string; unit: string } {
  const units = (i.units ?? []).map((u) => u.address);
  const unit = units.find((u) => text.endsWith(` ${u}`));
  return unit === undefined
    ? { number: text, unit: units[0] ?? "" }
    : { number: text.slice(0, -unit.length - 1), unit };
}

function value(i: Input, text: string, zone: string): unknown {
  switch (i.type) {
    case "number": {
      const { number, unit } = measured(i, text);
      return unit === "" ? { number } : { number: number.trim(), unit: { [unit]: "1" } };
    }
    case "yes_no":
      return { yes_no: text === "yes" };
    case "instant":
      // The browser gives minutes, in the time the page is read in.
      return { instant: `${text.length === 16 ? `${text}:00` : text}${zone}` };
    case "reference":
      return { entity: text };
    default:
      return { [i.type]: text };
  }
}

export function call(form: Form, filled: Filled, reason: string, zone: string, request_key: string): Call {
  const entities: Call["entities"] = {};
  for (const { name, on, first } of form.entities) {
    const id = on ?? (filled[name] ?? proposed(first))[0] ?? "";
    entities[name] = [id === "" ? { given: {} } : { id, given: {} }];
  }
  for (const i of form.groups.flatMap((g) => g.items)) {
    // A field left empty says nothing: it is not sent.
    const texts = (filled[key(i)] ?? proposed(i.first)).filter((t) => (i.type === "number" ? measured(i, t).number : t).trim() !== "");
    const given = entities[i.entity]?.[0]?.given;
    if (texts.length === 0 || !given) continue;
    const values = texts.map((t) => value(i, t, zone));
    const said = i.many ? values : values[0];
    given[i.given] = i.names ? { property: i.name, value: said } : said;
  }
  return reason.trim() === "" ? { request_key, entities } : { request_key, reason, entities };
}

/** The input a refusal is about, where it names one (D-279): by its name in
 *  the call, or by the address of its property. */
export function marked(form: Form, reason: Reason): Input | undefined {
  const { part, entity } = reason;
  if (!part) return undefined;
  const inputs = form.groups.flatMap((g) => g.items);
  const about = (i: Input): boolean => {
    if (typeof entity === "string") return form.entities.some((e) => e.name === i.entity && e.on === entity);
    return entity && "new" in entity ? entity.new === i.entity : true;
  };
  const named = inputs.filter(about).filter((i) => i.given === part.name || i.name === part.address);
  // Named twice, it could be either: then none is marked.
  return named.length === 1 ? named[0] : undefined;
}
