# Handing over

*In short:* this file holds how the specification reaches the coding agents who build v1. The specification is one clean edition, made in place: it states only what holds now, and its history stays in the log and in git (D-333, D-336); its build-ready edition adds one place per topic, build sheets, a list of the system's terms, and ways of reading per stage (D-339). Every component passes a test of readiness by a fresh agent before the closing (D-340). The repository of implementation reaches the specification at a locked version (D-334), and the coding agents work in an environment of their own, kept in that repository (D-335).

## Handing over to implementation

Root question: **how do the coding agents read a specification of about 227,000 words in 47 files, carrying its own history, without mistaking an old text for the one in force?**

**Who builds v1:** coding agents implement it, with the system's owner as supervisor, through tests and results, not reading the code; the specification must be usable by them. **A consideration, not a binding limit.** What it suggests: languages and tools that are widely known; as few separate systems to run as possible; specifications and tests sharp enough for an agent to check itself — the standard's conformance cases and reference calculator above all. Used in weighing the language (D-123), and in the judge of the system's own forms: examples in the words of the business, which the system's owner can check (D-128).

*(D-333)* **A clean edition, made in place.** **One specification**, cleaned before the closing: its text states only what holds now; **the history stays in [`log.md`](../../specification/log.md) and in git**.

| | |
|---|---|
| **Taken out** | "Changed by …, before …"; struck texts; chains of "widened by"; the history in lines of status |
| **Kept** | **The numbers of decisions**, so that the reasons are found in the log; **a short *Why* and *Not chosen***, so that an agent does not "improve" toward a design already rejected; the tables of cases tested, as examples of acceptance |
| **When** | **Before the closing**, so that its blind paper test reads the clean edition and shows that cleaning changed no meaning |
| *Not chosen* | An edition apart for the agents — two copies that would part; the text left as it is — agents reading old texts beside the new |

*(D-334)* **How the repository of implementation reaches the specification.**

- **The specification and the standard are referred to from the repository of implementation at a locked version**; every change of the code names the version of the specification it implements.
- **CI reads the examples and the conformance cases from there**, never from a copy.
- **The agents of implementation read `spec/`, this guide, and the standard.** `log.md`, `explore/`, `appendix/`, and `test/` are background, opened only to find a reason.
- *(D-383)* **The locked version is a tag.** The repository of implementation holds the specification and the standard as git submodules, each at a tag, their addresses relative, so that no name of the organisation on the repository's host is written in them. ~~Every change that lands in the specification or this guide is tagged~~ *Changed by D-399:* **the specification is tagged when the findings of a stage are folded in** — `v1.1` after stage 1, `v1.2` after stage 2, and so on; `v1.0.6` is the specification without this guide. This guide is no longer part of it. The repository of implementation moves its lock to a new tag in its own next change.
- **The repository of the specification is public from stage 0**, since the repository of code and its free CI are public (D-299) and contributors need the reasons too; **its content checked once before it is opened**.

*(D-337)* **Fit for coding agents and for readers outside.** The coding agents are its main users; others will read it to follow Uniti's progress or to understand it. **One specification with two ways in** — what helps a person understand also helps an agent choose what to read:

| Part | Holds |
|---|---|
| **The README as the front door** | Uniti in plain words; one diagram of the components; the status of the specification; a link to the progress of implementation; **two ways of reading** — for people and for agents |
| **"In short" at the head of every file** | Three to five sentences: what the file holds and its main decisions — written with the cleaning of each file |
| **A few diagrams in Mermaid** | The components and the crossings; the main paths; the stages — shown as pictures by the repository's host, read as text by agents |
| **The folders of background labelled** | `log.md`, `explore/`, `appendix/`, `test/` marked as background, not specification |
| **The progress of implementation** | Kept in one place, the README of the repository of implementation; the specification links to it |

The README and the diagrams are made after the cleaning, before the closing. *Not chosen now:* a site of documentation apart — the Markdown on the repository's host suffices; a site can be added later without changing the content.

## The coding agents' environment

*(D-335)* **The coding agents' environment for implementation**, written in stage 0 as files of the repository of implementation, not of the specification — so that it may be improved without changing the specification. Only its principles are here:

