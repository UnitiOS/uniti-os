/** **The Studio** (F-101): a person makes a module of their own. What is
 *  recorded with it, the values of each, and beside them the form as it will
 *  be, tried before anything is installed. Installing is on the system's own
 *  page of modules, with a passkey. */

import { useEffect, useId, useRef, useState, type FormEvent, type ReactNode } from "react";
import { Asked } from "./form";
import type { Input } from "./page";
import { draft as open, drafts, step, studio, type Head, type Kind, type Not, type Other, type Step, type Thing, type Value, type Whole } from "./studio";

const KINDS: { is: Kind; label: string; means: string }[] = [
  { is: "text", label: "Text", means: "Words, as a name or an explanation." },
  { is: "choice", label: "Choice", means: "One of a few, as a status: New, In discussion, Done." },
  { is: "date", label: "Date", means: "A day." },
  { is: "reference", label: "Someone or something recorded", means: "A person, or another thing that is recorded here." },
  { is: "number", label: "Number", means: "A count, as 12 or 3.5." },
  { is: "money", label: "Money", means: "An amount with its currency." },
  { is: "yes_no", label: "Yes or no", means: "One of the two." },
];

/** `in_discussion` is shown as "In discussion". */
const words = (choice: string): string => {
  const all = choice.replaceAll("_", " ");
  return all.charAt(0).toUpperCase() + all.slice(1);
};

export function Studio({ module }: { module: string }) {
  return module === "" ? <All /> : <One key={module} module={module} />;
}

