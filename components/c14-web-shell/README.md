# C14 — Web shell

Shows the pages the system composes, and sends what a person fills in. **It knows no module**: every word, column, field, and link on a page comes in [the page description](../c13-presentation/page/src/lib.rs) (F-35), so a module that changes its view changes the page, and nothing here. The specification: [C14](../../specification/spec/3-components/c14-web-shell.md).

| File | Holds |
|---|---|
| `src/page.ts` | The page description, as the shell reads it |
| `src/doors.ts` | The two doors it asks, on the server that gave it its page |
| `src/link.ts` | A page's link, kept after the `#` of the address, which a browser never sends |
| `src/parts.tsx` | Words, a value, a locked signal, a link: the pieces every pattern is made of |
| `src/frame.tsx`, `list.tsx`, `detail.tsx`, `form.tsx` | The frame, and the three patterns of the generated base |
| `src/call.ts` | What a form holds, as the call of its kind of action; which field a refusal marks |
| `src/drafts.ts`, `outcome.ts` | Every form being filled or sent, whatever page is shown; what an answer to it says |
| `src/shell.css` | The locked style |

In Linux, from this folder: `node .yarn/releases/yarn-4.19.0.cjs install`, then `… check`, `… test`, `… build`. `scripts/trial.sh` builds it and serves it with a trial organisation.
