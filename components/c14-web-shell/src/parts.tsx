/** The pieces every page is made of. */

import { createContext, useContext, useId, type ReactNode } from "react";
import { written } from "./link";
import type { Action, Card, Cell, Label, Link, Reference, Signal, Value } from "./page";

/** The language the page is read in. */
export const Language = createContext("en");

/** Words, and their language where it is not the reader's (D-281). */
export function Words({ of }: { of: Label }): ReactNode {
  if (of.language === undefined) return of.text;
  return (
    <span lang={of.language}>
      {of.text} <span className="other">({of.language})</span>
    </span>
  );
}

export function To({ link, children, className }: { link: Link; children: ReactNode; className?: string }) {
  return (
    <a href={written({ link })} className={className}>
      {children}
    </a>
  );
}

/** A button that opens a note beside it, by the keyboard as by the hand. */
function Opens({ className, label, note }: { className: string; label: ReactNode; note: ReactNode }) {
  const id = useId();
  return (
    <>
      <button type="button" className={className} popoverTarget={id}>
        {label}
      </button>
      <span id={id} popover="auto" className="note">
        {note}
      </span>
    </>
  );
}

/** A label, opening the card it stands for: the card's own words, whatever
 *  the view calls it (D-255). */
export function Term({ label, card }: { label: Label; card?: Card | undefined }) {
  if (!card || !tells(label, card)) return <Words of={label} />;
  return <Opens className="term" label={<Words of={label} />} note={<OfCard card={card} />} />;
}

/** Whether a card says more than the label shown already does. */
const tells = (label: Label, card: Card): boolean =>
  card.definition.text !== "" || card.label.text !== label.text;

function OfCard({ card }: { card: Card }) {
  return (
    <>
      <strong>
        <Words of={card.label} />
      </strong>
      <Words of={card.definition} />
    </>
  );
}

/** Why, in the shell's own words: a signal can always be opened (D-282). */
const WHY: Record<string, string> = {
  closed: "You are not among those who may see this. An administrator of the organisation can say who is.",
  not_computable: "The system does not guess: a value it cannot work out is said to be so, never shown as empty or 0.",
};

/** A locked signal: always drawn, whatever its code. */
export function Locked({ signal }: { signal: Signal }) {
  const note = (
    <>
      <strong>
        <Words of={signal.text} />
      </strong>
      {WHY[signal.code] ?? "This cannot be shown."}
    </>
  );
  return <Opens className={`signal ${signal.code}`} label={<Words of={signal.text} />} note={note} />;
}

/** Written with the marks of the reader's language, no digit lost. */
export function number(text: string, language: string): string {
  if (!/^-?\d+(\.\d+)?$/.test(text)) return text;
  const digits = Math.min(text.split(".")[1]?.length ?? 0, 100);
  const as = { minimumFractionDigits: digits, maximumFractionDigits: digits };
  return new Intl.NumberFormat(language, as).format(text as unknown as number);
}

/** A date, or an instant in the time zone it is written in: the
 *  organisation's, never the browser's. */
export function time(text: string, language: string): string {
  const local = text.replace(/(?:\.\d+)?(?:Z|[+-]\d\d:\d\d)$/, "");
  const at = new Date(local.includes("T") ? `${local}Z` : `${local}T00:00:00Z`);
  if (Number.isNaN(at.getTime())) return text;
  // Its seconds, where they say something.
  const timeStyle = at.getUTCSeconds() === 0 ? ("short" as const) : ("medium" as const);
  const clock = local.includes("T") ? { timeStyle } : {};
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", ...clock, timeZone: "UTC" }).format(at);
}

/** What stands for an entity with no title: its concept, and the beginning of
 *  its identifier. */
export function Unnamed({ concept, entity }: { concept: Label; entity: string }) {
  return (
    <>
      <Words of={concept} /> <span className="id">{entity.slice(0, 8)}</span>
    </>
  );
}

/** Another entity, by its title. */
export function Other({ of }: { of: Reference }) {
  const name = of.title ?? (of.entity === "" ? <Words of={of.concept} /> : <Unnamed {...of} />);
  return (
    <>
      {of.link ? <To link={of.link}>{name}</To> : of.signal && of.title === undefined ? <Words of={of.concept} /> : name}
      {of.signal && (
        <>
          {" "}
          <Locked signal={of.signal} />
        </>
      )}
    </>
  );
}

/** Said of what a later version of the system may send. */
const UNKNOWN = "This version of the shell cannot show this value.";

function One({ value: v }: { value: Value }): ReactNode {
  const language = useContext(Language);
  if (v.text !== undefined) return <span className="text">{v.text}</span>;
  if (v.number !== undefined) {
    return (
      <>
        {number(v.number, language)}
        {v.unit && (
          <>
            {" "}
            <Words of={v.unit.label} />
          </>
        )}
      </>
    );
  }
  if (v.yes_no !== undefined) return v.yes_no ? "Yes" : "No";
  const at = v.date ?? v.instant;
  if (at !== undefined) return <time dateTime={at}>{time(at, language)}</time>;
  if (v.choice) return <Words of={v.choice.label} />;
  if (v.reference) return <Other of={v.reference} />;
  return UNKNOWN;
}

/** One place of a page: never blank in silence (D-25). `link`: where its one
 *  value leads. */
export function Shown({ cell, link }: { cell: Cell; link?: Link | undefined }) {
  if (cell.signal) return <Locked signal={cell.signal} />;
  const values = cell.values ?? [];
  if (cell.empty) return <span className="none">None</span>;
  if (values.length === 0) return UNKNOWN;
  const [first] = values;
  if (first && values.length === 1) {
    const one = <One value={first} />;
    return link && !first.reference ? <To link={link}>{one}</To> : one;
  }
  return (
    <ul className="values">
      {values.map((v, n) => (
        <li key={n}>
          <One value={v} />
        </li>
      ))}
    </ul>
  );
}

/** Identity's own pages, by the name a page gives them. */
const OWN: Record<string, string> = { add_passkey: "/passkeys#add" };

/** `on`: the one part they act on, for whoever does not see it beside them. */
export function Actions({ of, on }: { of: Action[]; on?: Label }) {
  if (of.length === 0) return null;
  return (
    <ul className="actions" aria-label="What can be done">
      {of.map((a) => (
        <li key={a.name}>
          <a href={a.link ? written({ link: a.link }) : OWN[a.own ?? ""]} className="button">
            <Words of={a.label} />
            {on && (
              <span className="hide">
                : <Words of={on} />
              </span>
            )}
          </a>
          {a.card && tells(a.label, a.card) && (
            <Opens
              className="about"
              label={
                <>
                  ?
                  <span className="hide">
                    {" "}
                    About: <Words of={a.label} />
                  </span>
                </>
              }
              note={<OfCard card={a.card} />}
            />
          )}
        </li>
      ))}
    </ul>
  );
}
