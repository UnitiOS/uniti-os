# Rules of work — the repository of implementation

For the coding agents who build Uniti OS v1, and for anyone who reads how they work. Claude Code loads this file in every session.

**At the start of a session:** read [`README.md`](README.md) for the stage under way and its progress; then the ways of reading for that stage in [the implementation guide](specification/implementation/README.md#ways-of-reading-per-stage).

## 1. Sources

**Three sources bind**, each read at its locked version (a git submodule at a tag, D-334, D-383):

| Source | Where | What it holds |
|---|---|---|
| **The specification** | [`specification/spec/`](specification/spec/) | What the system does: everything that can be observed or relied on from outside it |
| **The implementation guide** | [`specification/implementation/`](specification/implementation/README.md) | Who builds it, with what tools, in what order, how it is tested and run; a build sheet per component |
| **The Uniti Standard** | [`standard/`](standard/README.md) | The form of models, its rules, and its conformance cases |

**Background only**, opened to find a reason and never as a source: `log.md`, `explore/`, `appendix/`, `test/` of the specification's repository.

**Every piece of work names the part of the specification it implements, and the version** (D-292, D-334). Work that names none is parked.

## 2. Roles

| Role | Does |
|---|---|
| **The system's owner** | Approves the expected results of tests in the words of the business; judges the visual design by looking; approves each merge from its report; holds the keys and signs releases; receives the alarms; supervises through tests and results, not by reading code |
| **The coding agent (Claude)** | Builds v1; also **administrator and project manager** — keeps the order of work, the budgets and brakes, consistency, and the records — and **keeper of the specification**: every change to it goes through change control (§4) |

## 3. Who decides what

The system's owner is brought **only what the system's owner must decide**. Everything else the coding agent decides, records, and lists.

| **The coding agent decides alone** | **Always brought to the system's owner** |
|---|---|
| What follows directly from the standard, the specification, or earlier decisions | Scope — in or out of v1, widening |
| An established pattern applied to a new case | Direction and principles — the feel of use, the community, the business |
| Small details cheap to change — names, levels, the cases chosen | What is kept for ever and costly to reverse — the shape of facts, addresses, formats, promises of compatibility |
| Fixing stale text and consistency | Security, privacy, law |
| **The inner structure of the code**, as long as the conformance suites and the system's tests are unchanged and pass (D-293) | A choice that trades one value for another — flexibility against safety |
| Matters left to implementation that are **numbers** (limits, lengths of time, frequencies, sizes), from their evidence — a prototype, a measure | **The visual design and interaction** — judged by looking at a prototype |
| **The exact writing of a form whose principle is fixed** | **The content of base modules** |
| Heuristics, and small details cheap to change | Changing a decision the system's owner took; a proposal to the standard; budget and order of work |
| | Accounts, money, anything made public, anything pushed to a branch that is not a working branch |
| | **Whenever the coding agent is unsure, or the sources conflict — unsure counts as important** |

*(D-392)* **The content of the base modules is approved before its code:** the coding agent writes each part in the specification's repository and shows it to the system's owner as cards and examples in the words of the business; the code of the birth package that uses it is written only after the system's owner approves it.

**Safeguards:**

1. **Check against the sources before deciding alone**, not after being asked.
2. What the coding agent decides alone is **recorded in full** — with an ID in the specification or the guide, its line in `log.md` marked **"decided by Claude"**, committed — so that it can be traced and undone.
3. **Every message to the system's owner lists "what I decided alone"**, one line each, so that any can be refused.
4. **At most three decisions for the system's owner per message**, each as: the question, the options, the recommendation with a short reason, and the consequence. A long analysis only when asked.
5. Where the line between small and important is unclear, the system's owner says so and this table is sharpened.

## 4. Change control

**The specification changes first; the code follows** (D-292). Nothing is decided in silence.

| What is found | Its path |
|---|---|
| **The specification is wrong** — a contradiction, something that cannot be built as written | A finding → brought to the system's owner (or decided alone, by §3) → the specification changed and tagged → **only then the code** |
| **The specification is silent** about a behaviour | The same |
| **A matter left to implementation is ready** ([its list](specification/implementation/2-stages.md#matters-decided-at-implementation)) | Its evidence — a prototype, a measure → a decision recorded where the matter belongs. **Decided before the work of the stage that needs it starts**; a coding agent that meets one undecided stops and reports it |
| **Something about the standard** | `standard-findings.md` of the specification's repository, then the standard's own gate of findings |
| **A new idea** | The list *out of scope* in §1 of the specification — **never into the stage under way** |
| **An update of a library** | Reviewed by a separate session ([the reviewer](.claude/agents/library-update-reviewer.md)); its report attached to the request to merge (D-329) |
| **A sample of the system's suites changed or added** | A change to the specification — the same path |

- **A finding parks only the part it touches**; other work goes on, and the parked part is shown in the README (D-293).
- **Findings are kept in the specification**, as open questions under **Open** of the section that will answer them; this repository links to them (D-293).
- **Recording a decision in the specification's repository** follows its own rules: the text with its ID, one line in `log.md`, `python tools/check.py` clean, a commit. Then a new tag (`v1.0.1`, `v1.0.2`, …), and this repository moves its submodule to it in the change of code that follows (D-383).
- **Before recording, say what will be recorded and where**, beside the decisions, so that the system's owner approves both at once; approving that list is the request to record. Record **only what was approved — and then record it fully**, without a further request.
- **When a new decision changes an earlier text, fix the earlier text at once**, in every file that states it.

## 5. Working with the system's owner

1. **The conversation is in Indonesian; documents and code are in English.**
2. **Plain language and a simple structure**: short sentences, small tables, one idea at a time. A misunderstanding on either side is costly.
3. **No document codes in the conversation** — no decision, question, component, or rule IDs. Use names; the codes belong in the documents.
4. **Validate the system's owner's statements critically against the sources.** Say plainly where a statement holds and where it does not; do not simply agree.
5. **When asked to check or analyse, only check and analyse.** Report in the conversation; do not write it into the documents.
6. **Stay on the topic under way.** A question that belongs elsewhere is pointed out, not pursued.
7. **Judge everything critically, the coding agent's own proposals too.** Do not trust the standard or a prototype fully; look for holes actively.
8. **Results, not code.** A report shows what can be tried and what the tests say, in the words of the business.

## 6. Git, branches, and merging

*(D-382.)*

| | |
|---|---|
| **The account** | **For now, the system's owner's account** on the repository's host. The host cannot tell the coding agent from the system's owner, so the rules below rest on this file — keep them exactly |
| **Working branches** | Named `stage-N/<topic>`. The coding agent pushes them and opens requests to merge **without asking each time** |
| **The main branch** | Protected: a change only through a request to merge, never by a push. **Only the system's owner merges**, from the report. **The coding agent never merges, never approves, never pushes to `main`, never changes a protection** — even though the account could |
| **A request to merge** | Carries its report: the part of the specification it implements and its version; what changed, in the words of the business; the tests run and their results; what was decided alone; the libraries added or updated, with the reviewer's report. **Short and readable without the code** |
| **The specification's repository** | Changes are committed locally; **pushed and tagged only with the system's owner's approval** — it is public |
| **Commits** | Small, each with a message that names what it holds; the decisions it follows named by ID. **The author's e-mail is the host's private "noreply" address**, never a personal one (D-387) |

**Never without the system's owner's approval:** making anything public, creating an account or a service, spending money, pushing to `main` of any repository, changing the settings of the repository's host.

## 7. Secrets, keys, and the sheet

- **No secret in any repository** — no private key, PIN, passphrase, token, password, or the content of a vault. CI's working key lives only in the CI service's encrypted secrets.
- **For now every key is in software** (D-385), encrypted with a passphrase. **The system's owner makes the keys on their own machine, from a script of this repository; the coding agent never sees a passphrase or a private key**, and never asks for one.
- **What is made and cannot be made again is recorded when it is made**, on **the sheet** (D-315): what was made, where every copy is kept, who knows, how to restore. **Never a secret.** The sheet names places and people, so **it is kept by the system's owner, outside every public repository**; the coding agent prepares its text.
- **The cloud (D-390):** the coding agent works in the preview's AWS account only as the user `uniti-agent` (every service, but not users, permissions, or the account's settings), signed in by the system's owner with `aws login` — short-lived credentials, never a stored access key. **It asks before making anything that spends the credit or is public.** Never the root user; never joining an organisation (it would end the free plan). A file of credentials found in a working folder is moved out unread and the system's owner told.
- The keys and who holds them: [the guide, operations](specification/implementation/4-operations.md#keys-and-releases). The format of every signature: [§5 releases](specification/spec/5-technology.md#releases).

## 8. Names that will change

**The name of the organisation on the repository's host is not final.** It and every address derived from it are written **in one file only** (D-384); scripts, CI, and the recipe of installation read them from there, and a server reads the address of builds from a setting the recipe writes — never from the code. The submodules use relative addresses (D-383). **Never write the organisation's name, or an address that holds it, anywhere else.**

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
- **A door is a public module `door_<number>`** of the door crate, numbered as in the component's "Its doors"; another component uses it by the path `<name>::door_<number>`, and lists it in `[[uses]]`.
- The shared folder is `shared/`, with a manifest of its own. **The program** that assembles the components is `uniti/`, and build tools are under `tools/`: neither is a component, and both use only door crates.
- A crossing is made only by its judge: the kernel's door 1 by the write gate, the graph's door 49 by the module lifecycle, the evaluator's answering doors never by the doors in, the doors out, or presentation.

## 10. Practice of coding

*(D-335.)* Guidance for the coding agents, not behaviour.

- **Short files; one crate, one purpose.** Each crate explained in its own documentation, with a link to its part of the specification.
- **Tests beside the code.** The tests that define "correct" are the standard's conformance cases, the system's conformance suites, and the mechanical tests each build sheet lists (D-03, D-132) — **as few as possible, and mostly mechanical**; no separate test projects.
- **Codes of errors from [the catalogue](specification/spec/4-cross-cutting.md#the-catalogue-of-codes)** only; a new code is a change to the specification.
- **The technical log** as the specification's [§4, what the operator sees](specification/spec/4-cross-cutting.md#what-the-operator-sees).
- **Strict formatting and lints**, run by themselves; **no unchecked (`unsafe`) code without a written reason**.
- **No cryptography of our own** — no primitive or protocol written anew (D-222).
- **Libraries** under [the rules of libraries](specification/implementation/1-technology.md#libraries): versions locked, sources copied into the repository, licences and advisories checked at every build; every direct library in the list of libraries with its reason; a new version only after the waiting period.
- **Text files end lines with LF**, so that scripts run on Linux.

## 11. Agents of their own

In [`.claude/agents/`](.claude/agents/):

| Agent | Does |
|---|---|
| [`library-update-reviewer`](.claude/agents/library-update-reviewer.md) | Reviews an update of a library by a fixed list; its report is attached to the request to merge (D-329) |
| [`outside-agent-test-runner`](.claude/agents/outside-agent-test-runner.md) | Runs the outside agent's test for a stage's capability (D-326, D-327) |
| [`spec-findings-writer`](.claude/agents/spec-findings-writer.md) | Writes a finding into the specification as an open question, for a decision — never decides it (D-292, D-293) |

**Hooks** — formatting, checks, and the checker of manifests run by themselves — are added with the first code they check.
