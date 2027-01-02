/** The pattern *form*: one kind of action, filled and sent. What is typed is
 *  the only thing the shell keeps, and it is no testimony (D-252). */

import { useContext, useEffect, useId, useRef, useState, useSyncExternalStore } from "react";
import { call, key, measured, offset, proposed } from "./call";
import { all, closed, EMPTY, keep, opened, send, watch, type Done, type Draft } from "./drafts";
import { page as ask } from "./doors";
import type { Among, Card, Form, Input, Label, Reference } from "./page";
import { Language, number, Other, Term, Words } from "./parts";

export function FormPage({ of, title, now, here, done }: { of: Form; title: Label; now: string; here: string; done: Done }) {
  const draft = useSyncExternalStore(watch, all, all).get(here) ?? EMPTY;
  const { filled, reason, refused, sent } = draft;
  const setDraft = (next: Draft) => keep(here, next);
  const told = useRef<HTMLDivElement>(null);
  const id = useId();

  useEffect(() => {
    opened(here);
    return () => closed(here);
  }, [here]);
  const unknown = sent && !sent.sending ? sent.words : undefined;
  useEffect(() => {
    if (refused.length > 0 || unknown) told.current?.focus();
  }, [refused, unknown]);

  function submit(form: HTMLFormElement) {
    const unread = sent ? [] : halfTyped(form);
    if (unread.length > 0) {
      const words = { text: "This is not whole, so it cannot be read. Complete it, or empty it." };
      setDraft({ ...draft, refused: unread.map((at) => ({ at, words })) });
      return;
    }
    const what = sent?.call ?? call(of, filled, reason, offset(now), crypto.randomUUID());
    void send(here, title.text, of, what, done);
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
        submit(e.currentTarget);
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
                  {r.login && <LogIn />}
                </li>
              ))}
            </ul>
          </div>
        )}
        {unknown && (
          <div className="refused">
            <h2>It is not known whether this was recorded</h2>
            <p>
              {unknown}
              {sent?.login && <LogIn />}
            </p>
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
      <fieldset disabled={sent !== undefined} className="whole">
        {of.entities.map(
          (e) =>
            e.among && (
              <div key={e.name} className="asked">
                <label htmlFor={field(e.name)}>
                  {e.concept ? <Words of={e.concept.label} /> : e.name} <Need required={true} />
                </label>
                {e.concept && (
                  <p id={`${field(e.name)}-help`}>
                    <Words of={e.concept.definition} />
                  </p>
                )}
                <Choose
                  among={e.among}
                  concept={e.concept}
                  text={(filled[e.name] ?? proposed(e.first))[0]}
                  set={(t) => setDraft({ ...draft, filled: { ...filled, [e.name]: [t] } })}
                  said={{ id: field(e.name), name: e.name, "aria-required": true, "aria-describedby": e.concept && `${field(e.name)}-help` }}
                />
              </div>
            ),
        )}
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
                texts={filled[key(i)] ?? started(i)}
                faults={faults(i)}
                fill={(texts) => setDraft({ ...draft, filled: { ...filled, [key(i)]: texts } })}
              />
            ))}
          </fieldset>
        ))}
        {of.confirm && <p>You confirm this on the next page, with your passkey. Nothing is recorded before that.</p>}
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
        <button type="submit" className="button main" aria-disabled={sent?.sending}>
          {sent?.sending ? "Sending…" : unknown ? "Send again" : of.confirm ? "Go on, to confirm" : "Record"}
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

/** In a tab of its own, so that what is typed here stays. */
function LogIn() {
  return (
    <>
      {" "}
      <a href="/login" target="_blank" rel="noopener">
        Log in, in a new tab
      </a>
    </>
  );
}

