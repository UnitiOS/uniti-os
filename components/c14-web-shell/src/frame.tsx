/** The frame every page has, whatever its view says (D-254): the title, the
 *  time it is read at, what it ranges over, and the navigation. */

import { useId, useState, useSyncExternalStore, type ReactNode } from "react";
import { all, waiting, watch as watchDrafts } from "./drafts";
import { logOut } from "./doors";
import { written } from "./link";
import type { Entry, Frame, Group } from "./page";
import { inStudio, studio } from "./studio";
import { Language, Other, time, To, Words } from "./parts";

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
            {(of.page.model ?? of.page.view) !== undefined && (
            <p className="as">
              {of.times.now ? "Now" : "As we knew it on"},{" "}
              <time dateTime={of.times.known}>{time(of.times.known, of.language)}</time>. <Words of={of.scope} />
            </p>
            )}
          </header>
          <Telling said={said} here={written({ link: of.page })} />
          {children}
        </main>
      </div>
    </Language>
  );
}

/** What became of a form, said once; and of those that wait, until each is
 *  settled. */
export function Telling({ said, here }: { said?: string | undefined; here?: string | undefined }) {
  const forms = waiting(useSyncExternalStore(watchDrafts, all, all), here);
  return (
    <div role="status" className="said">
      {said !== undefined && <p>{said}</p>}
      {forms.map((f) => (
        <p key={f.form}>
          {f.words} <a href={f.form}>Open the form</a>
        </p>
      ))}
    </div>
  );
}

function Navigation({ of }: { of: Frame }) {
  const here = written({ link: of.page });
  const phone = useSyncExternalStore(watch, narrow, () => false);
  return (
    <nav className="navigation" aria-label="Main">
      <details key={`${here} ${phone}`} open={!phone}>
        <summary>Menu</summary>
        {of.navigation.map((g) => (
          <Module key={g.name} of={g} here={here} />
        ))}
        <h2>Your modules</h2>
        <ul>
          <li>
            <a href={studio()} aria-current={inStudio(globalThis.location?.hash ?? "") === undefined ? undefined : "page"}>
              Studio
            </a>
          </li>
          <li>
            <a href="/modules">Install modules</a>
          </li>
        </ul>
        <Reader of={of} />
      </details>
    </nav>
  );
}

/** Who is logged in, and the way out. */
function Reader({ of }: { of: Frame }) {
  const [words, setWords] = useState("");
  return (
    <div className="reader">
      <p>
        Logged in as <Other of={of.reader} />
      </p>
      <p>
        <a href="/passkeys">Your passkeys</a>
      </p>
      <button
        type="button"
        className="button"
        onClick={async () => {
          if (await logOut()) location.replace("/login");
          else setWords("It is not known whether you are logged out. Try again.");
        }}
      >
        Log out
      </button>
      <p role="status">{words}</p>
    </div>
  );
}

/** On a phone the menu waits to be opened. */
const NARROW = "(max-width: 48rem)";
const narrow = (): boolean => matchMedia(NARROW).matches;
const watch = (changed: () => void) => {
  const at = matchMedia(NARROW);
  at.addEventListener("change", changed);
  return () => at.removeEventListener("change", changed);
};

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
