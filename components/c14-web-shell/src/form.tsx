/** The pattern *form*: one kind of action, filled and sent. What is typed is
 *  the only thing the shell keeps, and it is no testimony (D-252). */

import { useEffect, useId, useRef, useState } from "react";
import { call, key, offset, type Call, type Filled } from "./call";
import { act } from "./doors";
import { outcome, type Refused } from "./outcome";
import type { Form, Input, Label, Link } from "./page";
import { Other, Term, Words } from "./parts";

type Draft = {
  filled: Filled;
  reason: string;
  refused: Refused;
  /** Sent, and not known whether it was recorded: only the very same is sent
   *  again, under the same key, so that it is recorded once (D-97, F-32). */
  unknown?: { call: Call; words: string };
};

/** Forms left while what they sent was not known to be recorded, by their
 *  page: opened again, they are as they were, and never sent under a new key. */
const kept = new Map<string, Draft>();

export type Told = {
  /** Recorded: what to say, and the page that shows it, where one does. */
  done: (words: string, to?: Link) => void;
  /** Said of a form the person has left: `here`, where it waits for them. */
  late: (words: string, here?: string) => void;
};

export function FormPage({ of, title, now, here, done, late }: { of: Form; title: Label; now: string; here: string } & Told) {
  const [draft, setDraft] = useState<Draft>(() => kept.get(here) ?? { filled: {}, reason: "", refused: [] });
  const [sending, setSending] = useState(false);
  const { filled, reason, refused, unknown } = draft;
  const told = useRef<HTMLDivElement>(null);
  const left = useRef(false);
  const id = useId();

  useEffect(() => {
    left.current = false;
    return () => {
      left.current = true;
    };
  }, []);
  useEffect(() => {
    if (refused.length > 0 || unknown) told.current?.focus();
  }, [refused, unknown]);
  // Closing the browser's page now would lose what may have to be sent again.
  const open = sending || unknown !== undefined;
  useEffect(() => {
    if (!open) return;
    const ask = (e: BeforeUnloadEvent) => e.preventDefault();
    addEventListener("beforeunload", ask);
    return () => removeEventListener("beforeunload", ask);
  }, [open]);

  async function send(form: HTMLFormElement) {
    if (sending) return;
    const unread = unknown ? [] : halfTyped(form);
    if (unread.length > 0) {
      const words = { text: "This is not whole, so it cannot be read. Complete it, or empty it." };
      setDraft({ ...draft, refused: unread.map((at) => ({ at, words })) });
      return;
    }
    const sent = unknown?.call ?? call(of, filled, reason, offset(now), crypto.randomUUID());
    const waiting = { call: sent, words: "It was sent, and no answer has come yet. Sent again as it is, it will not be recorded twice." };
    kept.set(here, { ...draft, refused: [], unknown: waiting });
    setSending(true);
    const found = outcome(of, await act(of.action, sent), unknown !== undefined);
    if ("recorded" in found) {
      kept.delete(here);
      if (left.current) late(`${title.text}: ${found.recorded}`);
      else done(found.recorded, found.to);
      return;
    }
    const next: Draft =
      "unknown" in found
        ? { filled, reason, refused: [], unknown: { call: sent, words: found.unknown } }
        : { filled, reason, refused: found.refused };
    if (next.unknown || left.current) kept.set(here, next);
    else kept.delete(here);
    if (left.current) {
      late(`${title.text}: ${next.unknown ? "it is not known whether this was recorded." : "nothing was recorded."}`, here);
    } else {
      setSending(false);
      setDraft(next);
    }
  }

  const field = (k: string) => `${id}-${k}`;
  const inputs = of.groups.flatMap((g) => g.items);
  const label = (at: string) => inputs.find((i) => key(i) === at)?.label ?? { text: at };
  const faults = (i: Input) => refused.filter((r) => r.at === key(i)).map((r) => r.words);
  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void send(e.currentTarget);
      }}
    >
      <div ref={told} tabIndex={-1} role="alert" className="told">
        {refused.length > 0 && (
          <div className="refused">
            <h2>Nothing was recorded</h2>
            <ul>
              {refused.map((r, n) => (
                <li key={n}>
                  {r.at !== undefined && (
                    <a
                      href={`#${field(r.at)}`}
                      onClick={(e) => {
                        // A place in the page, and no page of its own.
                        e.preventDefault();
                        document.getElementById(field(r.at ?? ""))?.focus();
                      }}
                    >
                      <Words of={label(r.at)} />
                    </a>
                  )}
                  {r.at !== undefined && ": "}
                  <Words of={r.words} />
                </li>
              ))}
            </ul>
          </div>
        )}
        {unknown && (
          <div className="refused">
            <h2>It is not known whether this was recorded</h2>
            <p>{unknown.words}</p>
          </div>
        )}
      </div>
      {of.entities.map(
        (e) =>
          e.shown && (
            <p key={e.name} className="whom">
              <Words of={e.shown.concept} />: <Other of={e.shown} />
            </p>
          ),
      )}
      <fieldset disabled={open} className="whole">
        {of.groups.map((g) => (
          <fieldset key={g.name}>
            <legend>
              <Term label={g.label} card={g.card} />
            </legend>
            {g.items.map((i) => (
              <Asked
                key={key(i)}
                id={field(key(i))}
                of={i}
                texts={filled[key(i)] ?? [""]}
                faults={faults(i)}
                fill={(texts) => setDraft({ ...draft, filled: { ...filled, [key(i)]: texts } })}
              />
            ))}
          </fieldset>
        ))}
        <div className="asked">
          <label htmlFor={`${id}-reason`}>
            Reason <Need required={of.reason_required} />
          </label>
          <p id={`${id}-reason-help`}>Kept with what is recorded, for whoever asks why.</p>
          <textarea
            id={`${id}-reason`}
            rows={2}
            value={reason}
            aria-required={of.reason_required}
            aria-describedby={`${id}-reason-help`}
            onChange={(e) => setDraft({ ...draft, reason: e.target.value })}
          />
        </div>
      </fieldset>
      <div className="send">
        <button type="submit" className="button main" aria-disabled={sending}>
          {sending ? "Sending…" : unknown ? "Send again" : "Record"}
        </button>
        <a
          href="#"
          className="button"
          onClick={(e) => {
            // Back to where the form was opened from; opened by itself, to
            // the first page.
            if (history.length > 1) {
              e.preventDefault();
              history.back();
            }
          }}
        >
          Cancel
        </a>
      </div>
    </form>
  );
}

