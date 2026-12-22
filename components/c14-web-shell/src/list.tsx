/** The pattern *list*. */

import { written } from "./link";
import type { Label, Link, List, Row } from "./page";
import { Actions, Shown, Term, To, Unnamed, Words } from "./parts";

export function ListPage({ of, title, page, after }: { of: List; title: Label; page: Link; after?: string | undefined }) {
  return (
    <>
      <Actions of={of.actions} />
      <Table of={of} title={title} />
      {(after !== undefined || of.more !== undefined) && (
        <nav className="pages" aria-label="Pages of this list">
          {after !== undefined && <To link={page}>From the beginning</To>}
          {of.more !== undefined && <a href={written({ link: page, after: of.more })}>Next page</a>}
        </nav>
      )}
    </>
  );
}

export function Table({ of, title }: { of: List; title: Label }) {
  if (of.rows.length === 0) return <p className="nothing">There is nothing here that you may see.</p>;
  // With no column, or none that opens the row, one more names it.
  const named = of.columns.length > 0 && of.rows.every(opens);
  return (
    <div className="scroll">
      <table>
        <thead>
          <tr>
            {!named && <th scope="col">
                <Words of={title} />
              </th>}
            {of.columns.map((c) => (
              <th key={c.name} scope="col">
                <Term label={c.label} card={c.card} />
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {of.rows.map((r) => (
            <tr key={r.entity}>
              {!named && (
                <td>
                  {r.link ? (
                    <To link={r.link}>
                      <Unnamed concept={r.concept} entity={r.entity} />
                    </To>
                  ) : (
                    <Unnamed concept={r.concept} entity={r.entity} />
                  )}
                </td>
              )}
              {r.cells.map((cell, n) => (
                <td key={of.columns[n]?.name ?? n}>
                  <Shown cell={cell} link={named && n === 0 ? r.link : undefined} />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Whether the first cell can be the row's link: one value, and no link of
 *  its own. */
function opens(row: Row): boolean {
  const values = row.cells[0]?.values;
  return row.link === undefined || (values?.length === 1 && !values[0]?.reference);
}
