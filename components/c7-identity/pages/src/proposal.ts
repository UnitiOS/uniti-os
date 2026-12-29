/** What a proposal would record, on the confirmation page: every fact of it,
 *  and what it takes the place of, as the system read it for the person. */

export type Words = { text: string; language?: string };

export type Named = {
  concept: Words;
  name?: string;
  id: string;
  /** The name is only what it calls itself; and where it comes from, where
   *  that is open to the reader. */
  claims?: { from?: string };
};

/** An object of one kind. */
export type Value = {
  text?: string;
  language?: string;
  number?: string;
  unit?: string;
  yes_no?: boolean;
  date?: string;
  instant?: string;
  choice?: Words;
  entity?: Named;
  /** One this same action would make. */
  new?: Named;
};

export type Change = {
  label: Words;
  how: "given" | "replaced" | "ended" | "corrected" | "retracted";
  value?: Value;
  was?: Value;
  from?: string;
  /** What holds now once it is recorded, where that is not what is proposed. */
  leaves?: { what: "another" | "nothing" | "not_this" | "still"; value?: Value };
};

export type Proposal = {
  agent: Named;
  proposed: string;
  name?: string;
  reason?: string;
  touches: { of: Named; new: boolean; changes: Change[] }[];
};

/** Words, marked with their language where it is not the page's. */
export function say(at: HTMLElement, of: Words | undefined): void {
  at.textContent = of?.text ?? "";
  if (of?.language) at.lang = of.language;
  else at.removeAttribute("lang");
}

const made = (tag: string, text = "", name = ""): HTMLElement => {
  const it = document.createElement(tag);
  it.textContent = text;
  if (name) it.className = name;
  return it;
};

/** A date, or an instant in the time zone it is written in: the
 *  organisation's, never the browser's. */
export function time(text: string): string {
  const local = text.replace(/(?:\.\d+)?(?:Z|[+-]\d\d:\d\d)$/, "");
  const at = new Date(local.includes("T") ? `${local}Z` : `${local}T00:00:00Z`);
  if (Number.isNaN(at.getTime())) return text;
  const clock = local.includes("T") ? { timeStyle: "short" as const } : {};
  return new Intl.DateTimeFormat("en-GB", { dateStyle: "long", ...clock, timeZone: "UTC" }).format(at);
}

/** No digit lost, and none added. */
export function number(text: string): string {
  if (!/^-?\d+(\.\d+)?$/.test(text)) return text;
  const digits = text.split(".")[1]?.length ?? 0;
  if (digits > 100) return text;
  const as = { minimumFractionDigits: digits, maximumFractionDigits: digits };
  return new Intl.NumberFormat("en-GB", as).format(text as unknown as number);
}

/** What an agent, or a client, is told by: where it comes from, and last the
 *  name it gave itself, apart from the page's own words. */
function claimed(of: Named): (string | HTMLElement)[] {
  const from = of.claims?.from === undefined ? "" : ` from ${of.claims.from}`;
  return of.name ? [`${from}, which calls itself `, made("bdi", of.name)] : [from];
}

/** `id`: which one it is, since two may have one name. */
function named(of: Named, before = ""): HTMLElement {
  const it = made("span");
  const concept = made("span");
  say(concept, of.concept);
  if (of.claims) it.append(before, concept, ...claimed(of));
  else if (of.name) it.append(`${before}${of.name} (`, concept, ")");
  else it.append(before, concept);
  it.append(made("span", of.id, "soft which"));
  return it;
}

function value(of: Value): HTMLElement {
  if (of.entity) return named(of.entity);
  if (of.new) return named(of.new, "the new ");
  const it = made("span");
  if (of.choice) say(it, of.choice);
  else if (of.text !== undefined) say(it, of.language ? { text: of.text, language: of.language } : { text: of.text });
  else if (of.number !== undefined) it.textContent = of.unit ? `${number(of.number)} ${of.unit}` : number(of.number);
  else if (of.yes_no !== undefined) it.textContent = of.yes_no ? "Yes" : "No";
  else it.textContent = time(of.date ?? of.instant ?? "");
  return it;
}

/** What becomes of one property, in words: what stands there now is never
 *  left out where it goes. */
function change(of: Change): HTMLElement {
  const dd = made("dd");
  const line = (words: string, what?: Value): void => {
    const p = made("p", words, "soft");
    if (what) p.append(value(what));
    dd.append(p);
  };
  if (of.value) dd.append(value(of.value));
  if (of.how === "replaced") line(of.was ? "In place of " : "In place of what stands there now", of.was);
  if (of.how === "corrected") line(of.was ? "Corrects " : "Corrects what stands there now", of.was);
  if (of.how === "ended") line(of.was ? "Ends: " : "Ends what stands there now", of.was);
  if (of.how === "retracted") line(of.was ? "Taken back, as if never said: " : "Takes back what stands there now", of.was);
  const repairs = of.how === "corrected" || of.how === "retracted";
  if (of.from) line(`${repairs ? "Said from" : "From"} ${time(of.from)}`);
  const { what, value: other } = of.leaves ?? {};
  if (what === "another") line(other ? "What holds now, after this: " : "What holds now, after this, can no longer be read.", other);
  if (what === "nothing") line("After this, no value holds there now.");
  if (what === "not_this") line("This does not hold now.");
  if (what === "still") line("This still holds now, after this.");
  return dd;
}

/** Each entity it touches, under its name. */
export function touches(of: Proposal): HTMLElement[] {
  return of.touches.map((t) => {
    const it = made("section");
    const h2 = made("h2");
    h2.append(named(t.of, t.new ? "New: " : ""));
    const dl = made("dl");
    for (const c of t.changes) {
      const dt = made("dt");
      say(dt, c.label);
      dl.append(dt, change(c));
    }
    it.append(h2, dl);
    return it;
  });
}