/** One field, with its help from the card and what was refused of it. */
export function Asked({ id, of, texts, faults, fill }: AskedOf) {
  // One that only says the name again helps nobody.
  const help = of.card?.definition.text === of.label.text ? undefined : of.card?.definition;
  const about = [help && `${id}-help`, faults.length > 0 && `${id}-fault`].filter(Boolean).join(" ");
  const set = (n: number, text: string) => fill(texts.map((t, m) => (m === n ? text : t)));
  const asks = (
    <>
      <Words of={of.label} /> <Need required={of.required} />
    </>
  );
  return (
    <div className="asked">
      <label htmlFor={id}>{asks}</label>
      {of.first.some((v) => !v.reference) && (
        <p className="none">A value proposed for it cannot be shown by this version of the shell.</p>
      )}
      {help && (
        <p id={`${id}-help`}>
          <Words of={help} />
        </p>
      )}
      {of.type === "reference" && of.concept && (
        <p>
          Chosen from: <Term label={of.concept.label} card={of.concept} />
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
      {of.many && (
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
      if ((of.units ?? []).length > 0) return <Measured of={of} text={text} set={set} said={common} />;
      return <input {...common} type="text" inputMode="decimal" autoComplete="off" onChange={(e) => set(e.target.value)} />;
    case "reference":
      return <Choose among={of.among} concept={of.concept} text={text} set={set} said={common} />;
    default:
      return <input {...common} type="text" autoComplete="off" onChange={(e) => set(e.target.value)} />;
  }
}

/** A number with its unit, and how it is read: "500.000" is five hundred. */
function Measured({ of, text, set, said }: { of: Input; text: string; set: (t: string) => void; said: Said & { id: string; name: string } }) {
  const language = useContext(Language);
  const { number: typed, unit } = measured(of, text);
  const read = /^-?\d+(\.\d+)?$/.test(typed.trim()) ? number(typed.trim(), language) : undefined;
  return (
    <div className="measured">
      <input {...said} value={typed} type="text" inputMode="decimal" autoComplete="off" onChange={(e) => set(`${e.target.value} ${unit}`)} />
      <select value={unit} aria-label={`${of.label.text}, unit`} onChange={(e) => set(`${typed} ${e.target.value}`)}>
        {(of.units ?? []).map((u) => (
          <option key={u.address} value={u.address} lang={u.label.language}>
            {u.label.text}
          </option>
        ))}
      </select>
      <p aria-live="polite">{read === undefined ? "Digits only, as 500000 or 12.50." : `Read as ${read} ${unit}.`}</p>
    </div>
  );
}

/** One of the entities there, by its name; two of one name are told apart by
 *  their identifiers. */
function Choose({ among, concept, text, set, said }: ChooseOf) {
  const [found, setFound] = useState<Found>();
  const first = among?.of ?? [];
  // The one chosen stays to be seen, whatever is searched after it.
  const [chosen, setChosen] = useState<Reference | undefined>(() => first.find((r) => r.entity === text));
  const listed = found?.of ?? first;
  const kept = chosen && chosen.entity === text ? chosen : before(text, concept);
  const of = !text || listed.some((r) => r.entity === text) ? listed : [kept, ...listed];
  const names = of.map(named);
  const alone = (n: number) => names.filter((x) => x === names[n]).length === 1;
  return (
    <div className="choose">
      {among?.more && among.search && concept && <Find of={concept} id={`${said.id}-find`} found={setFound} />}
      <select
        {...said}
        value={text ?? ""}
        onChange={(e) => {
          setChosen(of.find((r) => r.entity === e.target.value));
          set(e.target.value);
        }}
      >
        <option value="">Not given</option>
        {of.map((r, n) => (
          <option key={r.entity} value={r.entity}>
            {alone(n) ? names[n] : `${names[n]} (${r.entity.slice(0, 8)})`}
          </option>
        ))}
      </select>
      {first.length === 0 && <p className="none">There is none to choose, as far as you may see.</p>}
      {among?.more && !found && (
        <p className="none">
          There are more than these. {among.search ? "Search for another by its name." : "To find another, open its own page and begin from there."}
        </p>
      )}
    </div>
  );
}

type ChooseOf = {
  among: Among | undefined;
  concept: Card | undefined;
  text: string | undefined;
  set: (t: string) => void;
  said: Partial<Said> & { id: string; name: string };
};

type Found = { of: Reference[] };

/** One chosen when the page was drawn before, whose name is no longer here. */
const before = (entity: string | undefined, concept: Card | undefined): Reference => ({
  entity: entity ?? "",
  concept: concept?.label ?? { text: "Chosen before" },
});

/** Another than those listed, by its words: the list of its concept, searched
 *  as its own page is. */
function Find({ of, id, found }: { of: Card; id: string; found: (f: Found | undefined) => void }) {
  const [words, setWords] = useState("");
  const [said, setSaid] = useState("");
  const asked = useRef(0);
  async function find() {
    const search = words.trim();
    const mine = ++asked.current;
    if (search === "") {
      found(undefined);
      return setSaid("");
    }
    setSaid("Searching…");
    const answer = await ask({ link: { model: of.address }, search });
    // An older answer never takes the place of a newer one.
    if (mine !== asked.current) return;
    if (!("pattern" in answer) || answer.pattern !== "list") return setSaid("The search was not answered. Try it again.");
    const { rows, search: how } = answer.regions;
    found({ of: rows });
    const many = rows.length === 1 ? "1 found: choose it below." : `${rows.length} found: choose one below.`;
    if (rows.length === 0) setSaid(`Nothing you may see has “${search}” in it.`);
    else setSaid(how?.more ? `The best ${rows.length} are below. There are more: more words find fewer.` : many);
  }
  return (
    <div className="find">
      <label htmlFor={id}>
        Find another: <Words of={of.label} />
      </label>
      <div className="one">
        <input
          id={id}
          type="search"
          autoComplete="off"
          value={words}
          onChange={(e) => setWords(e.target.value)}
          onKeyDown={(e) => {
            // It searches, and never sends the form it stands in.
            if (e.key !== "Enter") return;
            e.preventDefault();
            void find();
          }}
        />
        <button type="button" className="button" onClick={() => void find()}>
          Find
        </button>
      </div>
      <p role="status" className="none">
        {said}
      </p>
    </div>
  );
}

/** One whose name is closed says so: a locked signal is never left out. */
const named = (r: Reference): string => r.title ?? (r.signal ? `${r.concept.text} — ${r.signal.text.text}` : r.concept.text);

/** One field at least, holding what the page proposes. */
function started(i: Input): string[] {
  const first = proposed(i.first);
  return first.length > 0 ? first : [""];
}
