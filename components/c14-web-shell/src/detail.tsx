/** The pattern *detail*: one entity. */

import { useId } from "react";
import type { Detail, Field, Group, Related } from "./page";
import { Actions, Locked, Shown, Term, Words } from "./parts";
import { Table } from "./list";

export function DetailPage({ of }: { of: Detail }) {
  return (
    <>
      <Actions of={of.actions} />
      {of.head.length > 0 && <Fields of={of.head} />}
      {of.sections.map((s) => (
        <Section key={s.name} of={s} />
      ))}
      {of.related.map((r) => (
        <About key={r.name} of={r} />
      ))}
    </>
  );
}

function Fields({ of }: { of: Field[] }) {
  return (
    <dl>
      {of.map((f) => (
        <div key={f.name}>
          <dt>
            <Term label={f.label} card={f.card} />
          </dt>
          <dd>
            <Shown cell={f.cell} />
          </dd>
        </div>
      ))}
    </dl>
  );
}

function Section({ of }: { of: Group<Field> }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <h2 id={id}>
        <Words of={of.label} />
      </h2>
      <Fields of={of.items} />
    </section>
  );
}

function About({ of }: { of: Related }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <h2 id={id}>
        <Term label={of.label} card={of.card} />
      </h2>
      {of.signal && <Locked signal={of.signal} />}
      {of.list && (
        <>
          <Actions of={of.list.actions} />
          <Table of={of.list} title={of.label} />
          {of.list.more !== undefined && <p className="none">There are more than these.</p>}
        </>
      )}
    </section>
  );
}