/** Every draft, and a new one. */
function All() {
  const [told, setTold] = useState<Head[] | Not>();
  const [why, setWhy] = useState("");
  useEffect(() => void drafts().then((d) => setTold(d.outcome === "drafts" ? d.of : d)), []);
  async function begin(label: string) {
    const done = await step({ do: "begin", label });
    if (done.outcome === "draft") location.hash = studio(done.draft.module);
    else if (done.outcome === "not") setWhy(done.why);
  }
  if (told === undefined) return <p className="waiting">Loading…</p>;
  if (!Array.isArray(told)) return <p>{told.why}</p>;
  return (
    <>
      <p className="lead">Make a module of your own: say what you want to record, see its form, and install it.</p>
      <New label="Name of the new module" example="Community ideas" button="New module" main why={why} add={begin} />
      {told.length > 0 && (
        <section>
          <h2>Your modules</h2>
          <ul className="cards">
            {told.map((d) => (
              <li key={d.module}>
                <a href={studio(d.module)}>{d.label}</a>
                <State of={d} />
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

function State({ of }: { of: Head }) {
  const text = of.installed === undefined ? "Draft" : of.changed ? "Installed, with changes not installed yet" : "Installed";
  return <span className={of.changed ? "state open" : "state"}>{text}</span>;
}

function One({ module }: { module: string }) {
  const [told, setTold] = useState<Whole | Not>();
  const [why, setWhy] = useState("");
  const [said, setSaid] = useState("");
  const busy = useRef(false);
  useEffect(() => void open(module).then(setTold), [module]);

  /** One at a time; whether it was made. */
  async function make(of: Step, words: string): Promise<boolean> {
    if (busy.current) return false;
    busy.current = true;
    const done = await step(of);
    busy.current = false;
    setWhy(done.outcome === "not" ? done.why : "");
    setSaid(done.outcome === "not" ? "" : words);
    if (done.outcome === "discarded") location.replace(studio());
    if (done.outcome === "draft") setTold(done);
    return done.outcome !== "not";
  }

  if (told === undefined) return <p className="waiting">Loading…</p>;
  if (told.outcome === "not") {
    return (
      <p>
        There is no such draft here. <a href={studio()}>All your modules</a>
      </p>
    );
  }
  const { draft, lacks, others } = told;
  const ready = draft.changed && lacks.length === 0;
  return (
    <div className="studio">
      <p>
        <a href={studio()}>All your modules</a>
      </p>
      <div className="bar">
        <h2>{draft.label}</h2>
        <State of={draft} />
        {ready && (
          <a className="button main" href={`/modules#install=local/${draft.module}`}>
            {draft.installed === undefined ? "Install…" : "Install the changes…"}
          </a>
        )}
        {draft.installed === undefined && (
          <Sure button="Discard the draft" sure="Discard it all" act={() => make({ do: "discard", module }, "")} />
        )}
      </div>
      {lacks.length > 0 && (
        <ul className="lacks" aria-label="Before it can be installed">
          {lacks.map((l) => (
            <li key={l}>{l}</li>
          ))}
        </ul>
      )}
      {why !== "" && (
        <p role="alert" className="refused">
          {why}
        </p>
      )}
      <p role="status" className="hide">
        {said}
      </p>
      {draft.things.map((t) => (
        <AThing key={t.name} of={t} module={module} others={others} siblings={draft.things} make={make} />
      ))}
      <New
        label={draft.things.length === 0 ? "What do you want to record?" : "Record something else with it"}
        example="Idea"
        button="Add"
        main={draft.things.length === 0}
        add={(label) => make({ do: "add_thing", module, label }, `${label} is added.`)}
      />
    </div>
  );
}

type Make = (of: Step, words: string) => Promise<boolean>;

function AThing({ of, module, others, siblings, make }: { of: Thing; module: string; others: Other[]; siblings: Thing[]; make: Make }) {
  const [adding, setAdding] = useState(false);
  const places = [...siblings.map((t) => ({ address: t.name, label: t.label })), ...others];
  return (
    <section className="thing">
      <div className="made">
        <div className="bar">
          <Named of={of} say={(label, means) => make({ do: "say_thing", module, thing: of.name, label, ...means }, `It is called ${label} now.`)} level={3} />
          {!of.installed && <Sure button="Remove" about={of.label} sure="Remove it, with its values" act={() => make({ do: "remove_thing", module, thing: of.name }, `${of.label} is removed.`)} />}
        </div>
        <ul className="values">
          {of.values.map((v) => (
            <AValue key={v.name} of={v} title={of.title === v.name} module={module} places={places} make={make} />
          ))}
        </ul>
        {adding || of.values.length === 0 ? (
          <NewValue of={of} module={module} places={places} make={make} close={of.values.length === 0 ? undefined : () => setAdding(false)} />
        ) : (
          <button type="button" className="button" onClick={() => setAdding(true)}>
            Add a value<span className="hide"> to {of.label}</span>
          </button>
        )}
      </div>
      <Preview of={of} places={places} />
    </section>
  );
}

function AValue({ of, title, module, places, make }: { of: Value; title: boolean; module: string; places: Other[]; make: Make }) {
  const kind = KINDS.find((k) => k.is === of.is)?.label ?? of.is;
  const to = places.find((p) => p.address === of.to)?.label;
  const marks = [to === undefined ? kind : to, title ? "its name in lists" : undefined, of.required || title ? "required" : undefined, of.personal ? "private" : undefined];
  return (
    <li>
      <Named of={of} say={(label, means) => make({ do: "say_value", module, value: of.name, label, ...means }, `It is called ${label} now.`)} />
      <span className="marks">{marks.filter((m) => m !== undefined).join(", ")}</span>
      {!of.installed && <Sure button="Remove" about={of.label} sure="Remove it" act={() => make({ do: "remove_value", module, value: of.name }, `${of.label} is removed.`)} />}
      {of.choices && (
        <div className="choices">
          <span>{of.choices.map(words).join(" · ")}</span>
          <More of={of} add={(choice) => make({ do: "add_choice", module, value: of.name, choice }, `${choice} is added.`)} />
        </div>
      )}
    </li>
  );
}

/** A name that is changed where it stands. */
function Named({ of, say, level }: { of: { label: string; means?: string }; say: (label: string, means: { means?: string }) => Promise<boolean>; level?: 3 }) {
  const [changing, setChanging] = useState(false);
  const [label, setLabel] = useState(of.label);
  const [means, setMeans] = useState(of.means ?? "");
  const id = useId();
  if (!changing) {
    const open = () => {
      setLabel(of.label);
      setMeans(of.means ?? "");
      setChanging(true);
    };
    const name = (
      <button type="button" className="name" onClick={open} title="Change its words">
        {of.label}
      </button>
    );
    return level ? <h3>{name}</h3> : <span className="named">{name}</span>;
  }
  return (
    <form
      className="small"
      onSubmit={async (e) => {
        e.preventDefault();
        if (await say(label, means.trim() === "" ? {} : { means })) setChanging(false);
      }}
    >
      <label htmlFor={id}>Name</label>
      <input id={id} value={label} autoFocus autoComplete="off" maxLength={60} onChange={(e) => setLabel(e.target.value)} />
      <label htmlFor={`${id}-means`}>What it means (optional)</label>
      <input id={`${id}-means`} value={means} autoComplete="off" maxLength={500} onChange={(e) => setMeans(e.target.value)} />
      <div className="send">
        <button type="submit" className="button main">
          Save
        </button>
        <button type="button" className="button" onClick={() => setChanging(false)}>
          Cancel
        </button>
      </div>
    </form>
  );
}

function More({ of, add }: { of: Value; add: (choice: string) => Promise<boolean> }) {
  const [adding, setAdding] = useState(false);
  if (!adding) {
    return (
      <button type="button" className="quiet" onClick={() => setAdding(true)}>
        Add a choice<span className="hide"> to {of.label}</span>
      </button>
    );
  }
  return (
    <New
      label="One more choice"
      example="Postponed"
      button="Add"
      focus
      add={async (c) => {
        const made = await add(c);
        if (made) setAdding(false);
        return made;
      }}
    />
  );
}

type NewOf = {
  label: string;
  example: string;
  button: string;
  main?: boolean;
  focus?: boolean;
  why?: string;
  add: (label: string) => Promise<unknown>;
};

/** One name, and a button. */
function New({ label, example, button, main, focus, why, add }: NewOf) {
  const [text, setText] = useState("");
  const id = useId();
  async function submit(e: FormEvent) {
    e.preventDefault();
    if (text.trim() !== "" && (await add(text)) !== false) setText("");
  }
  return (
    <form className="new" onSubmit={submit}>
      <label htmlFor={id}>{label}</label>
      <div className="one">
        <input id={id} value={text} placeholder={`For example: ${example}`} autoFocus={focus} autoComplete="off" maxLength={60} onChange={(e) => setText(e.target.value)} />
        <button type="submit" className={main ? "button main" : "button"}>
          {button}
        </button>
      </div>
      {why && (
        <p role="alert" className="fault">
          {why}
        </p>
      )}
    </form>
  );
}

function NewValue({ of, module, places, make, close }: { of: Thing; module: string; places: Other[]; make: Make; close: (() => void) | undefined }) {
  const [label, setLabel] = useState("");
  const [is, setIs] = useState<Kind>("text");
  const [choices, setChoices] = useState("");
  const [to, setTo] = useState(places.find((p) => p.address.endsWith("/Person"))?.address ?? places[0]?.address ?? "");
  const [required, setRequired] = useState(false);
  const [personal, setPersonal] = useState(false);
  const name = useRef<HTMLInputElement>(null);
  const id = useId();
  async function submit(e: FormEvent) {
    e.preventDefault();
    const all = choices.split(/[,\n]/).filter((c) => c.trim() !== "");
    const made = await make(
      { do: "add_value", module, thing: of.name, label, is, required, personal, ...(is === "choice" ? { choices: all } : {}), ...(is === "reference" ? { to } : {}) },
      `${label} is added.`,
    );
    if (!made) return;
    setLabel("");
    setChoices("");
    setRequired(false);
    setPersonal(false);
    name.current?.focus();
  }
  return (
    <form className="small" onSubmit={submit}>
      <label htmlFor={id}>{of.values.length === 0 ? `The first value of ${of.label}: what it is called` : "Name of the value"}</label>
      <input ref={name} id={id} name="value" value={label} placeholder={of.values.length === 0 ? "For example: Title" : "For example: Status"} autoComplete="off" maxLength={60} onChange={(e) => setLabel(e.target.value)} />
      <label htmlFor={`${id}-is`}>What it holds</label>
      <select id={`${id}-is`} name="is" value={is} aria-describedby={`${id}-means`} onChange={(e) => setIs(e.target.value as Kind)}>
        {KINDS.map((k) => (
          <option key={k.is} value={k.is}>
            {k.label}
          </option>
        ))}
      </select>
      <p id={`${id}-means`}>{KINDS.find((k) => k.is === is)?.means}</p>
      {is === "choice" && (
        <>
          <label htmlFor={`${id}-choices`}>The choices, with commas between them</label>
          <input id={`${id}-choices`} name="choices" value={choices} placeholder="New, In discussion, Done" autoComplete="off" onChange={(e) => setChoices(e.target.value)} />
        </>
      )}
      {is === "reference" && (
        <>
          <label htmlFor={`${id}-to`}>Which</label>
          <select id={`${id}-to`} name="to" value={to} onChange={(e) => setTo(e.target.value)}>
            {places.map((p) => (
              <option key={p.address} value={p.address}>
                {p.label}
              </option>
            ))}
          </select>
        </>
      )}
      {!of.installed && of.values.length > 0 && (
        <Tick checked={required} set={setRequired} label="Required" />
      )}
      {of.values.length > 0 && <Tick checked={personal} set={setPersonal} label="Private: not in lists, and never told to an AI" />}
      <div className="send">
        <button type="submit" className="button main" aria-disabled={label.trim() === ""}>
          Add
        </button>
        {close && (
          <button type="button" className="button" onClick={close}>
            Close
          </button>
        )}
      </div>
    </form>
  );
}

function Tick({ checked, set, label }: { checked: boolean; set: (is: boolean) => void; label: string }) {
  return (
    <label className="tick">
      <input type="checkbox" checked={checked} onChange={(e) => set(e.target.checked)} /> {label}
    </label>
  );
}

/** Asked twice, where something is lost by it. */
function Sure({ button, sure, about, act }: { button: string; sure: string; about?: string; act: () => Promise<unknown> }) {
  const [asked, setAsked] = useState(false);
  if (!asked) {
    return (
      <button type="button" className="quiet" onClick={() => setAsked(true)}>
        {button}
        {about && <span className="hide"> {about}</span>}
      </button>
    );
  }
  return (
    <span className="sure">
      <button type="button" className="quiet stop" autoFocus onClick={() => void act().then(() => setAsked(false))}>
        {sure}
      </button>
      <button type="button" className="quiet" onClick={() => setAsked(false)}>
        Keep it
      </button>
    </span>
  );
}

/** The form "New …" as it will be: to be tried, and sent nowhere. */
function Preview({ of, places }: { of: Thing; places: Other[] }) {
  const [filled, setFilled] = useState<Record<string, string[]>>({});
  const id = useId();
  return (
    <aside className="preview" aria-labelledby={id}>
      <p className="soft">How the form will look. Try it: nothing is recorded here.</p>
      <h3 id={id}>New {of.label}</h3>
      {of.values.length === 0 ? <Empty>Its fields come here.</Empty> : null}
      {[...of.values]
        .map((v) => input(of, v, places))
        .sort((a, b) => Number(b.required) - Number(a.required))
        .map((i) => (
          <Asked key={i.name} id={`${id}-${i.name}`} of={i} texts={filled[i.name] ?? [""]} faults={[]} fill={(t) => setFilled({ ...filled, [i.name]: t })} />
        ))}
    </aside>
  );
}

const Empty = ({ children }: { children: ReactNode }) => <p className="none">{children}</p>;

const CURRENCIES = ["IDR", "USD", "EUR", "SGD"];

/** A value as the field of a form: what the system itself would ask. */
function input(of: Thing, v: Value, places: Other[]): Input {
  const label = { text: v.label };
  const to = places.find((p) => p.address === v.to);
  return {
    name: v.name,
    label,
    ...(v.means === undefined ? {} : { card: { address: v.name, label, definition: { text: v.means } } }),
    entity: of.name,
    given: v.name,
    type: v.is === "money" ? "number" : v.is,
    ...(v.is === "money" ? { units: CURRENCIES.map((c) => ({ address: c, label: { text: c } })) } : {}),
    ...(v.choices ? { choices: v.choices.map((c) => ({ address: c, label: { text: words(c) } })) } : {}),
    ...(to ? { among: { of: [{ entity: "example", concept: { text: to.label }, title: `An example of: ${to.label}` }], more: false } } : {}),
    required: v.required || of.title === v.name,
    many: false,
    first: [],
  };
}
