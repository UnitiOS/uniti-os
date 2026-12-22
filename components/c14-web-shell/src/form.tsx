/** The pattern *form*: one kind of action, filled and sent. What is typed is
 *  the only thing the shell keeps, and it is no testimony (D-252). */

import { useEffect, useId, useRef, useState } from "react";
import { call, key, marked, offset, type Call, type Filled } from "./call";
import { act, type Answer } from "./doors";
import type { Form, Input, Label, Link } from "./page";
import { Other, Term, Words } from "./parts";

type Refused = { at?: Input; words: Label }[];

/** `done`: recorded, and the page that shows it, where one does. */
export function FormPage({ of, now, done }: { of: Form; now: string; done: (to?: Link) => void }) {
  const [filled, fill] = useState<Filled>({});
  const [reason, setReason] = useState("");
  const [refused, setRefused] = useState<Refused>([]);
  const [sending, setSending] = useState(false);
  // Sent, and not known whether it was recorded: only the very same is sent
  // again, under the same key, so that it is recorded once (D-97, F-32).
  const [unknown, setUnknown] = useState<Call>();
  const told = useRef<HTMLDivElement>(null);
  const id = useId();
  const zone = offset(now);

  useEffect(() => {
    if (refused.length > 0 || unknown) told.current?.focus();
  }, [refused, unknown]);

  async function send() {
    if (sending) return;
    setSending(true);
    const sent = unknown ?? call(of, filled, reason, zone, crypto.randomUUID());
    const answer = await act(of.action, sent);
    setSending(false);
    if (answer.outcome === "recorded" || answer.outcome === "first_result") {
      done(answer.outcome === "recorded" ? shows(of, answer.new) : acted(of));
    } else if (lost(answer) || (unknown && answer.outcome === "fault")) {
      setRefused([]);
      setUnknown(sent);
    } else {
      setUnknown(undefined);
      setRefused(why(of, answer));
    }
  }

  const field = (i: Input) => `${id}-${key(i)}`;
  const faults = (i: Input) => refused.filter((r) => r.at === i).map((r) => r.words);
  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void send();
      }}
    >
      <div ref={told} tabIndex={-1} role="alert" className="told">
        {refused.length > 0 && (
          <div className="refused">
            <h2>Nothing was recorded</h2>
            <ul>
              {refused.map((r, n) => (
                <li key={n}>
                  {r.at && (
                    <a
                      href={`#${field(r.at)}`}
                      onClick={(e) => {
                        // A place in the page, and no page of its own.
                        e.preventDefault();
                        document.getElementById(r.at ? field(r.at) : "")?.focus();
                      }}
                    >
                      <Words of={r.at.label} />
                    </a>
                  )}
                  {r.at && ": "}
                  <Words of={r.words} />
                </li>
              ))}
            </ul>
          </div>
        )}
        {unknown && (
          <div className="refused">
            <h2>It is not known whether this was recorded</h2>
            <p>Wait a little, then send it again as it is: it will not be recorded twice.</p>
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
      <fieldset disabled={unknown !== undefined} className="whole">
        {of.groups.map((g) => (
          <fieldset key={g.name}>
            <legend>
              <Term label={g.label} card={g.card} />
            </legend>
            {g.items.map((i) => (
              <Asked
                key={key(i)}
                id={field(i)}
                of={i}
                texts={filled[key(i)] ?? [""]}
                faults={faults(i)}
                fill={(texts) => fill({ ...filled, [key(i)]: texts })}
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
            onChange={(e) => setReason(e.target.value)}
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

/** Whether it may have been recorded all the same. A fault told as
 *  `system_error` recorded nothing — of what was sent that time. */
const lost = (answer: Answer): boolean =>
  answer.outcome === "no_answer" || (answer.outcome === "fault" && answer.code !== "system_error");

function why(of: Form, answer: Answer): Refused {
  if (answer.outcome === "rejected") {
    return answer.reasons.map((r) => {
      const at = marked(of, r);
      const words = r.message ?? { text: `Refused by the rule ${r.name}.` };
      return at ? { at, words } : { words };
    });
  }
  if (answer.outcome === "fault") {
    const request = answer.request === undefined ? "" : ` For whoever runs the system: request ${answer.request}.`;
    return [{ words: { text: `Something in the system failed. It may be sent again.${request}` } }];
  }
  const message = "message" in answer ? answer.message : undefined;
  return [{ words: message ?? { text: "The system refused this." } }];
}

/** Where what was recorded is seen: the one new entity, or the one acted on. */
function shows(of: Form, made: { entity: string; id: string }[]): Link | undefined {
  const [one] = made;
  if (!one || made.length > 1) return acted(of);
  const model = of.groups.find((g) => g.items.some((i) => i.entity === one.entity))?.card?.address;
  return model === undefined ? undefined : { model, on: one.id };
}

function acted(of: Form): Link | undefined {
  const one = of.entities.find((e) => e.on !== undefined);
  const model = of.groups.find((g) => g.items.some((i) => i.entity === one?.name))?.card?.address;
  return one?.on === undefined || model === undefined ? undefined : { model, on: one.on };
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
  return (
    <div className="asked">
      <label htmlFor={id}>
        <Words of={of.label} /> <Need required={of.required} />
      </label>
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
          Add another<span className="hide"> {of.label.text}</span>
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
  const common = { id, value: text, ...said };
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
              {c.label.text}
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
