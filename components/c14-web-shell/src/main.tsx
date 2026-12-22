/** The shell: the page the address names, asked of the doors and drawn. */

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import { page as ask, type Answer } from "./doors";
import { Framed } from "./frame";
import { read, written } from "./link";
import type { Link, Page } from "./page";
import { Pattern } from "./pattern";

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

  useEffect(() => {
    let left = false;
    const place = read(hash);
    void ask(place?.link, place?.after).then((answer) => {
      if (left) return;
      const said = toSay.current;
      toSay.current = undefined;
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
  }, [shown]);

  if (!shown) return <p className="waiting">Loading…</p>;
  const { answer, said, time } = shown;
  if (!("frame" in answer)) return <NotShown answer={answer} again={() => setAgain(again + 1)} />;

  const done = (to?: Link) => {
    toSay.current = "Recorded.";
    // The form is left behind: going back does not lead into it again.
    const next = to ? written({ link: to }) : "#";
    if (next === (location.hash || "#")) setAgain(again + 1);
    else location.replace(next);
  };
  return (
    <Framed of={answer.frame} said={said}>
      <Pattern key={time} of={answer} after={read(shown.hash)?.after} done={done} />
    </Framed>
  );
}

function NotShown({ answer, again }: { answer: Answer; again: () => void }) {
  const lost = answer.outcome === "no_answer" || answer.outcome === "fault";
  const words = "message" in answer ? answer.message?.text : undefined;
  return (
    <main id="main" tabIndex={-1} className="not-shown">
      <h1>{lost ? "The page could not be read" : "This page cannot be shown"}</h1>
      <p>{lost ? "The system did not answer, or something in it failed." : (words ?? "The system gives no page here.")}</p>
      {"request" in answer && answer.request && <p>For whoever runs the system: request {answer.request}.</p>}
      {lost ? (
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
