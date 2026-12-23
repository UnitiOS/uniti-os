/** What a form holds, as the call of its kind of action (F-50). The shell
 *  judges nothing: what is sent, the write gate accepts or refuses. */

import type { Reason } from "./doors";
import type { Among, Form, Input } from "./page";

/** Of each input, the texts typed or chosen: one, or several where the part
 *  takes several. */
export type Filled = Record<string, string[]>;

export type Call = {
  request_key: string;
  reason?: string;
  entities: Record<string, { id?: string; given: Record<string, unknown> }[]>;
};

export const key = (i: Input): string => `${i.entity}.${i.given}`;

/** Of a list to choose from, what is chosen: where it must be one and there
 *  is only one, that one. */
export function chosen(among: Among | undefined, required: boolean, text: string | undefined): string {
  const [only] = among?.of ?? [];
  return text || (required && only && among?.of.length === 1 && !among.more ? only.entity : "");
}

/** The offset of the organisation's time zone, from a time it wrote. */
export function offset(instant: string): string {
  return /(?:Z|[+-]\d\d:\d\d)$/.exec(instant)?.[0] ?? "Z";
}

function value(i: Input, text: string, zone: string): unknown {
  switch (i.type) {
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
  for (const { name, on, among } of form.entities) {
    const id = on ?? chosen(among, true, filled[name]?.[0]);
    entities[name] = [id === "" ? { given: {} } : { id, given: {} }];
  }
  for (const i of form.groups.flatMap((g) => g.items)) {
    // A field left empty says nothing: it is not sent.
    const typed = filled[key(i)] ?? [];
    const said = i.among && !i.many ? [chosen(i.among, i.required, typed[0])] : typed;
    const texts = said.filter((t) => t.trim() !== "");
    const given = entities[i.entity]?.[0]?.given;
    if (texts.length === 0 || !given) continue;
    const values = texts.map((t) => value(i, t, zone));
    given[i.given] = i.many ? values : values[0];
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
