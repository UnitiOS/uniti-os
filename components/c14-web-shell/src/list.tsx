/** The pattern *list*. */

import { written } from "./link";
import type { Label, Link, List, Row } from "./page";
import { Actions, Other, Shown, Term, To, Unnamed, Words } from "./parts";

export function ListPage({ of, title, page, after }: { of: List; title: Label; page: Link; after?: string | undefined }) {
  return (
    <>
      <Actions of={of.actions} />
      {of.search && <Search of={of.search} page={page} />}
      {page.property !== undefined && <To link={bare(page)}>What these refer to</To>}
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

/** Found again by its address, as any page: the words are part of it. */
function Search({ of, page }: { of: NonNullable<List["search"]>; page: Link }) {
  return (
    <search>
      <form
        className="search"
        onSubmit={(e) => {
          e.preventDefault();
          const words = String(new FormData(e.currentTarget).get("words") ?? "").trim();
          location.assign(written({ link: page, search: words === "" ? undefined : words }));
        }}
      >
        <label>
          <span>Search this list</span>
          <input name="words" type="search" defaultValue={of.text ?? ""} autoComplete="off" />
        </label>
        <button type="submit" className="button">
          Search
        </button>
        {of.text !== undefined && <To link={page}>The whole list</To>}
      </form>
      {of.text !== undefined && (
        <p className="none">
          What you may see with “{of.text}” in it, the best match first.
          {of.more && " There are more than these: more words find fewer."}
        </p>
      )}
    </search>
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
                  {of.columns.length === 0 ? (
                    <Other of={r} />
                  ) : r.link ? (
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

/** The page of the entity itself. */
function bare({ property: _, ...link }: Link): Link {
  return link;
}

/** Whether the first cell can be the row's link: one value, and no link of
 *  its own. */
function opens(row: Row): boolean {
  const values = row.cells[0]?.values;
  return row.link === undefined || (values?.length === 1 && !values[0]?.reference);
}
