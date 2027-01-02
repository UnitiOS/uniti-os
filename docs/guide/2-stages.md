# Building in stages

*In short:* v1 is built through [stages](#stages) 0 – 8 cut by capability, each a vertical slice through every layer; stage 1 takes a thin part of some later components, and the format of the data is frozen at the end of stage 8, only when its gates pass (D-317, D-320 – D-322, D-350). The stages are laid in [a frame](#the-frame-of-implementation) of two environments, a preview and production, and four phases (D-318). The code keeps the specification's components, checked in CI through [manifests](#component-manifests) (D-323 – D-325, D-352). The matters the specification leaves to implementation are [listed](#matters-decided-at-implementation), each with its evidence and its stage.

## Thin first

*(B-38)* **The order of building since 2 January 2027.** Every capability is built thin and usable, then made better in steps; [the stages](#stages) stay as the list of all that v1 holds, and no longer as the order.

| Round | What the system's owner can do at its end | Taken from stage |
|---|---|---|
| **1. Built-in modules, and installing** | Installs a module in an organisation that already runs, and uses it: people, items, payments, tasks | 1, 5 |
| **2. The Studio** | Makes a module of their own, arranges how it looks, and then has their own AI make one; installs it, changes it again ([B-41](../decisions.md)) | 5 |
| **3. Answers** | Sees computed values, asks why, corrects what was recorded | 1, 2 |
| **4. Noticing and acting** | Is told what falls due; the AI proposes what to do next | 3, 4 |
| **5. Anticipating, and documents** | Asks "what if", and issues one document | 6, 7 |

After round 5, what hinders the system's owner most is made better; then comes Community OS. What thin means, and what is not loosened: [the rules of work, §13](../../CLAUDE.md#13-thin-first).

## Stages

*(D-320)* **Stages cut by capability, each a vertical slice.** Every stage adds one capability of the system — Remember; Understand, Answer & Explain; Act; Notice; Learn and build; Anticipate — and **cuts through every layer**: the kernel, the gates, the evaluator, the doors of API and MCP, the shell, and agents; each layer built only as far as that capability needs. *Why:* the seams between components are found from the first stage; progress is seen and tried in the preview; every stage ends with the example of its capability from [§1](../../specification/spec/1-scope.md#when-v1-is-done), criterion 7. *Not chosen:* by component, the foundation first — tidy for coding agents, but nothing seen for long and the seams found last; by the needs of Community OS — quick to it, but the order of one case. *B-5:* **within stage 1 too, a thin path through every layer comes first** — an organisation born, one person recorded and read back, by tests and then in the shell —, and the components are completed after it; *B-6:* in [six slices](#stage-1-in-slices).

*(D-321)* **The core of v1 is every stage, 1 – 8 (D-322), before the format of the data is frozen** (D-317) and Community OS is built (phase 2). After it remains only the insurer's scale in full. The checker of the manifests runs from stage 1 (D-325), and the outside agent's test is run in every stage and whole in stage 8 (D-327) — neither after the core. *Why:* freezing is the costliest decision; the forms are frozen only after every one has been built — presentation and documents the newest and least tried. *Not chosen:* only what Community OS uses before freezing, presentation and documents after it — Community OS sooner, but a change those forms ask of a frozen one would be a new version for ever.

*(D-322)* **The stages.** Stage 0 is phase 0, stages 1 – 8 the core of v1. Each stage builds every layer only as far as its capability needs — stage 1 already holds the parts of the evaluator, the read gate, and installing that the birth package's permissions need.

| Stage | Capability | Scope | Done when |
|---|---|---|---|
| **0** | Preparing — phase 0 | The repository and minimal CI; **the repository of the specification public, its content checked first, and the coding agents' environment** (D-334, D-335); **the root key, CI's working key, and *D-371:* the key of the home of the base modules made** — *D-385:* in software —, with their sheet (D-315); the server from the recipe — *D-386:* on a local virtual machine; the front page, prepared, put on line with the domain | A server installed from nothing; a signed build installs itself — *D-386:* on a local virtual machine standing for the preview, the build fetched from the repository's host |
| **1** | **Remember** | The kernel — the journal, the value store, two times, corrections ([C1](../../specification/spec/3-components/c1-kernel/README.md)); the graph's compiler and the birth package ([C2](../../specification/spec/3-components/c2-model-store/README.md)); the write gate's stages ([C4](../../specification/spec/3-components/c4-write-gate.md)); the API and MCP generated ([C6](../../specification/spec/3-components/c6-doors-in.md)); founding — unregistered in the preview (D-312) —, *D-379:* recording a person ("record a person" in System), invitations, passkeys, agents' login ([C7](../../specification/spec/3-components/c7-identity.md)); **the confirmation page for one act** (D-341), so that an invitation is confirmed and a person approves an agent's writing at once ([C7](../../specification/spec/3-components/c7-identity.md#a-persons-own-door), [C4](../../specification/spec/3-components/c4-write-gate.md#who-acts-and-approval)); the shell with the generated base ([C14](../../specification/spec/3-components/c14-web-shell.md), [C13 part D](../../specification/spec/3-components/c13-presentation/04-generated-base.md)) | The standard's conformance cases with no calculation rule pass; **a person records and reads in the shell, and an agent on an outside platform reads and writes through MCP**; reading at two times |
| **2** | **Understand, Answer & Explain** | Calculation rules and constraints at all three levels and beyond; traces and explanations; free questions and their limit of cost; yes/no questions; kept values ([C3](../../specification/spec/3-components/c3-evaluator.md)); read rules in full, both layers ([C12](../../specification/spec/3-components/c12-read-gate.md)) | **The standard's conformance at all three levels** ([§1](../../specification/spec/1-scope.md#when-v1-is-done), criterion 1); every answer carries its trace, or a reason for what cannot be computed |
| **3** | **Act** | Approval later and in advance (approval at once is already in stage 1, D-341); one confirmation for a list (D-280); proposals; agents and workflows at the gate; special actions ([C4](../../specification/spec/3-components/c4-write-gate.md)); "my list"; the confirmation page for a list (D-280) ([C7](../../specification/spec/3-components/c7-identity.md#a-persons-own-door)) | An agent writes through the gate with an approver; a proposal ends in an approval |
| **4** | **Notice** | Reactions and the clock; gathering and waking agents ([C5](../../specification/spec/3-components/c5-reactions-and-clock.md)); the doors out, HTTP and e-mail, delivering once ([C11](../../specification/spec/3-components/c11-doors-out.md)); messages from outside ([C6](../../specification/spec/3-components/c6-doors-in.md#messages-from-outside)) | Reactions fire from data and from time (criterion 4); a proposal → an approval → a reaction that continues the work; delivering once holds through a crash |
| **5** | **Learn and build** | The module lifecycle in full — drafts, freezing, quality, installing with its reports, packages, signatures ([C10](../../specification/spec/3-components/c10-module-lifecycle.md)); *D-364:* test kernels; certificates of name and statements of recovery (D-312, D-319); the Studio; the learning loop; the door to fetch a package; **what the Studio's own views need of view modules** (D-354) — each layer only as far as its capability needs (D-322); the rest of view modules stays in stage 7 | Criterion 6; an agent drafts through the Studio, a person freezes, and the change takes effect only then; a package moves between installations, checked offline |
| **6** | **Anticipate** | A future *T*; scenario kernels; what-if; a preview with a chosen module set ([C3](../../specification/spec/3-components/c3-evaluator.md#anticipating-and-testing), [C1](../../specification/spec/3-components/c1-kernel/02-boundaries-and-life-cycle.md#kinds-of-kernel)) | Scenarios never mix with real facts |
| **7** | **Presentation and documents** | View modules and extensions — *B-6:* but the pattern *list* of a view module, in stage 1; formatted text; clauses and pointers; documents issued as PDF/A; evidence; preferences and the locked signals not built in stage 1 — *D-370:* stage 1 builds those the generated base shows, "closed to you", "cannot be computed", the control of time, the card's own label (D-249, D-266); the design system in full; MCP Apps ([C13](../../specification/spec/3-components/c13-presentation/README.md), [C14](../../specification/spec/3-components/c14-web-shell.md)); *D-372:* **the form `navigation` and its examples `navigates`**, its samples brought in ([the conformance suites by stage](#the-conformance-suites-by-stage)) — before it, the navigation by default | **Criteria 9 and 10:** the organisation's work done through the shell; a document issued and produced again exactly |
| **8** | **Hardening and freezing** | The tests of reliability; the load test at Nusantara's size and the targets of D-243; many organisations on one server; export and relocation verified; erasure and retention; observability ([C1](../../specification/spec/3-components/c1-kernel/05-physical-form.md), [§4](../../specification/spec/4-cross-cutting.md)); **the outside agent's test in full** (D-326) | **The gates of D-317 pass → the format frozen**; the outside agent's test passes (D-327) **→ the core of v1 done** |

**In every stage:**

- CI green; the standard's conformance cases and the examples of the system's forms pass **for everything the stage built** (D-03, D-132), and the mechanical tests its components list.
- It runs on the preview — *D-386:* on a local installation until the preview is opened —, and **the system's owner tries it from its results**, not its code (D-293). The outside agent reaches it through an MCP client on the same machine.
- **The example of its capability is content only** (criterion 7), written by agents, checked by the system's owner in the words of the business (D-128).
- Findings go through [change control](3-testing.md#change-control); a finding parks only the part it touches.
- **The outside agent's test runs its part** for the capability the stage adds; whole in stage 8 ([the outside agent's test](3-testing.md#the-outside-agents-test), D-326).
- The load map is measured from stage 1 (step 3 of [speed and load](3-testing.md#speed-and-load) grows with the stages).
- Whatever cannot be made again is recorded on its sheet when made (D-315).
- *Where each matter decided at implementation is taken:* the column "Stage" of [its list](#matters-decided-at-implementation).

### What stage 1 takes from later stages

*(D-350)* **Stage 1 builds a thin part of some components before their own stage**, because the birth package already holds formulas — the constraint that one administrator always remains, the rights, the default read rules, *D-370:* the generated base's lists and the default navigation — and because the write gate and the read gate read the time from the clock. Each part is only what stage 1's capability needs; the rest stays in its stage.

| Component | Built in stage 1, ahead of its own stage | Why |
|---|---|---|
| [C3](../../specification/spec/3-components/c3-evaluator.md) | Doors 1, 3, 4, 6, 11 and 14; the rule language as far as the birth package's constraints, rights, default read rules, *D-370:* the generated base's lists and the default navigation need. *F-80:* reading the meta view, in stage 5 | The birth package's formulas; identity's acts (D-344); conformance |
| [C4](../../specification/spec/3-components/c4-write-gate.md) | A proposal approved at once on the confirmation page (approval later and in advance stays in stage 3); the birth action and the actions of an example kernel (D-41, D-88); "check only", its limit of rate in stage 3 | Founding; D-341; conformance |
| [C5](../../specification/spec/3-components/c5-reactions-and-clock.md) | Its door crate with **the instant of each kernel's one clock** — its door 1 ([C5](../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors)) — the real clock for main and test kernels, the clock set by the steps for example kernels (D-88, D-188); the ticks, reactions and gathering stay in stage 4 | The write gate's recorded time; the read gate's time of reading |
| [C10](../../specification/spec/3-components/c10-module-lifecycle.md) | The set resolver; planning a kernel's birth; the birth package brought into the local store — shipped inside the signed release; *D-371:* **every version of `uniti-base` frozen at build time with its freeze record and signed with the key of the home of the base modules** ([operations](4-operations.md#keys-and-releases)), and **the birth package trusted by that signature from stage 1**, checked with its certificate by the root alone ([§5](../../specification/spec/5-technology.md#the-chain-of-signatures)); the bare birth of an example kernel. *D-364 – D-366:* the birth of a kernel for main and example kernels, preparing an example's kernel, and the runner of examples by the route of each kind built so far ([C10](../../specification/spec/3-components/c10-module-lifecycle.md#its-doors), doors 2 – 4); the birth package stored through the graph's door 49 | D-322; founding; conformance |
| [C12](../../specification/spec/3-components/c12-read-gate.md) | Rules over recorded values; the floor; the record of releases of personal values, written before the answer leaves; *F-62:* door 9, for an agent in a chat | Every release of a personal value is recorded (D-179); an agent's proposal is checked when it is made (D-201) |
| [C2](../../specification/spec/3-components/c2-model-store/README.md) | *F-80:* the meta view of a set, moved to stage 5 | Its first readers come there |

**Conformance in stage 1** is driven by a harness in CI: for each example, the module lifecycle makes a bare example kernel and *D-365:* **its runner of examples runs it, through the door of each kind** ([C10](../../specification/spec/3-components/c10-module-lifecycle.md#its-doors), door 4; [the system's suites](../../specification/spec/conformance/README.md)) — in stage 1 the evaluator's door 6 for compute, accept, and reject; the standard's cases enter through the translator from its notation (D-127, D-135) — *D-370:* **a build tool, never product code**, read by CI from the repository of the specification at its locked version, as the conformance cases are (D-334; [C2 — for building](components/c2-model-store.md#the-compiler-inside)). The harness drives the runner of examples of [C10](../../specification/spec/3-components/c10-module-lifecycle.md#freezing) in stage 1 (D-350, D-355).

### Stage 1 in slices

*(B-6)* **What remains of stage 1 is built in six slices; in each, every component grows as far as the slice needs.**

| Slice | What is built | Done when |
|---|---|---|
| **0. The seams** | What components ask of each other, those that call both ways first; the form of the page description | The seams of slices 1 and 2 are written, and those the specification leaves open tried on a small example |
| **1. Born and remembered** | Formulas over facts, the write gate, the read gate, the clock, the set resolver, the birth of an organisation | By tests: an organisation is born, Budi is recorded, a member reads him, an outsider does not |
| **2. Shown** | Presentation, the shell, the generated base, one small view module | The module changes, the page changes, the shell does not. The reader is an example person, on the local machine only |
| **3. Who you are** | Founding, login, passkeys, invitations, the confirmation page | A real person records and reads through the shell |
| **4. An agent** | The API and MCP, agents' login, approval at once; *B-29:* a small example module with nothing personal, its content approved first | An agent proposes, a person approves, it is recorded |
| **5. Whole** | *B-28:* in three parts, each with a report of its own; what a text leaves to "slice 5" is in one of them | Stage 1 is done, as [the stages](#stages) say |
| **5a. Corrections and files** | Corrections, retractions, and files through the doors, who may open a file, and for a proposal's how long it is held and kept, decided first (F-5, F-61); a page at another time; how a fact writes a unit; the organisation's time zone corrected; "check only" while a form is typed; what is left of the kernel for stage 1 | A person corrects what was recorded, attaches a file, and reads a page as it was known before |
| **5b. The base modules' own pages** | *B-11:* the view module of the base modules, its sample pages approved first; the order of a list, and what else it needs of lists; the check of accessibility | Their pages are drawn by it, the shell unchanged |
| **5c. Frozen and tried** | The runner of examples, and the examples of the base modules; what the review left to decide before freezing; the birth package frozen and signed; the outside agent's test | The rest of stage 1's "done when" holds |

1. **A seam is agreed before what stands behind it is built.**
2. **A slice ends with something that runs**, not with a component.
3. **What a slice leaves out on purpose is written down**, in the [README](../../README.md#stage-1--remember).

### The seams of stage 1

*(B-7)* **What each door is given and answers is in the specification, "Its doors"**; here is only what the code adds. Components are built on each other in this order, each using those before it: **kernel, model store, evaluator, clock, read gate, write gate, presentation, module lifecycle, identity, doors out, doors in**; the program assembles them.

| Seam | How it goes | First in slice |
|---|---|---|
| **Which module set a kernel uses** | Asked through `model_store::door_1`, answered by the module lifecycle; the caller is handed the resolver. No set before the birth — never confused with a kernel that cannot be read | 1 |
| **The kernel** | Opened by the program, one lock for each, lent to the doors: to the write gate for writing, to the others for reading | 1 |
| **The time** | The clock's door 1, read once for a request or a page, and passed on | 1 |
| **The birth action** | Submitted by the module lifecycle to the write gate as any action, with the set it installs, since the kernel has none yet | 1 |
| **Checking and storing** | The write gate asks the evaluator at position *N*, and adds to the kernel under "follows *N*"; another action in between, it checks again | 1 |
| **The reader** | An entity, carried by every call of the read gate. In slice 2 an example person, named by the program; from slice 3, identity's | 1 |
| **The structure of a view** | The graph's door 48 gives the views of a set and the structure of the generated base; presentation makes both into one form of a view before asking for any content | 2 |
| **The page description** | `components/c13-presentation/page/`, and its samples, which the shell's tests render ([F-35](../findings.md)) | 2 |

The calls that go the other way in stages 4 and 5 are listed in `tools/manifest-check/test_callers.py`, and decided before the work of their stage.

### The conformance suites by stage

The system's suites ([`spec/conformance/`](../../specification/spec/conformance/README.md), D-351) enter CI from the stage that builds their form. **The stage that first builds a form brings its samples in line before it is done**, as part of its work — the debts listed with the suites.

| Folder | First built in stage | Its debt brought in line by stage |
|---|---|---|
| `module-text/` | 1 — reading, there and back, and the fingerprint; its example of calculation from 2 | — |
| `module-text/system/` | 1 | — |
| `module-text/rules/` | 2 | — |
| `module-text/read/` | 1, in full by 2 — its outgoing mappings and examples `message_out` from 4 | 1 |
| `module-text/workflows/` | 3 | 3 |
| `module-text/reactions/` | 4 | 4 |
| `module-text/mappings/` | 4 | 4 |
| *D-372:* samples of `navigation` — none yet | 7 | 7 |

*D-370:* **a document's examples run from the stage that builds their kind** ([C10](../../specification/spec/3-components/c10-module-lifecycle.md#its-doors), door 4): the outgoing mappings and the examples `message_out` in `read/demo.clinic` and `read/nusantara.pricing` from stage 4. In stage 1, `module-text/` means reading, there and back, and the fingerprint ([the shape](../../specification/spec/3-components/c2-model-store/02-shape.md#module-text), guard 4); its calculation example runs from stage 2.

### The order of preparing

*(D-338)* **The order of preparing**, so that the trial credit of the cloud, lost 90 days after signing up ([explore: running](../../specification/explore/running.md)), is spent on building:

| When | What |
|---|---|
| **Before stage 0, during the closing** | *D-385:* no hardware security keys for now; Google for Startups applied for; the lasting domain checked, and bought if chosen, to keep the name — used from phase 3 |
| **The start of stage 0** | The repository of implementation, the rule of merging, minimal CI; the repository of the specification public, its content checked first (D-334); the coding agents' environment (D-335); the root key, CI's working key, and *D-371:* the key of the home of the base modules, with their sheet (D-315) — *D-385:* in software |
| **The end of stage 0** | *D-386:* **The recipe tried on a local virtual machine**, and a signed build installed there by itself, fetched from the repository's host — *D-390:* then the same on **the cloud's one VM** |
| **When the preview is opened to others** | *D-386:* **a temporary domain** — not tied to a stage — and the front page put on line; *D-390:* the account of the cloud is already open, its VM made at the end of stage 0 |
| **Pushed and used** | Code pushed from the first day of stage 0, every merge a signed build; *D-386:* **each stage tried on a local installation until the preview is opened**; then the preview used by invitation |

*Stated openly:* stages 1 – 8 will outlast 90 days; the recipe makes moving to a small rented server, or to startup credits, a matter of hours. The preview and production keep **two domains**, so that their passkeys stay apart.

*(D-386)* **The cloud and the domain apart from the stages.** Until the preview is opened to others, Uniti runs on a local machine and the repository's host alone.

| | |
|---|---|
| **Stage 0** | Done on **a local virtual machine standing for the preview**: installed from nothing by the recipe, then a signed build fetched from the repository's host and installed by itself |
| **Every stage** | Tried by the system's owner on a local installation; **the outside agent reaches it through an MCP client on the same machine**, as an outside platform does; passkeys work on `localhost` |
| **The cloud and a temporary domain** | Taken **when the preview is opened to others** — not at a stage |
| **Stated openly** | An MCP client that runs on a platform's own servers cannot reach a local machine; if one is needed before the preview, a tunnel serves |
| *Why* | No account and no money are needed until someone else uses Uniti; the trial credit's 90 days start only then |
| *Not chosen* | The account of the cloud at the end of stage 0 and the domain at its start (D-338) — paid for, and the credit's days spent, before anyone uses the preview |

*(D-390)* **The cloud: AWS, its credit already running.** Google Cloud's credit was not granted; the system's owner's AWS account was opened before stage 0, on AWS's free plan, which **ends about three months from stage 0** — its exact date on the sheet.

| | |
|---|---|
| **What it holds** | **One plain VM** from the recipe, at the end of stage 0 (D-386's local try first): a small machine (2 vCPU, 2 GB), raised when a stage needs it; a budget alert; nothing of one cloud only (D-120) |
| **Where** | The cheapest region, and of those the nearest to the system's owner; the front page is static and served to the world, so its region does not matter |
| **The front page and the domain** | Later, **outside the cloud**: the domain bought from a registrar apart, so that it outlives the account; the front page on free static hosting (D-306) |
| **The coding agents' access** | **A user of their own in the account, signed in from the system's owner's machine** by the CLI's console login — short-lived credentials, never a stored key; **every service, but not users, permissions, or the account's settings** (joining an organisation would end the free plan); ended by the system's owner at any time. The agents ask before making anything that spends the credit or is public (as D-335) |
| **When the free plan ends** | Its account closes unless moved to a paid plan; **the system's owner chooses a few weeks before**: a paid plan, or the recipe on a local machine or a small rented server — a matter of hours |
| *Why* | The credit's days are already running; spent on the preview's VM, they are not lost |
| *Not chosen* | Waiting until the preview is opened (D-386) — the credit would end unused. The front page on the same account — it would close with the free plan |

## The frame of implementation

*(D-318)* **Two environments and four phases**, from [explore: running](../../specification/explore/running.md#the-plan); the [stages](#stages) are laid in this frame.

| Environment | When | Nature |
|---|---|---|
| **Preview** | During the staged implementation | Live, its progress visible; **may be reset until the format of the data is frozen** (D-317), each reset announced; a demonstration kernel apart, reset regularly |
| **Production** | From the end of the core of v1 | The kernel of Uniti, Community OS's home — **never reset**; it is the kernel born in the preview, **moved by a verified relocation**, not built again |

| Phase | What | Done when |
|---|---|---|
| **0. Preparing** | Before the first line of code: the repository and CI, one plain server — *D-386:* a local virtual machine —, the recipe of installation, the front page prepared | A new server is installed from nothing by the recipe |
| **1. The preview live** | *D-386:* From when the cloud and the domain are taken — until then the same on a local installation, with no one invited:  every build installed by pull on the preview (D-305, D-306); the shell, the birth modules, agents by MCP; by invitation only | A change visible within minutes; an agent reads and writes |
| **2. Community OS built in the preview** | After the core of v1: **the format of the data frozen** (D-317); the kernel of Uniti born, with its certificate of name (D-316); Community OS built as modules through the Studio; a few early contributors; every lack found back to the specification through change control | One community module born from a contributor other than the system's owner |
| **3. Moving to production** | Two machines and a backup outside them; the kernel of Uniti relocated, its chain and fingerprint verified; the lasting domain; opened to fewer than 100 people, **by invitation handed over by hand** | **The milestone reached** |

- **No front door of signing up through Community OS in v1** (D-318): open sign-up comes after the milestone, and invitations are handed over by hand; so the bridge from Community OS to the operator's door of founding (D-311) is not designed now.
- *(D-376)* **No organisation lives before Community OS.** Community OS is built in the preview after the core of v1 (phase 2) and is the home of community modules, with their views, before production opens (phase 3); the specification has no mechanism for a time before it ([§2](../../specification/spec/2-architecture.md#community-oss-place-and-owner-names)). **In the preview, stages 1 – 8:** the community modules the tests need are signed by the preview's working key (D-305; [operations](4-operations.md#keys-and-releases)) and go with its reset (D-317).
- *(D-316)* **The kernel of Uniti is founded with its certificate already in the preview**, since it moves to production by relocation ([explore: running](../../specification/explore/running.md#the-plan)), which an unregistered organisation cannot do ([§2](../../specification/spec/2-architecture.md#community-oss-place-and-owner-names)). So the key that signs names exists from its birth.

*(D-317)* **The point of freezing the format of the data.** Root question: **from when must every change of format be a new version, the old carried for ever — and what must be known before?**

| | |
|---|---|
| **What freezing means** | Not that nothing changes: **from that point the promises of versions bind** — a record of the journal carries its format's version, old ones read for ever (D-153); form versions and their contracts never change (D-233, D-234); exports read by every release; the fixed doors and the catalogue only grow; addresses and owner names fixed — the base modules' owner, `uniti-base`, among them, so its name is final by then (D-342). **Before it, the preview may be reset** and any format changed. Derived storage, the shell's look, and the inner structure of the code are never frozen |
| **When** | **At the end of the core of v1, before the kernel of Uniti is born** — since that kernel moves to production with the same journal unchanged (D-58) |
| **Its gates** — the format is declared stable only when | (1) **the standard's conformance at all three levels and the examples of the system's forms pass**; (2) **the tests of reliability that can reopen the technology of storage pass** — cutting the power, crashes, replication (D-151); (3) **the load test at Nusantara's size passes**. Until then, freezing waits |
| **Stated openly** | **The insurer's scale in full is not a gate** — it needs a large machine and is due only before v1 is offered to a large organisation (D-124). If it fails and the technology of storage is reopened (D-151), the kernel of Uniti is converted — costly, possible |
| *Not chosen* | The end of the core with no gates — simplest, but the tests that can reopen storage might run after it; at the move to production — the kernel of Uniti could not be relocated as it is, and the contributors' work of phase 2 lost or migrated; from the first stage — every early mistake carried for ever as an old version |

## Component manifests

*(D-323)* Root question: **must the code follow the specification's components, or is that split only for people?** **At the level of components, yes; inside one, no.** The guarantees of the system rest on the boundaries between components — only the write gate writes facts, only the read gate lets meaning out, doors carry and never judge (I-B2, I-B4) — so the code keeps them; inside a component the coding agents split as they judge best (D-293).

| | |
|---|---|
| **One component** | **One folder of the repository, named after the component in the specification, holding one or more crates** — a crate is a package of code with many files, not one file |
| **Its door crate** | **Exactly one crate of the folder is its door: the only part other components may use.** It links the component's section of the specification, so that an agent goes from the specification to the code and back |
| **Inside** | The other crates are free: split as small as is sensible, using each other freely. **The inner map is derived from the code** and needs no manifest |
| **Between components** | **Only through the door crate.** The Rust compiler refuses a use not declared as a dependency; the checker refuses one not in the manifest (D-325) |
| **The shared folder** | One, for types of data and helpers only: **no doors, no reach outside** — no files, no tables, no network — and it uses no component |
| **The shell** | One TypeScript package; it reaches the server **only through the doors** (I-B5) and uses no server code. A component with a part in the browser keeps that part in a folder of the same name inside the package |
| **The rules of coding practice** | The length of files, documentation per crate, patterns of tests: **guidance for the agents, not behaviour** — placed in the coding agents' environment ([handing over](5-handing-over.md#the-coding-agents-environment), D-335) |
| *Not chosen* | One component, one crate — large crates, slow to compile, hard to navigate; components split or merged by the agents — freer, but the map leaves the specification and the boundaries the guarantees rest on cannot be checked by a machine |

*(D-324)* **The manifest: one per component, a file in its folder**, stating what the checker and the map of Community OS need (D-10; [§2](../../specification/spec/2-architecture.md#component-declarations)):

1. **Its role** in one sentence, and its section of the specification.
2. **The doors it offers** — each door of its door crate.
3. **The doors of other components it uses.**
4. **The crossing it judges, if any** — facts in, the model in, meaning out (I-B4) — so that "only the judge makes a crossing" ([§2, main paths](../../specification/spec/2-architecture.md#main-paths), rule 6) can be checked.
5. **The content addresses it relies on** (D-84), as few as possible.
6. **Its reach outside the process:** files, tables of storage, the network.

*(D-352)* **The doors a component offers are written as a numbered table** — *D-361, D-367:* **in the component's specification, "Its doors"**, each door with its callers, what is given and what is answered; **the stage that first builds each door in its build sheet**, "When each door is first built" — for every component, the write gate, the doors in, and the module lifecycle among them. A door that another component's text calls is listed by its owner. *Why:* in the tests of readiness, the seams were where agents most had to guess. *Not chosen:* the agents of each stage writing them into the manifests — two agents could give one door two shapes.

*(D-394)* **The file: `component.toml`**, in the component's folder — TOML, read by the checker and by Community OS's reader of the repository alike. Its keys are the six of D-324: `role` and `specification` (1); `[[offers]]`, one per door of the door crate, with its number and name as in "Its doors" (2); `[[uses]]`, each the component and the door numbers (3); `judges`, one of `facts-in`, `model-in`, `meaning-out`, or none (4); `addresses`, the content addresses (5); `[reach]`, with `files`, `tables`, and `network` (6). The shared folder has one too, its `reach` empty and its `uses` none. *Why:* TOML is already the format of the repository's own settings (`Cargo.toml`), read by people and machines with no new tool. *Not chosen:* JSON — no comments; YAML — easy to write wrongly.

*(D-325)* **The checker in CI compares each manifest with the code**, and refuses a mismatch with a named reason, in the style of a refusal code:

| It refuses | Example |
|---|---|
| A use of another component **not through its door crate** | A crate of C5 reaching an inner crate of C1 |
| A use **not in the manifest**, or a use listed and not made | C11 calling the evaluator without declaring it |
| A door **offered and not listed**, or listed and not offered; *B-4:* one the specification does not number or name so | — |
| *B-4:* **A door called by a component the specification does not name among its callers**, or by the program | Presentation reading facts at the kernel's door 2 |
| *B-4:* **Anything to call outside the doors** of a door crate, and a handle given out with its methods | `kernel.add(…)` by one who only holds the kernel |
| *B-4:* **A use that hides what it takes** | `use kernel as k`, `use kernel::*` |
| *B-4:* **A content address** in the code and not in the manifest, or listed and not named | — |
| **A crossing made by a component that is not its judge** | Any component but C4 calling the kernel's door to write; any but C12 calling the evaluator's answering doors for an outside asker (D-107) |
| **A reach outside not declared** | A component opening a table or a network connection its manifest does not name; the shared folder reaching outside at all |
| **The shell using server code**, or a server address other than the doors | — |

**It runs from stage 1**, as the first components are made; a refusal fails CI like a failed test. Community OS derives its map from the manifests and the code ([§2](../../specification/spec/2-architecture.md#component-declarations)). *B-4:* it reads the code's words, not its text: comments, texts, and what is only for tests are set apart, and every import opened. The program is held to the doors it may call, not to a reach: it is no component. **It tells an honest author of a mistake; it is no wall** against a use hidden on purpose — a name made by a macro, an address put together from pieces, a call made through an interface that another hands over. *Not chosen:* after the core of v1 — a boundary crossed in the stages found only at the end, when it is costly to undo.

The checker is **a build tool, not part of the running system**: it compares component declarations with the code ([§2, component declarations](../../specification/spec/2-architecture.md#component-declarations), D-325).

## Matters decided at implementation

**Some matters get a surer answer from a prototype or a measure than on paper** — numbers, the visual design and interaction, the exact writing of a form whose principle is fixed, heuristics. The specification lists them as [not fixed by it](../../specification/spec/6-targets-and-conformance.md#not-fixed-by-this-specification). **They are decided at implementation, never left to a coding agent:** each is recorded as a decision, through [change control](3-testing.md#change-control) — *D-399:* a finding if it can be observed from outside, otherwise a decision about building. *D-370:* **each is decided before the work of the stage that needs it starts**; a coding agent that meets one undecided stops and reports it through change control (D-292). **Their list, kept here until each is decided** — what, the evidence it needs, and the stage that takes it:

| Matter | From | Evidence | Stage *(D-322)* |
|---|---|---|---|
| The exact grammar of the writing of formatted text | [C13 text](../../specification/spec/3-components/c13-presentation/03-text.md#formatted-text) (D-259) | Tests over examples of prose | 7 |
| The limit of size for every value of text — its number, which must fit a document's text (D-274) | [C13 text](../../specification/spec/3-components/c13-presentation/03-text.md#formatted-text) (D-259); [C13 evidence](../../specification/spec/3-components/c13-presentation/07-documents-issued.md#evidence) | A measure | 7 |
| How an imported file is split into clauses | [C13 text](../../specification/spec/3-components/c13-presentation/03-text.md#import-and-proof) (D-264) | Tests over real policies and circulars | 7 |
| The limit of rate of "check only" while typing; the most items in one confirmation of a list | [C13 meeting the gates](../../specification/spec/3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates) (D-279, D-280) | A prototype and a measure | 3 |
| The heuristics of the generated base — default order and labels | [C13 part D](../../specification/spec/3-components/c13-presentation/04-generated-base.md#the-generated-base) | A prototype | 1 |
| The targets of speed for a view | [C13 part I](../../specification/spec/3-components/c13-presentation/09-channels.md#channels) | A measure | 8 |
| The details of interaction and the visual design | [C13 part J](../../specification/spec/3-components/c13-presentation/10-design-system.md#the-design-system) | A prototype, judged by the system's owner by looking | 1, then every stage |
| The life of a confirmation under WCAG's rule of timing | [§5 the web shell](../../specification/spec/5-technology.md#the-web-shell) (D-309) | WCAG 2.2.1 — *decided:* [F-52](../findings.md) | 3; needed since 1 |
| Making the build reproducible, so that a release is built twice with equal fingerprints | [Keys and releases](4-operations.md#keys-and-releases) (D-308) | A release built on two machines | 8 |
| The waiting period of a recovery by the registry | [C7](../../specification/spec/3-components/c7-identity.md#the-life-of-an-identity) (D-319) | Long enough to be seen and cancelled, short enough for a locked-out organisation | 5 |
| The exact form of the page description, versioned with the shell (D-347) | [C13 concept](../../specification/spec/3-components/c13-presentation/01-concept.md), point 3 (D-252) | The examples of the generated base rendered — *first form:* [F-35](../findings.md) | 1 |
| The provider of the store of backups off the machine, and its country | [Operations](4-operations.md#unitis-own-installations) (D-330) | Checked before buying | *D-393:* before phase 2 |
| How often recovery from a backup is tried again automatically | [Operations](4-operations.md#unitis-own-installations) (D-330) | A measure of the time a recovery takes | 8 |
| The content of the base modules — the parts of their kinds of action, identity's among them — written with the birth package; their addresses final before freezing (D-342, D-343). *D-370:* written with the birth package, **before stage 1's coding of the birth package begins**; a first content only as far as stage 1's capability needs, grown by each stage; *D-392:* written by Claude here, as findings, and approved by the system's owner before its code (D-358) | [C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md) | The examples of the system's forms (D-132) | 1, then as each stage needs |
| Whether a document issued must also be PDF/UA, and how, with PDF/A | [§5 documents issued](../../specification/spec/5-technology.md#documents-issued) (D-302) | What the law asks of accessible documents; what Typst supports then | 7 |
| The shape of the operator's webhook call; how often another installation's health is watched (D-354) | [C11](../../specification/spec/3-components/c11-doors-out.md#its-doors), doors 7, 8 | — | 8 |
| Who brings in a statement of recovery (D-354) | [C7](../../specification/spec/3-components/c7-identity.md#its-doors), door 14 (D-319) | — | 5 |
| What tells the doors in that a page changed — the push of "this page changed" (D-354) | [C13](../../specification/spec/3-components/c13-presentation/01-concept.md#its-doors) (D-279) | — | 7 |
| The answers of sending a package, a draft or an offer, and what fetching the items waiting in Community OS is given (D-354) | [C11](../../specification/spec/3-components/c11-doors-out.md#its-doors), doors 1, 2, 4 | The interface of Community OS | 5 |
| Which component carries an export to the person's own door (D-354) | [C12](../../specification/spec/3-components/c12-read-gate.md#its-doors), door 13 | — | 8 |
| The closed list of schemes of `body_signature` — of signing a body, at least one with a shared secret over a time and the body (D-355) | [C7](../../specification/spec/3-components/c7-identity.md#agents-and-outside-systems), point 4; [C11 channels](../../specification/spec/3-components/c11-doors-out.md#channels-and-the-shape-of-a-call), point 2 | The schemes of the outside systems of the examples | 4 |