| Part | Holds |
|---|---|
| **Rules of work** (the file of rules the agents load in every session) | Every piece of work names its part of the specification (D-292); a finding is recorded and approved before the code, never decided in silence (D-399); the line is behaviour (D-293); components, door crates, and manifests (D-323 – D-325); testing (D-03, D-132); **who decides which matter** — kept there, not in the specification (D-358) |
| **Practice of coding** | Short files; one crate, one purpose; each crate explained, with a link to its part of the specification; tests beside the code; codes of errors from [the catalogue](../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes); the technical log as [§4](../../specification/spec/4-cross-cutting.md#what-the-operator-sees); strict formatting and lints; no unchecked code without a reason |
| **Hooks** | Formatting, checks, and the checker of manifests run by themselves |
| **Agents of their own** | The reviewer of an update of a library (D-329); the runner of the outside agent's test (D-326); the writer of findings — *D-399:* into [the findings](../findings.md) of this repository |

*(D-382)* **The coding agents' account and the rule of merging.**

| | |
|---|---|
| **The account** | **For now, the coding agents work under the system's owner's account** on the repository's host; an account of their own may come later, with a team |
| **The main branch protected** | A change reaches it **only through a request to merge**, never by a push, also for administrators; no push by force |
| **Who merges** | **Only the system's owner**, from the request's report. **The coding agents never merge** — a rule of work, since under one account the host cannot tell them apart |
| **Branches** | The coding agents push their working branches and open requests to merge on their own |
| **Stated openly** | Under one account the host cannot stop an agent from merging; the rule rests on the rules of work, and every merge is seen in the history of the repository |
| *Not chosen now* | A machine account of the agents' own, the rule kept by the host — one more account to keep; every push waiting for the system's owner — slow |

*(D-387)* **Commits carry the private address the repository's host gives** (its "noreply" address), never a personal e-mail, in every repository of Uniti from 11 Dec 2026. Earlier commits of the specification's repository are left as they are: rewriting a public history breaks its tags and every copy taken.

## The rules of the clean edition

*(D-336)* **The rules of the clean edition.** **Also taken out:** the discussion plans of every file and their comparisons with the plan — the history of the work, not the behaviour of the system. **How it is made:** a pilot on one file ([C7](../../specification/spec/3-components/c7-identity.md)), seen by the system's owner so that the rules are fixed; then **one agent per file**, by the same rules; **checked by a machine per file** — the numbers of decisions and questions and the rule IDs of the standard equal before and after, save those inside struck texts, which are reported; the links whole — and every difference read.

*(D-339)* **The build-ready edition.** The content can be implemented, but the files are shaped by the decisions and their history, not by what an agent builds; so the cleaning also does the following:

| # | Adds | Why |
|---|---|---|
| A | **One topic, one place within a file:** the decisions of a closing or of a later part folded into the sections they change; the closing reduced to a line, its marker kept | A rule left in a closing is missed by an agent building the section it changes |
| B | **A build sheet for every component**, derived from its text, never a new decision: the doors it offers and uses, what it keeps, the kinds of action it owns, the codes of refusal it gives, the stages that build it, and its tests | The contract an agent needs, and the draft of its manifest (D-324) |
| C | **A list of the system's own terms** in [§2](../../specification/spec/2-architecture.md#the-systems-own-terms), and of the terms of building in [this guide](README.md#terms) | The standard has a glossary; the system's terms are defined only where they arose |
| D | **Ways of reading per stage**, for agents, in the README (D-337) | An agent at a stage reads what that stage needs |

## Readiness tests

**A test of readiness first, on [C7](../../specification/spec/3-components/c7-identity.md):** restructured by A and B of D-339, then **a fresh agent plans its implementation for stage 1, writes its manifest, and lists what it cannot answer from the documents**; the number and kind of its questions measure readiness, before the other files.

*(D-340)* **A test of readiness for every component:** **after the cleaning of each component, a fresh agent runs the same test**; **the questions that block building are answered before the closing**, the ambiguous ones made clear, those of inner structure left to the agents (D-293). *Why:* on C7 the test found seven questions that block building and eight that are ambiguous, many at the seams between components and between stages, which the blind paper tests, tracing stories, do not reach.
