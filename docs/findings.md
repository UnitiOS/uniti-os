# Findings for the specification

What building found **wrong or silent in the specification**, waiting here until it is folded in (D-399). The specification itself is never changed from this repository.

## How a finding goes

| Step | What happens |
|---|---|
| **1. Found** | While building, the specification is wrong, silent, or a matter left to implementation that can be observed from outside is ready. A row is added below, status **proposed**; the part it touches is parked, other work goes on |
| **2. Decided** | Brought to the system's owner — or decided alone, where [the rules of work](../CLAUDE.md#3-who-decides-what) allow it, marked **decided by Claude** and listed to the system's owner. Status **approved**, with the date |
| **3. Built** | **The code follows an approved finding** as it follows the specification: a change of code names the finding (`F-n`) beside the part of the specification it implements |
| **4. Folded** | **At the end of each stage**, a session of the specification writes the approved findings into it, each under a `D-` number, and tags it (`v1.1` after stage 1). Then a change of this repository moves the submodule to the tag and marks each row **folded**, with its number and tag |

- **Approved findings bind the code together with the specification at its locked version.** Read them before building the part they touch.
- A long finding — a part of the base modules' content (D-392), for instance — is a file in `docs/findings/`, linked from its row; the row holds its summary and status.
- A change of a sample of the system's suites is a finding too. CI reads the samples of the locked specification, so a work that needs a changed sample waits for its folding, or the system's owner agrees to fold that finding early.
- IDs are never reused. A finding rejected or withdrawn keeps its row, struck through, with the reason.

## Findings

| ID | Date | The finding — what the specification will say | Part of the specification | Status |
|---|---|---|---|---|
| F-1 | 13 Dec 2026 | **What the kernel checks of an identifier and a value.** Found building the kernel's form: D-44 and D-369 fix the principle, not the writing. (1) **An identifier is written as RFC 9562 writes a UUID, in small letters** — `8c21f0d4-5b6e-4a1f-9c3d-2e7b8a9f0c11` — and the kernel refuses any other writing. (2) **One identifier never stands for two things**: an entity's identifier is never that of an action or a fact. (3) A text's language code has the shape of BCP 47 — subtags of letters and digits, joined by `-`. (4) **An address** — of a property, a choice, a kind of action — is written without its root, `owner/module/name`, or `standard/name` for a part of the form (`form/02` §2.2, §2.4). (5) A unit, a source, a version used, a request key, and the reference to the proof of approval are **opaque labels** — not empty, with no space | [C1 content](../specification/spec/3-components/c1-kernel/03-content.md#fact-kinds-values-and-entities): *Values*, the first point; *Entities*, the points on D-369 and D-370 | **Approved**, 13 Dec 2026 — decided by Claude (the exact writing of a form whose principle is fixed). Its number in the specification is reserved: **D-398** |