/** The inputs that hold something the browser cannot read, as half a date:
 *  it tells them as empty, which would leave them out in silence. */
function halfTyped(form: HTMLFormElement): string[] {
  const all = [...form.elements].filter((e) => e instanceof HTMLInputElement);
  return [...new Set(all.filter((e) => e.validity.badInput).map((e) => e.name))];
}

function Need({ required }: { required: boolean }) {
  return <span className="need">{required ? "(required)" : "(optional)"}</span>;
}

type AskedOf = {
  id: string;
  of: Input;
  texts: string[];
  faults: Label[];
  fill: (texts: string[]) => void;
};

/** One field, with its help from the card and what was refused of it. */
function Asked({ id, of, texts, faults, fill }: AskedOf) {
  const help = of.card?.definition;
  const about = [help && `${id}-help`, faults.length > 0 && `${id}-fault`].filter(Boolean).join(" ");
  const set = (n: number, text: string) => fill(texts.map((t, m) => (m === n ? text : t)));
  const asks = (
    <>
      <Words of={of.label} /> <Need required={of.required} />
    </>
  );
  return (
    <div className="asked">
      {of.type === "reference" ? <p className="label">{asks}</p> : <label htmlFor={id}>{asks}</label>}
      {((of.units ?? []).length > 0 || of.first.length > 0) && (
        <p className="none">Its unit, or a value proposed for it, cannot be shown by this version of the shell.</p>
      )}
      {help && (
        <p id={`${id}-help`}>
          <Words of={help} />
        </p>
      )}
      {faults.length > 0 && (
        <p id={`${id}-fault`} className="fault">
          {faults.map((f, n) => (
            <span key={n}>
              <Words of={f} />{" "}
            </span>
          ))}
        </p>
      )}
      {texts.map((text, n) => (
        <div key={n} className="one">
          <Typed
            of={of}
            text={text}
            set={(t) => set(n, t)}
            id={n === 0 ? id : `${id}-${n}`}
            said={{
              "aria-describedby": about || undefined,
              "aria-invalid": faults.length > 0 || undefined,
              "aria-required": of.required || undefined,
              "aria-label": n === 0 ? undefined : `${of.label.text}, ${n + 1}`,
            }}
          />
          {n > 0 && (
            <button type="button" className="button" onClick={() => fill(texts.filter((_, m) => m !== n))}>
              Remove<span className="hide"> number {n + 1}</span>
            </button>
          )}
        </div>
      ))}
      {of.many && of.type !== "reference" && (
        <button type="button" className="button" onClick={() => fill([...texts, ""])}>
          Add another
          <span className="hide">
            {" "}
            <Words of={of.label} />
          </span>
        </button>
      )}
    </div>
  );
}

type Said = {
  "aria-describedby": string | undefined;
  "aria-invalid": true | undefined;
  "aria-required": true | undefined;
  "aria-label": string | undefined;
};

/** An input for each type of value (D-282, point 2). */
function Typed({ of, id, text, set, said }: { of: Input; id: string; text: string; set: (t: string) => void; said: Said }) {
  const common = { id, name: key(of), value: text, ...said };
  switch (of.type) {
    case "yes_no":
    case "choice": {
      const choices =
        of.type === "yes_no"
          ? [
              { address: "yes", label: { text: "Yes" } as Label },
              { address: "no", label: { text: "No" } as Label },
            ]
          : (of.choices ?? []);
      return (
        <select {...common} onChange={(e) => set(e.target.value)}>
          <option value="">Not given</option>
          {choices.map((c) => (
            <option key={c.address} value={c.address} lang={c.label.language}>
              {c.label.language === undefined ? c.label.text : `${c.label.text} (${c.label.language})`}
            </option>
          ))}
        </select>
      );
    }
    case "date":
      return <input {...common} type="date" onChange={(e) => set(e.target.value)} />;
    case "instant":
      return <input {...common} type="datetime-local" onChange={(e) => set(e.target.value)} />;
    case "number":
      return <input {...common} type="text" inputMode="decimal" autoComplete="off" onChange={(e) => set(e.target.value)} />;
    case "reference":
      // Found by search, which comes with who logs in (slice 3).
      return (
        <p id={id} tabIndex={-1} className="none">
          This cannot be chosen here yet.
        </p>
      );
    default:
      return <input {...common} type="text" autoComplete="off" onChange={(e) => set(e.target.value)} />;
  }
}
