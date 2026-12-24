/** The pattern *detail*: one entity. */

import { useId } from "react";
import { written } from "./link";
import type { Detail, Field, Group, Link, Related } from "./page";
import { Actions, Locked, Shown, Term, Words } from "./parts";
import { Table } from "./list";

export function DetailPage({ of, page }: { of: Detail; page: Link }) {
  const id = useId();
  return (
    <>
      <Actions of={of.actions} />
      {of.head.length > 0 && <Fields of={of.head} />}
      {of.sections.map((s) => (
        <Section key={s.name} of={s} />
      ))}
      <section aria-labelledby={id}>
        <h2 id={id}>What refers to it</h2>
        {of.related.map((r) => (
          <About key={r.name} of={r} page={page} />
        ))}
        <p className="none">As far as you may see, nothing {of.related.length > 0 && "else "}recorded refers to it.</p>
      </section>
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
            <Actions of={f.actions ?? []} on={f.label} />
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

function About({ of, page }: { of: Related; page: Link }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <h3 id={id}>
        {of.of && (
          <>
            <Words of={of.of} /> —{" "}
          </>
        )}
        <Term label={of.label} card={of.card} />
      </h3>
      {of.signal && <Locked signal={of.signal} />}
      {of.list && (
        <>
          <Actions of={of.list.actions} />
          <Table of={of.list} title={of.of ?? of.label} />
          {of.list.more !== undefined && <a href={written({ link: { ...page, property: of.name }, after: of.list.more })}>More of these</a>}
        </>
      )}
    </section>
  );
}
