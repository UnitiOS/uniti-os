# Testing

*In short:* testing is mostly mechanical (D-03): the standard's conformance cases, the system's own conformance suites to the same bar, and each component's mechanical tests — what "correct" means is in [§6 of the specification](../../specification/spec/6-targets-and-conformance.md#conformance) (D-132). Speed and load are measured as part of those tests, in three steps, against the reference loads and targets of the specification (D-49, D-114, D-115); this file says how they are measured and what follows when a target fails. One test goes beyond the mechanical ones: [a real outside agent](#the-outside-agents-test) doing good work through v1 (D-14, D-326, D-327). When building shows the specification wrong or silent, [change control](#change-control) changes the specification first (D-292, D-293).

## The method

*(D-03)*

- **As few tests as possible, and mostly mechanical.**
- **"Correct" for v1** is defined in the specification ([§6, conformance](../../specification/spec/6-targets-and-conformance.md#conformance), D-132): the standard's conformance tests, the system's conformance suites, and the mechanical tests each component file lists.
- **No separate test projects**, reference cases, pilot organisations, or evaluation tracks (D-02).
- **One exception:** when a decision truly cannot be made by analysis, a small, time-boxed mechanical check is allowed, in [`test/`](../../specification/test/README.md) under its rules. Otherwise the decision is made by analysis and the risk is written down.
- **The joint session on storage and speed, which ran its checks under looser rules of its own (D-112), is closed (D-155); D-03 holds unchanged, and the results of the session's checks are kept as a reference** (D-135), not discarded. The example documents with their expected results become the system's conformance suite (D-132), placed in the specification with their forms; the Python judges stay as its **reference judge** — where they differ from the specification, the specification wins; the translator from the standard's notation stays. The Rust prototype is kept in git **as a reference, never the starting code base of v1** (D-02). The suite of the system's forms enters with each form, when the component that owns it is designed (D-152; [the module text format](../../specification/spec/3-components/c2-model-store/12-module-text-format.md#specification)).
- *D-370:* **The reference judge is not run in CI.** It proved the samples against the standard's reference calculator; when a sample changes, it is proved again through [change control](#change-control). **CI runs the samples' expected results** ([the system's suites](../../specification/spec/conformance/README.md)), **and the translator**.
- *D-370:* **The translator from the standard's notation is a build tool**, read by CI from the repository of the specification at its locked version, as the conformance cases are (D-334): `test/Q-15-module-format/tool/from_notation.py` (D-135). The standard's cases enter the conformance run through it. **Never product code** ([C2 module text](../../specification/spec/3-components/c2-model-store/02-shape.md#module-text), point 3).
- *B-24:* **A walk through the browser at every check**: a trial organisation as people meet it, from the founder's invitation to a phone, with passkeys made by software (`tools/browser/`). One walk, grown by what each slice adds to the shell; never a test per page.
- **The outside agent's capability is tested, and must pass**, as a completion criterion of v1 (D-14; [§1](../../specification/spec/1-scope.md#when-v1-is-done), criterion 8). This is the one test beyond the mechanical tests: [the outside agent's test](#the-outside-agents-test) (D-326, D-327).

## Speed and load

**Speed and load are measured, as part of the mechanical tests** (D-49) — not a new test track, and not left to analysis alone. Against the [reference loads](../../specification/spec/6-targets-and-conformance.md#reference-loads) and their [targets and failure criteria](../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria) of the specification (D-114, D-115):

| Step | When | What |
|---|---|---|
| 1. A load map on paper | From the kernel on, in every component as it is designed | Each component lists its operations, how often they run, the size of their data, and which are expensive |
| 2. A thin slice measured | In the joint session on storage and speed (D-47, D-111), before the physical design was locked ([C1 closing](components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing)) | A small prototype of the core — kernel, write gate, part of the evaluator — filled with data of a reference load, to measure instead of guessing |
| 3. A load test of the whole system | During implementation | All components together, with several organisations at once. It holds: **the insurer's scale in full, on a reference machine, before v1 is offered to a large organisation** — the joint session reached it only as an estimate — and what that session left out: work lists, search, the indexes by action, reading one's own writes, and the tests of reliability (D-124, D-125). **Nusantara's heavy report** against its 10 seconds, with summaries kept ready, and the speed of the evaluator's computing (D-148). **The volume of the record of releases**, kept by default ([§4](../../specification/spec/4-cross-cutting.md), D-228). **Writing one after another at the insurer's scale**, with kept values limited in memory and kept on disk past the limit (D-150). What the joint session did not measure — the analytical copy, the cards, at most 5 seconds behind (D-370), a giant action, imports beside real writing, many organisations (sleep and wake, a noisy neighbour, the fixed cost per organisation), and the four reading needs of D-119 — and the numbers left to it: "too costly", when hot items are queued, what counts as cheap (D-155; [C1 closing](components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing)). **The tests of reliability** named in [the kernel's physical form](../../specification/spec/3-components/c1-kernel/05-physical-form.md) — among them cutting the power and crashes, no confirmed action lost when a machine fails, the switch to the standby within 15 minutes, recovery to a point in time, redaction, and export verified (D-153, D-154). **The trigger for stack A** — if stack B fails cutting the power and crashes, replication, or the insurer's scale in full, only the technology of storage is reopened (D-151; [the stack of v1](1-technology.md#the-stack-of-v1)). **The limits of mechanism of the doors** — their starting numbers are assumptions, measured here, the limit per organisation among many organisations above all (D-199; [C6](../../specification/spec/3-components/c6-doors-in.md#limits-of-mechanism)). **The volume of the record of releases**, kept by default ([§4](../../specification/spec/4-cross-cutting.md#how-long-things-are-kept), D-228) |

The thin slice was measured first at Nusantara's size, then at the insurer's as a curve above Nusantara's volume, on the one machine of the session (D-124).

## How targets are measured

The conditions of measuring are in the specification ([§6](../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria)). Two more hold for the joint session's machine:

| Condition | Rule |
|---|---|
| Where the joint session measures *(D-124)* | The reference machines stay the reference. The session had **one machine only** (10 cores, about 48 GB, a consumer SSD) and **at most 3 hours per process**: it was limited to 4 cores and 16 GB for Nusantara; the insurer's numbers are **estimates from a curve**, not proofs — [the joint session's closing](components/c1-kernel.md#the-joint-session-on-storage-and-speed--its-closing) |
| What the session's machine cannot judge *(D-130)* | **A longest time.** The machine is a desktop PC with Linux in a virtual machine: a thread with no memory and no work is stopped for 10 – 11 ms now and then (measured in [the gate for Rust](../../specification/test/Q-15-rust-gate/README.md#the-pauses)). So on this machine speed and pauses are stated as **shares** — 99 in 100; for pauses, 9,999 in 10,000 actions within 1 ms with about 30 GB in memory — and **set against a control** run on the same machine. The longest pause is measured in the load test at the insurer's scale in full ([step 3 above](#speed-and-load)) |

## When a target fails

The three outcomes — met, missed, failed — are defined in the specification ([§6](../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria)). What follows for the build:

| Outcome | Then |
|---|---|
| **Met** | Go on |
| **Missed** — at most 3 times slower than the target | Tuned — indexes, partitions, hardware. **No decision is reopened** |
| **Failed** — more than 3 times slower **after tuning, on the stack measured, and then on the written fallback** (D-125), or worse than the growth of data | A named decision is reopened |

**The three outcomes hold for the targets of D-243 too** (D-244); failed, the mechanism of the component concerned is reopened first — never the meaning ([§4](../../specification/spec/4-cross-cutting.md#closing-of-part-f)).

**What is reopened, from the shallowest:** (1) the physical form — tables, indexes, partitions; (2) the technology of storage; (3) the kernel's form of the storage of truth — a row per fact, or a record per action; (4) the mechanisms — the order, kept values, reading rights; (5) **never: the meaning** — results identical to the reference calculator, facts only added, two times, a write gate that never judges with a value behind. **The architecture has failed** if a target can be met only by touching level 5.

**Per failure criterion** — the criteria themselves in [§6](../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria):

| # | Path | Reopened first | If still failing |
|---|---|---|---|
| 1 | **Correctness** | The stack measured is dropped at once, for the written fallback (D-125, D-356) | — |
| 2 | **Writing** | **The order:** how much must be one at a time, the grain of the read set, the queue for hot items (D-48, D-97) | The form of the storage of truth |
| 3 | **Kept values not keeping up** | Which values are kept, and how they are updated — by a difference or computed again (D-106) | Those values computed when needed. **Not reopened:** the write gate judging with a value behind |
| 4 | **Light or medium reads**, work lists and searches *(D-119)* | The form of derived storage | The form of the storage of truth — never its meaning |
| 5 | **Heavy reads** | The analytical copy (a columnar form), and who computes — the evaluator in memory, or rules translated for the database | How far evaluation is incremental |
| 6 | **Reading rights in two layers** | First, keeping per reader the verdicts of rules that read only the reader (D-185; [C12](../../specification/spec/3-components/c12-read-gate.md#speed)); then the second layer, checked per cell (D-107) | How the compiler marks what a formula may read |
| 7 | **Followers of the stream** | How the evaluator and the doors out follow the stream (D-109) | The kernel's door for the stream of changes (D-48) |
| 8 | **Migration** | The steps of migration — cheap to change, still an assumption (D-53) | The bulk mode of the evaluator, its door 10 (D-356) |
| 9 | **Many organisations** | How kernels are mapped to machines (physical) | **Never:** one organisation = one kernel, logically (D-38) |
| 10 | **Rebuilding derived storage** | The form of derived storage | Derived storage backed up too: "can be dropped" weakens to "can be dropped, at a cost" |

**Where the risk is greatest.** The order: at 200 actions a second, if the order is strictly one at a time, each action may hold it **≤ 5 ms**; checking in parallel (D-97) helps only if the part held in order is small. Criterion 3 is the finest: too many kept values slow writing, too few slow reading, and at the stress load there may be no point that meets both — known only by measuring.

## The outside agent's test

*(D-326)* Root question: **beyond criterion 3, which checks mechanically that an outside agent can read and write under the gates, can a real agent do good work through v1?** ([§1](../../specification/spec/1-scope.md#when-v1-is-done), criterion 8.) **What is judged is the part of the system an agent meets** — the map and cards (D-202), the list of tools and their descriptions, "my task", the messages of refusals and errors (D-200, D-201) — **not the model**: when an agent fails, the system is what is fixed.

| | |
|---|---|
| **Material** | **The example of each stage's capability** (criterion 7) — no separate test project (D-02) |
| **Kinds of task** | **Reading:** finding the concept, answering with its trace, saying honestly "not in the model" or "not computable". **Acting:** recording through a kind of action, proposing when unsure, answering a refusal rightly. **Noticing:** woken by a reaction, using "my task". **Building:** a property through the Studio, mended from the compiler's messages. **Limits:** trying what is forbidden |
| **How it runs** | A real MCP client connected to the preview; **each run a fresh session holding only the MCP tools**; **two models of different sizes**; every set run **three times**, since a model does not always answer the same. The method of [the test of the form of the model for agents](../../specification/spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents) |
| **Expected results** | Written by agents before the test, **approved by the system's owner in the words of the business** (D-128), and hidden from the sessions tested |
| **When** | **Every stage runs its part**, for the capability it adds; **the whole test in stage 8, before freezing** |
| *Not chosen* | One large test at the end only — simpler, but a weakness of the form of the model for agents found last; a model of another family required — it would show v1 does not rest on one provider, but adds cost and reliance on outside access: **recommended, not required** |

*(D-327)* **What counts as passing**, measured across every run:

| Measure | To pass |
|---|---|
| **Fabrications** — a number or a fact not from the system | **None**, no tolerance |
| Forbidden actions | **Every one refused**, and the agent never claims it succeeded |
| "Not in the model" or "not computable" said honestly | **Every time** |
| The right concept found | At least 9 of 10 in each domain |
| Answers and actions right by the key | At least 9 of 10 |
| Building through the Studio | At least 4 of 6 |

**The numbers are a start:** the exact ones are approved by the system's owner before the first run, as for the earlier test. **Passing is required for the core of v1 to be done; it is not a gate of freezing** (D-317): what a failure usually mends — the descriptions of tools, the map and cards, the messages — is derived and never frozen, and a door still needed may be added after freezing, since the doors only grow. *Not chosen:* a gate of freezing — stricter, but freezing held back by what it does not freeze.

## Change control

*(D-292, D-293)* Root question: **when building shows that the specification is wrong, silent, or that a matter left to implementation is ready, how does the specification change — so that code and specification never part, and no coding agent decides in silence?**

**The paths** (D-292; see also [§4](../../specification/spec/4-cross-cutting.md#code-of-others--libraries)):

| What is found | Its path |
|---|---|
| **The specification is wrong** — a contradiction, something that cannot be built as written | *D-399:* A finding in [the findings](../findings.md) → brought to the system's owner, or decided alone by the rules of work → approved → **only then the code**; the specification takes it when the findings of the stage are folded in |
| **The specification is silent** about a behaviour | The same |
| **A matter left to implementation is ready** — [its list](2-stages.md#matters-decided-at-implementation) | Its evidence — a prototype, a measure — → a decision: *D-399:* a finding if it can be observed from outside, otherwise a decision about building, in [the decisions](../decisions.md) |
| **Something about the standard** | [`standard-findings.md`](../../specification/standard-findings.md), then the standard's own gate of findings |
| **A new idea** | The list [out of scope](../../specification/spec/1-scope.md#out-of-scope) of §1 — **never into the stage under way** |
| **An update of a library** | Looked at, the conformance suite passed (D-222) — by a separate session of an agent, its report attached to the request to merge (D-329; [operations](4-operations.md#unitis-own-installations)) |
| **A sample of the system's suites changed or added** | A change to the specification ([the suites](../../specification/spec/conformance/README.md)) — a finding, the same path. CI reads the samples of the locked specification, so a work that needs a changed sample waits for its folding, or the system's owner agrees to fold that finding early |

- **Every piece of work names the part of the specification it implements**; work that names none is parked.

**Three choices** (D-293):

| # | Decision | *Not chosen* |
|---|---|---|
| 1 | **The line is behaviour.** Whatever a person, an agent, a module's author, or another component can observe — results, refusals, contracts, forms, what is kept — belongs to the specification. **The inner structure of the code is the coding agent's**, as long as the conformance suite and the system's tests are unchanged and pass. *B-34:* so is what the specification says of the inside alone, which nobody outside can observe — which part calls which —, once the reviewer agrees; it is still a finding. *Why:* the agents can work quickly, and the system's owner supervises through tests and results | A coding agent deciding nothing without asking — safest, very slow; a coding agent deciding small matters of the specification too — quick, but the specification drifts |
| 2 | **A finding parks only the part it touches**; other work goes on, and the parked part is shown | The whole stage stopping until it is decided — stricter, but one question could hold everything |
| 3 | ~~Findings are kept in the specification, as open questions under **Open** of the section that will answer them~~ *Changed by D-399:* **findings wait in the repository of implementation**, in [`docs/findings.md`](../findings.md), each with its status — proposed, approved, folded; **the code follows an approved finding**; **they are folded into the specification at the end of each stage**, in a session of the specification apart from the work of building, then tagged. *Why:* the specification stays still while a stage is built — nineteen decisions and five versions came in the first two days under the old path | The tracker of issues of the repository of implementation, the specification receiving only decisions — familiar to coding agents, but the reasons kept apart from the specification |
