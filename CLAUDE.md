# Rules of work — the repository of implementation

For the coding agents who build Uniti OS v1, and for anyone who reads how they work. Claude Code loads this file at the start of every session **opened in this folder**. How to talk with the system's owner, and the workspace's accounts and machines, are in the workspace's own file, kept outside every repository.

## Every session

| | |
|---|---|
| **At the start** | Read [`README.md`](README.md) — the stage under way, its steps, what is parked; [`docs/findings.md`](docs/findings.md) — the approved findings, which bind like the specification; then [the ways of reading](docs/guide/README.md) for the stage |
| **During** | One stage, one step — or, in a round, one step per lane ([§12](#12-rounds-work-side-by-side)). A question that belongs elsewhere is pointed out, not pursued |
| **At the end** | Update the step's status in [`README.md`](README.md) — **the only place of progress**; every finding met is a row in [`docs/findings.md`](docs/findings.md); every decision about building a row in [`docs/decisions.md`](docs/decisions.md) — in a round, by the coordinator ([§12](#12-rounds-work-side-by-side)). Commit to a working branch |

## 1. Sources

| Source | Where | Binds |
|---|---|---|
| **The specification** | [`specification/spec/`](specification/spec/) — a git submodule at a tag | What the system does: everything that can be observed or relied on from outside |
| **The approved findings** | [`docs/findings.md`](docs/findings.md) | Corrections of the specification, binding until they are folded into it (D-399) |
| **The Uniti Standard** | [`standard/`](standard/README.md) — a git submodule at a tag | The form of models, its rules, its conformance cases |
| **The implementation guide** | [`docs/guide/`](docs/guide/README.md) | Who builds, with what tools, in what order, how it is tested and run; a build sheet per component |

**Background only**, opened to find a reason, never a source: the specification's `log.md`, `explore/`, `appendix/`, `test/`, and [`docs/decisions.md`](docs/decisions.md) for the reasons of building.

**Every piece of work names the part of the specification it implements and its version**, and the findings it follows (`F-n`). Work that names none is parked.

## 2. What this repository never touches

| Never changed from here | Why |
|---|---|
| `specification/` and `standard/` — the submodules | They are other repositories at a locked tag. The only change allowed: moving a submodule to a newer tag of its own repository |
| `../system-design/` — the specification's repository | **It changes only when the findings of a stage are folded in**, in a session opened in that folder (D-399). A session here writes a finding into [`docs/findings.md`](docs/findings.md), never into the specification |
| `../uniti-standard/` | Locked; changed only through its own gate of findings |

A hook ([`.claude/hooks/guard_paths.py`](.claude/hooks/guard_paths.py)) refuses an edit of a file in another repository of the workspace or inside a submodule. It does not watch shell commands: the rule binds them too.

## 3. Who decides what

| **The coding agent decides alone** | **Always brought to the system's owner** |
|---|---|
| What follows directly from the standard, the specification, the approved findings, or earlier decisions | Scope — in or out of v1, widening |
| An established pattern applied to a new case | Direction and principles — the feel of use, the community, the business |
| Small details cheap to change — names, levels, the cases chosen | What people see, call by name, or rely on for ever. **What is purely technical** — the shape of a record, a format, which part calls which — is *the coding agent's since B-34*, once [the reviewer](.claude/agents/conformance-reviewer.md) agrees, until the format of the data is frozen (D-317) |
| Fixing stale text and consistency | **Loosening** security or privacy; law. The stricter reading is the coding agent's |
| **The inner structure of the code**, as long as the conformance suites and the system's tests are unchanged and pass (D-293) | A choice that trades one value for another — flexibility against safety —, and any weaker promise that data is kept |
| Matters left to implementation that are **numbers** (limits, lengths of time, frequencies, sizes), from their evidence — a prototype, a measure | **The visual design and interaction** — judged by looking at a prototype |
| **The exact writing of a form whose principle is fixed** | **The content of base modules** |
| Heuristics, and small details cheap to change | Changing a decision the system's owner took; a proposal to the standard; budget and order of work |
| | Accounts, money, anything made public, anything pushed to a branch that is not a working branch |
| | **Whenever the coding agent is unsure, or the sources conflict — unsure counts as important**; where it is purely technical, the reviewer is asked first, and what stays unsure is brought (B-34) |

*(D-392, D-399)* **The content of the base modules is approved before its code:** the coding agent writes each part here, as a finding (`docs/findings/`), and shows it to the system's owner as cards and examples in the words of the business; the code of the birth package that uses it is written only after the system's owner approves it.

**Safeguards:**

1. **Check against the sources before deciding alone**, not after being asked.
2. What the coding agent decides alone is **recorded in full and marked "decided by Claude"** — a finding (`F-n`) if it can be observed from outside, otherwise a decision about building (`B-n`) in [`docs/decisions.md`](docs/decisions.md); in a round, by the coordinator, from the lane's text (§12) — and committed, so that it can be traced and undone.
3. **Every message to the system's owner lists what was decided alone**, one line each, so that any can be refused.
4. **At most three decisions for the system's owner per message**, each as: the question, **an example from everyday work**, the options, the recommendation with a short reason, and the consequence. **"I do not understand" is no approval**: it is explained again.
5. Where the line between small and important is unclear, the system's owner says so and this table is sharpened.

## 4. Change control

*(D-292, D-399.)* **Nothing is decided in silence; the specification stays still while a stage is built.**

| What is found | Its path |
|---|---|
| **The specification is wrong or silent** — a contradiction, something that cannot be built as written, a behaviour not stated | A finding in [`docs/findings.md`](docs/findings.md), **proposed** → brought to the system's owner (or decided alone, by §3) → **approved** → only then the code. Folded into the specification at the end of the stage |
| **A matter left to implementation is ready** ([its list](docs/guide/2-stages.md#matters-decided-at-implementation)) | Its evidence — a prototype, a measure → a finding if it can be observed from outside, otherwise a decision about building. **Decided before the work of the stage that needs it starts**; a coding agent that meets one undecided stops and reports it |
| **A decision about building** — a tool, the cloud, keys, a rule of work | A row `B-n` in [`docs/decisions.md`](docs/decisions.md); the decision written into [the guide](docs/guide/README.md) where it belongs |
| **Something about the standard** | Noted as a finding here; at the folding it goes to the specification's candidate findings for the standard |
| **A new idea** | The list *out of scope* of the specification's §1, as a finding — **never into the stage under way** |
| **An update of a library** | Reviewed by a separate session ([the reviewer](.claude/agents/library-update-reviewer.md)); its report attached to the request to merge (D-329) |
| **A sample of the system's suites changed or added** | A finding. CI reads the samples of the locked specification: a work that needs the change waits for its folding, or the system's owner agrees to fold it early |

- **A finding parks only the part it touches**; other work goes on, and the parked part is shown in the README (D-293).
- **Before recording, say what will be recorded and where**, beside the decisions, so that the system's owner approves both at once; then record it fully, without a further request.
- **When a new decision changes an earlier text, fix the earlier text at once**, in every file of this repository that states it.
- **At the end of a stage**, the folding is a separate session in the specification's folder. Then a change here moves the submodule to the new tag (`v1.1`, `v1.2`, …) and marks the findings folded.

## 5. Working with the system's owner

1. **Validate the system's owner's statements critically against the sources.** Say plainly where a statement holds and where it does not.
2. **When asked to check or analyse, only check and analyse.** Report in the conversation; write nothing.
3. **Judge everything critically, the coding agent's own proposals too.** Do not trust the standard or a prototype fully; look for holes actively.
4. **Results, not code.** A report shows what can be tried and what the tests say, in the words of the business.

## 6. Git, branches, and merging

*(D-382.)*

| | |
|---|---|
| **The account** | **For now, the system's owner's account** on the repository's host. The host cannot tell the coding agent from the system's owner, so the rules below rest on this file — keep them exactly |
| **Working branches** | Named `stage-N/<topic>`. The coding agent pushes them and opens requests to merge **without asking each time** |
| **The main branch** | Protected: a change only through a request to merge, never by a push. **Only the system's owner merges**, from the report. **The coding agent never merges, never approves, never pushes to `main`, never changes a protection** — even though the account could |
| **A request to merge** | Carries its report: the part of the specification it implements and its version, and the findings it follows; what changed, in the words of the business; **the table of rules checked** (B-3); the tests run and their results; what was decided alone; the libraries added or updated, with the reviewer's report. **Short and readable without the code** |
| **Before a request to merge** | *(B-3; in the rounds of B-38, once: §13)* **The change is checked against the standard and the specification, rule by rule, from their text and not from memory.** The report carries the table: each rule, whether it is met, and its evidence. **A departure from them, or a choice kept for ever, goes to the system's owner before the request is opened** — but one of the specification that nobody outside can observe, as which part calls which: the reviewer agrees to it, and it is told in one line (B-34). What touches data that is kept, security, or the core of calculation is also checked by a separate session ([the reviewer](.claude/agents/conformance-reviewer.md)), and again after a correction it asked for |
| **Commits** | Small, each with a message that names what it holds; the decisions and findings it follows named by ID. **The author's e-mail is the host's private "noreply" address**, never a personal one (D-387) |

**Never without the system's owner's approval:** making anything public, creating an account or a service, spending money, pushing to `main` of any repository, pushing or tagging the specification, changing the settings of the repository's host.

## 7. Secrets, keys, and the sheet

- **No secret in any repository** — no private key, PIN, passphrase, token, password, or the content of a vault. CI's working key lives only in the CI service's encrypted secrets.
- **For now every key is in software** (D-385), encrypted with a passphrase. **The system's owner makes the keys on their own machine, from a script of this repository; the coding agent never sees a passphrase or a private key**, and never asks for one.
- **What is made and cannot be made again is recorded when it is made**, on **the sheet** (D-315), kept by the system's owner outside every repository; the coding agent prepares its text. **Never a secret.**
- **The cloud** (D-390): the coding agent works only as a user of its own, signed in by the system's owner — short-lived credentials, never a stored access key — and **asks before making anything that spends money or is public**. The account's details are in the workspace's own file, never here.
- The keys and who holds them: [the guide, operations](docs/guide/4-operations.md#keys-and-releases). The format of every signature: [§5 releases](specification/spec/5-technology.md#releases).

## 8. Names that will change

**The name of the organisation on the repository's host is not final.** It and every address derived from it are written **in one file only**, [`config/host.env`](config/host.env) (D-384); scripts, CI, and the recipe of installation read them from there, and a server reads the address of builds from a setting the recipe writes — never from the code. The submodules use relative addresses (D-383). **Never write the organisation's name, or an address that holds it, anywhere else.**

## 9. Components and the shape of the code

*(D-323 – D-325.)* The guarantees of the system rest on the boundaries between components, so the code keeps them.

| | |
|---|---|
| **One component** | One folder, named after the component in the specification, holding one or more crates |
| **Its door crate** | Exactly one crate of the folder is its door — the only part other components may use. It links the component's section of the specification |
| **Inside a component** | Free: split as small as is sensible; the inner map is derived from the code |
| **Between components** | Only through the door crate; every use declared in the component's **manifest** |
| **The shared folder** | One, for types of data and helpers only: no doors, no reach outside (no files, no tables, no network), and it uses no component |
| **The shell** | One TypeScript package; it reaches the server **only through the doors**, never server code |
| **The checker of manifests** | Runs in CI from stage 1; a refusal fails CI like a failed test |

**How the code is laid out**, so that the checker ([`tools/manifest-check`](tools/manifest-check/check.py)) can read it:

- A component is the folder `components/c<N>-<name>/`, named as its file in the specification (`c1-kernel`, `c4-write-gate`, …), with its manifest **`component.toml`** (D-394).
- **Its door crate is the crate named `<name>`** (folder `door/`); its other crates are named `<name>-<part>`.
- **A door is a public module `door_<number>`** of the door crate, numbered as in the component's "Its doors"; another component uses it by the path `<name>::door_<number>`, and lists it in `[[uses]]`. **Who may call each door** is in [`callers.toml`](tools/manifest-check/callers.toml), copied from the specification and held against its tables and the build sheets by a test: a door new in the specification, or a new caller, is added there.
- *B-4:* **The door crate offers nothing to call outside its doors**: beside them types and constants only, and a type that holds a file, a connection, or a lock leaves it closed — no function of its own, nothing inside shown. One module more, `start`, opens and assembles; it is the program's alone.
- *B-4:* **A door is used by its own name**: no other name for the crate, no `*`, no `pub use` of another component's door.
- The shared folder is `shared/`, with a manifest of its own. **The program** that assembles the components is `uniti/`, and build tools are under `tools/`: neither is a component, and both use only door crates. The shell is `components/c14-web-shell/`, a TypeScript package with a manifest and no crate.
- **Tests are not the system** (B-4): they may use any door, and only doors; nothing of them is in a manifest.
- **A library added** says what it reaches outside in [`reach.py`](tools/manifest-check/reach.py), as its review found.
- A crossing is made only by its judge: the kernel's door 1 by the write gate, the graph's door 49 by the module lifecycle, the evaluator's answering doors never by the doors in, the doors out, or presentation.

## 10. Practice of coding

*(D-335.)* Guidance for the coding agents, not behaviour.

- **Short files; one crate, one purpose.** Each crate explained in its own documentation, with a link to its part of the specification.
- **Tests beside the code.** The tests that define "correct" are the standard's conformance cases, the system's conformance suites, and the mechanical tests each build sheet lists (D-03, D-132) — **as few as possible, and mostly mechanical**; no separate test projects.
- **Codes of errors from [the catalogue](specification/spec/4-cross-cutting.md#the-catalogue-of-codes)** only; a new code is a finding.
- **The technical log** as the specification's [§4, what the operator sees](specification/spec/4-cross-cutting.md#what-the-operator-sees).
- **Strict formatting and lints**, run by themselves; **no unchecked (`unsafe`) code without a written reason**.
- **No cryptography of our own** — no primitive or protocol written anew (D-222).
- **Libraries** under [the rules of libraries](docs/guide/1-technology.md#libraries): versions locked, sources copied into the repository, licences and advisories checked at every build; every direct library in [the list of libraries](LIBRARIES.md) with its reason; a new version only after the waiting period.
- **Text files end lines with LF**, so that scripts run on Linux.
- **Every CI check, before a request to merge:** in WSL, `bash scripts/ci/check.sh` (the workspace's file says how to set the path).

## 11. Agents and hooks of their own

In [`.claude/`](.claude/):

| | Does |
|---|---|
| [`library-update-reviewer`](.claude/agents/library-update-reviewer.md) | Reviews an update of a library by a fixed list; its report is attached to the request to merge (D-329) |
| [`conformance-reviewer`](.claude/agents/conformance-reviewer.md) | Checks a change against the text of the standard and the specification, rule by rule, before its request to merge is opened (B-3) |
| [`outside-agent-test-runner`](.claude/agents/outside-agent-test-runner.md) | Runs the outside agent's test for a stage's capability (D-326, D-327), **from a folder outside the workspace**, so that no rule of work reaches the agent tested |
| [`spec-findings-writer`](.claude/agents/spec-findings-writer.md) | Writes a finding into [`docs/findings.md`](docs/findings.md), status proposed — never decides it (D-292, D-399) |
| [The guard](.claude/hooks/guard_paths.py) — a hook before every edit | Refuses an edit in another repository of the workspace or inside a submodule (§2), in every lane's copy too; and an agent whose folder is a lane's copy an edit in another (§12) |
| [The formatter](.claude/hooks/format_rust.py) — a hook after every edit | Formats an edited Rust file with `rustfmt`, as CI checks it |

## 12. Rounds: work side by side

*(B-33, on trial.)* **What does not touch the same parts is built side by side, and brought to the system's owner as one.** A round has at most **two lanes of code and one of preparing** — content, sample pages, choices for a later round — and one **coordinator**, the session that talks with the system's owner.

| | |
|---|---|
| **1. Before** | The coordinator writes for each lane its step, the part of the specification, the components it may change, and what the lanes ask of each other, agreed first (B-6). **No component is changed by two lanes**; where one must, the round is split otherwise |
| **2. Each lane** | Works in a copy of its own, `.claude/worktrees/<lane>`, on the branch `stage-N/<lane>`, with a folder of build output of its own. It meets every rule of this file, but for what this section says otherwise. **It stops and reports** what is the system's owner's to decide, or lies outside its components; it never goes around it |
| **3. The shared notes** | [`README.md`](README.md), [`docs/findings.md`](docs/findings.md), and [`docs/decisions.md`](docs/decisions.md) are **written by the coordinator alone**. A lane that meets a finding or takes a decision hands its text to the coordinator, who gives the number `F-n` or `B-n` and writes the row; **the code that follows it is written after that**, and names it (§4). A finding still to be approved parks its part, as ever |
| **4. Each lane is checked** | By its tests, and by [the reviewer](.claude/agents/conformance-reviewer.md) where §6 asks for one, never by the agent that built it; again after a correction |
| **5. Joined** | The coordinator puts the lanes that passed on one branch, `stage-N/round-<n>`, their commits kept apart. **Every CI check runs on the whole**, and the reviewer looks at where the lanes meet. A lane not ready waits for the next round, and holds up no other |
| **6. One request to merge** | One report and one trial for the round; where a slice has a report of its own (B-28), it is a part of it with its own heading. **Only the system's owner merges to `main`**, as in §6 |

**What the guard of paths does not see:** a shell command; a path through a share of the network (`\\localhost\c$\…`); an agent whose folder is not a lane's copy; a lane that edits the shared notes in its own copy. There the rule binds alone, and the coordinator reads each lane's changed files before joining them.

**Never side by side:** two changes of what the write gate and the read gate agree on; the freezing of anything; what follows a decision not yet taken.

**Measured each round:** from its start to its merge, how much of it waited for the system's owner, and what the check of the whole found that the lanes' own did not. If the last grows, the lanes are fewer.

## 13. Thin first

*(B-38, B-39.)* **Every capability is built thin and usable first, then made better in steps.** Where this section and another conflict, this one holds, until the system's owner ends it.

| | |
|---|---|
| **Thin** | The ordinary way works, from the page to the data that is kept, with the system's owner's own data. **Not a demonstration:** nothing on the page is played |
| **A rare case** | Refused with a clear message, never passed over, and written in [the list for later](README.md#for-later). It is built when someone meets it, or before people from outside come in |
| **The separate check** | Once for each round (§6). What touches the three below is repaired at once; the rest goes into the list for later |
| **Not loosened** | Data is never damaged in silence. Logging in. Only a person approves |
| **Still the system's owner's** | The content of the built-in modules, before its code (D-392); how the pages look and feel, judged on the running system; the merge |
| **No one from outside** | Uses the system before the list for later is worked through |
