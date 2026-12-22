/** The frame every page has, whatever its view says (D-254): the title, the
 *  time it is read at, what it ranges over, and the navigation. */

import { useId, type ReactNode } from "react";
import { written } from "./link";
import type { Entry, Frame, Group } from "./page";
import { Language, time, To, Words } from "./parts";

export function Framed({ of, said, children }: { of: Frame; said?: string | undefined; children: ReactNode }) {
  return (
    <Language value={of.language}>
      <a
        className="skip"
        href="#main"
        onClick={(e) => {
          e.preventDefault();
          document.getElementById("main")?.focus();
        }}
      >
        Skip to the page
      </a>
      <div className="frame">
        <Navigation of={of} />
        <main id="main" tabIndex={-1}>
          <header>
            <h1>
              <Words of={of.title} />
            </h1>
            <p className="as">
              {of.times.now ? "Now" : "As we knew it on"},{" "}
              <time dateTime={of.times.known}>{time(of.times.known, of.language)}</time>. <Words of={of.scope} />
            </p>
          </header>
          <p role="status" className="said">
            {said}
          </p>
          {children}
        </main>
      </div>
    </Language>
  );
}

function Navigation({ of }: { of: Frame }) {
  const here = written({ link: of.page });
  return (
    <nav className="navigation" aria-label="Main">
      <details key={here} open={!narrow()}>
        <summary>Menu</summary>
        {of.navigation.map((g) => (
          <Module key={g.name} of={g} here={here} />
        ))}
      </details>
    </nav>
  );
}

/** On a phone the menu waits to be opened. */
const narrow = (): boolean => typeof matchMedia === "function" && matchMedia("(max-width: 48rem)").matches;

function Module({ of, here }: { of: Group<Entry>; here: string }) {
  const id = useId();
  return (
    <>
      <h2 id={id}>
        <Words of={of.label} />
      </h2>
      <ul aria-labelledby={id}>
        {of.items.map((e) => {
          const to = written({ link: e.link });
          return (
            <li key={to}>
              {to === here ? (
                <a href={to} aria-current="page">
                  <Words of={e.label} />
                </a>
              ) : (
                <To link={e.link}>
                  <Words of={e.label} />
                </To>
              )}
            </li>
          );
        })}
      </ul>
    </>
  );
}
