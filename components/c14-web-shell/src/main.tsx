/** The shell: the page the address names, asked of the doors and drawn. */

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import { nobody, page as ask, type Answer } from "./doors";
import { all, of as draftsOf, watch as watchDrafts } from "./drafts";
import { Framed, Telling } from "./frame";
import { read, written } from "./link";
import type { Link, Page } from "./page";
import { Pattern } from "./pattern";
import { inStudio } from "./studio";
import { Studio } from "./studio-page";

type Shown = { hash: string; answer: Page | Answer; time: number; said?: string | undefined };

const watch = (changed: () => void) => {
  addEventListener("hashchange", changed);
  return () => removeEventListener("hashchange", changed);
};

function Shell() {
  const hash = useSyncExternalStore(watch, () => location.hash);
  const [shown, setShown] = useState<Shown>();
  const [again, setAgain] = useState(0);
  // What the page a form leads to says, once.
  const toSay = useRef<string>(undefined);
  const asking = useRef(false);

  useEffect(() => {
    let left = false;
    const place = read(hash);
    asking.current = true;
    void ask(place).then((read) => {
      if (left) return;
      // The Studio stands in the frame of the first page, and is none of it.
      const studio = inStudio(hash) !== undefined && "frame" in read;
      const answer = studio ? { ...read, frame: { ...read.frame, title: { text: "Studio" }, page: {} } } : read;
      asking.current = false;
      // Nobody is logged in here: the login page, and back. Not while a form
      // waits to be sent again, which would be lost.
      if (nobody(answer) && all().size === 0) return location.replace(login(hash));
      if ("frame" in answer) draftsOf(answer.frame.reader.entity);
      const said = toSay.current;
      // Where no page came, it is said again on the next one that does.
      if ("frame" in answer) toSay.current = undefined;
      setShown((was) => ({ hash, answer, time: (was?.time ?? 0) + 1, said }));
    });
    return () => {
      left = true;
    };
  }, [hash, again]);

  // A new page is told to who cannot see it change: its title, and the focus.
  useEffect(() => {
    if (!shown) return;
    const frame = "frame" in shown.answer ? shown.answer.frame : undefined;
    document.title = `${frame?.title.text ?? "Not shown"} — Uniti OS`;
    if (frame) document.documentElement.lang = frame.language;
    if (shown.time > 1) document.getElementById("main")?.focus();
    // What is said later on the same page moves nobody.
  }, [shown?.time]);

  // Closing the browser's page would lose what may have to be sent again.
  const open = [...useSyncExternalStore(watchDrafts, all).values()].some((d) => d.sent);
  useEffect(() => {
    if (!open) return;
    const stop = (e: BeforeUnloadEvent) => e.preventDefault();
    addEventListener("beforeunload", stop);
    return () => removeEventListener("beforeunload", stop);
  }, [open]);

  if (!shown) return <p className="waiting">Loading…</p>;
  const { answer, said, time } = shown;
  const made = inStudio(shown.hash);
  if ("frame" in answer && made !== undefined) {
    return (
      <Framed of={answer.frame} said={said}>
        <Studio key={made} module={made} />
      </Framed>
    );
  }
  if (!("frame" in answer)) return <NotShown answer={answer} said={said} again={() => setAgain((n) => n + 1)} />;

  const done = (words: string, to: Link | undefined, left: boolean) => {
    // Gone on to another page: told there, and moved nowhere.
    if (left && !asking.current) return setShown((was) => was && { ...was, said: words });
    // Two told while one page is read are both said.
    toSay.current = toSay.current === undefined ? words : `${toSay.current} ${words}`;
    if (left) return;
    // The form is left behind: going back does not lead into it again.
    const next = to ? written({ link: to }) : "#";
    if (next === (location.hash || "#")) setAgain((n) => n + 1);
    else location.replace(next);
  };
  return (
    <Framed of={answer.frame} said={said}>
      <Pattern key={time} of={answer} after={read(shown.hash)?.after} done={done} />
    </Framed>
  );
}

/** The login page, which leads back to where the person was. */
const login = (hash: string): string => `/login${hash.length > 1 ? `#to=${encodeURIComponent(hash.slice(1))}` : ""}`;

function NotShown({ answer, said, again }: { answer: Answer; said?: string | undefined; again: () => void }) {
  const lost = answer.outcome === "no_answer" || answer.outcome === "fault";
  const words = "message" in answer ? answer.message?.text : undefined;
  return (
    <main id="main" tabIndex={-1} className="not-shown">
      <Telling said={said} />
      <h1>{lost ? "The page could not be read" : "This page cannot be shown"}</h1>
      <p>{lost ? "The system did not answer, or something in it failed." : (words ?? "The system gives no page here.")}</p>
      {"request" in answer && answer.request && <p>For whoever runs the system: request {answer.request}.</p>}
      {nobody(answer) && (
        <a className="button" href="/login" target="_blank" rel="noopener">
          Log in, in a new tab
        </a>
      )}
      {lost || nobody(answer) ? (
        <button type="button" className="button main" onClick={again}>
          Try again
        </button>
      ) : (
        <a className="button main" href="#">
          Go to the first page
        </a>
      )}
    </main>
  );
}

const at = document.getElementById("shell");
if (at) createRoot(at).render(<Shell />);
