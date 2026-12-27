# C12 — Read gate — for building

*In short:* how the read gate ([C12 — Read gate](../../../specification/spec/3-components/c12-read-gate.md)) is built: the build sheet, what each stage builds of it, and when each door is first built. What the read gate does and promises — its doors among them — is in [its specification](../../../specification/spec/3-components/c12-read-gate.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Fourteen doors — to the doors in, presentation, identity, the write gate, the doors out, the module lifecycle, and the person who approves an export: [its doors](../../../specification/spec/3-components/c12-read-gate.md#its-doors) (D-352) |
| **Doors it uses** | **The evaluator (C3)**, doors 1, 2, 4, 5, 6 — ask, trace and explanation, compute a frozen rule (the conditions of read rules, D-355; the content of a message, "does the condition still hold", the content of a document issued, D-354), when may this change ("valid until …"), run examples ([C3 doors](../../../specification/spec/3-components/c3-evaluator.md#the-evaluators-doors)); C12 alone calls door 1 and 2. **The graph (C2)**, doors 13, 21, 31, 33, 34, 35, 44 — whether the reader is an agent (B-10), the condition behind a proposal, outgoing mappings, the effective read rules per readable thing, a workflow's read limits, personal marks and "opened only when named" and file properties, what a free question may read; *D-355:* door 1, the module set at a position; doors 45 and 46, the map and cards for agents, released by it ([C2 doors](../../../specification/spec/3-components/c2-model-store/03-doors.md)). **The kernel (C1)**, doors 6, 7, 8, 10 — the stream of changes for an export, attachments and their holders, rejections, who refers to this entity; *D-364:* 11, search by written values; 12, actions by actor or kind; 13, the kernel's state — whether it is an example kernel, whether writing is open ([C1 doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors)). **Identity (C7):** the reader — the answer of its door 1, carried by the doors in (D-172; [C7](../../../specification/spec/3-components/c7-identity.md#its-doors)). **Reactions and clock (C5)**, door 1: the time of reading, when its caller gives none (D-368) ([C5](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors)) |
| **What it keeps** | **The record of releases** of personal values, per organisation, in its folder ([C1 physical form](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form)) — not facts; read through a concept of the base module System; kept at erasure and unless a period is set (D-228, D-229); goes with an export. **Verdicts only within one request** (D-185). Read rules are not its own: content in the graph |
| **Kinds of action or forms it owns** | Kinds of action: none stated. **The form of a read rule** and its example of the kind `sees`, written in [the graph's format](../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-read-rule) (D-181, D-186). In the configuration layer (D-84, D-186): the concept of the record of releases, in the base module System, and the default rule opening the organisation's own entity to its members |
| **Codes of refusal** | `closed`; `closed_while_computing`, with C3; *D-368:* `not_issued`, with C13 ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)). The reasons of a closed answer in an example: `no_opening`, `closed_by`, `not_there`, `floor` ([the format](../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)) |
| **Stages** ([§6](../2-stages.md#stages)) | **1** — the parts of the read gate that the birth package's permissions need (D-322); **2** — read rules in full, both layers (D-322); **8** — the load test, in which its speed is measured (D-185), and export verified. Messages out, **4**; documents issued, **7**; the record of releases written from **1**, read in **8** (D-354), by presentation from **7** (D-355); per door: [its doors](../../../specification/spec/3-components/c12-read-gate.md#its-doors) |
| **Tests** | The eight cases of the [closing](../../../specification/spec/3-components/c12-read-gate.md#closing); the correctness of read rules by the system's conformance suite (D-132, D-135) — the six documents of its conformance suite, with their examples of the kind `sees` ([the format](../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-example-of-a-read-rule-sees)); its speed in the load test of the whole system ([§6](../3-testing.md#speed-and-load)) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c12-read-gate.md#its-doors) (D-352), derived from [stages](../2-stages.md#stages) with [what stage 1 takes from later stages](../2-stages.md#what-stage-1-takes-from-later-stages) (D-350); no new decision.

| # | Door | First built in stage |
|---|---|---|
|  | ***Readings*** |  |
| 1 | **Release a reading** | **1** — the floor, the record of releases (D-350); *D-355:* reading one entity, a list of a concept, what refers to an entity, the schema per reader, and the model through the meta view for the navigation; rules judged over recorded values, layer 1 only; search only for picking a reference, by the searchable text properties (D-198), through the kernel's door 11 (D-364); an agent in a chat with no workflow (D-180, F-66); the time of reading taken from its caller, presentation's one instant per page (D-368); **2** — read rules in full, both layers (D-322); free questions, named readings, layer 2, and `closed_while_computing` (D-355); search in full, **7** (D-355); the readings of actions through the kernel's door 12, **3** (D-364); the reasons of a closed answer on an example kernel — with the runs of `sees` (D-355); for `shows` and the preview of a view's example, **5** (D-365); the other kinds of reading in the stage of their capability ([§6 Stages](../2-stages.md#stages), D-354) |
| 2 | **The schema of the doors per reader** | **1** — the API and MCP generated, an agent reading through MCP (D-322) |
| 3 | **Release a file** | **1** (D-354) |
| 4 | **Filter an answer to a writer, or a rejection record** | **1** — the answer to a writer, with the write gate's stages (D-322); the door "rejections", **3** (D-354); "would be rejected now" for presentation, **3** (D-368), and for identity's confirmation page, **1** (D-375, F-65) |
|  | ***To the components inside*** |  |
| 5 | **The impact report** | **5** — installing with its reports (D-322) |
| 6 | **The confirmation page** | **1** — one act (D-341), and one proposal, whole (F-65); **3** — a list (D-280) |
| 7 | **The handover list** | **3** — ending a login (D-343); it grows with the stages |
| 8 | **A passkey's name** | **1** — passkeys (D-343) |
| 9 | **Is this entity there for this agent** | **3** — agents and workflows at the gate (D-322); *F-62:* **1** for an agent in a chat with no workflow, to whom an entity is there where it is there for its person |
|  | ***Messages and documents out*** |  |
| 10 | **The recipient and address of a decision to send** | **4** — the doors out (D-322); for examples `message_out`, **4** (D-365) |
| 11 | **The content of a decision to send** | **4** — the doors out (D-322); for examples `message_out`, **4** (D-365) |
| 12 | **The content of a document issued** | **7** — documents issued (D-322) |
|  | ***Whole items and the record*** |  |
| 13 | **Hand over an export** | **8** — export verified (D-322); "give a person their data", **8** (D-354) |
| 14 | **Read the record of releases** | Written from **1** (D-350); read, **8** (D-354) — *D-355:* by presentation from **7**, the recipients of a document; by the others from **8** |

## By stage

- *From [its doors](../../../specification/spec/3-components/c12-read-gate.md#its-doors), door 6:* on the page of "erase a person", its recipients are read by identity through door 14 from stage 8 (D-355).
- The stage 3 named at door 9 is a stage of the write gate's checks — behaviour, not a stage of building.
- *B-10, F-42:* **as built in slice 1 of stage 1:** `judge/` — `judge.rs`, one reader at one time, with the rules of the set installed now (the graph's door 33) and their conditions computed by the evaluator's door 4; `reading.rs`, what is released, of an entity and of a list; `releases.rs`, the record of releases. Its tests: the examples `sees` of the specification (`door/tests/sees.rs`), what they do not say on a module of our own (`door/tests/ward.rs`: two concepts, a condition that fails, what is personal only then or only now, whose a value is that another carries), and Budi read by a colleague, an administrator, himself, and one from outside (`components/c10-module-lifecycle/door/tests/read.rs`). *F-66:* `task.rs`, for whom an agent reads; its test, `agent_reads.rs` beside that one.
