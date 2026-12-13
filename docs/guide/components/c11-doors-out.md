# C11 — Doors out — for building

*In short:* how the doors out ([C11 — Doors out](../../../specification/spec/3-components/c11-doors-out.md)) are built: the build sheet, what each stage builds of them, when each door is first built, and the matters left to implementation. What the doors out do and promise — their doors among them — is in [their specification](../../../specification/spec/3-components/c11-doors-out.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Twelve numbered doors — to the module lifecycle, to the installation, and to the operator; delivering and waking an agent are read from the facts, not called: [its doors](../../../specification/spec/3-components/c11-doors-out.md#its-doors) |
| **Doors it uses** | **The evaluator (C3)**, door 13: the decisions to send recorded since its position, and those before with no result; *D-354:* the releases and cancels of held messages, and whether the kernel is open for writing; *D-355:* answered per kernel, its kind stated, with the count of the local day so far for each mapping with a ceiling, and a workflow's wake mapping; door 4, its settings, at the position it acts at (D-354) ([C3](../../../specification/spec/3-components/c3-evaluator.md#the-evaluators-doors)). **The graph (C2)**, door 31: the whole outgoing mapping — every part, `http`, `safe_to_send_again`, `ceiling`, `answer`, and `proof` included (D-355); *D-355:* door 1, the module set at the decision's position ([C2 doors](../../../specification/spec/3-components/c2-model-store/03-doors.md#doors), D-81, D-110). **The clock (C5)**, door 1, the instant ([C5](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors); D-188, every "now" in a kernel read from its one clock) — for giving up after 24 hours and the waits between tries ([delivering once](../../../specification/spec/3-components/c11-doors-out.md#delivering-once), point 2). **The read gate (C12)**, doors 10 and 11: the recipient and address, then the content of a decision, released at the position of the decision (D-110, D-184; [C12](../../../specification/spec/3-components/c12-read-gate.md#its-doors)); door 10 also for the recipients of door 6 (D-354) — *D-355:* the administrators of an organisation and their addresses. **Identity (C7)**, doors 3 – 5: a secret of the vault for one call; the token of a woken agent's task; the fingerprint of what was sent, computed by identity (D-354) ([C7](../../../specification/spec/3-components/c7-identity.md#its-doors)). **The write gate (C4):** submit — the result of sending, the system as actor (D-94), its request key derived from the decision's identity (D-355). **The doors in (C6):** an answer on the same call, recorded apart (D-197) — *D-367:* their door 2, "carry an answer into an action" ([C6](../../../specification/spec/3-components/c6-doors-in.md#its-doors)). **Outside:** HTTP; SMTP to the organisation's sending service; the installation's sending service for the system's own e-mails (D-245). Never the kernel (D-48) |
| **What it keeps** | Only the state of a mechanism: how far it has run; its attempts, in a technical log (D-22); the notes "attempt started", in the organisation's folder, not backed up, not copied to the standby (D-211); a queue per destination (D-213). **Never** the content of a message, a personal value, or a secret (D-208, point 4). The operator's opened addresses, certificates, and limits are kept in the installation's settings, not in a kernel (D-354) |
| **Forms and actions it owns** | **The outgoing mapping**, with its examples `message_out` and `answer`, and the `summary` of a workflow ([the format](../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-outgoing-mapping), D-214). **Actions:** releasing or cancelling messages held at the ceiling (D-213); sending again as a new decision to send, linked to the one it repeats (D-211). The decision to send and the result of sending are kinds of action of the base module System (D-89). **Settings:** the ceiling per mapping; a test kernel's list of addresses; the sending service's host and account |
| **Codes of refusal** | `not_computable` (with C3), `gave_up`, `secret_missing` (with C7), `destination_refused`, `refused_by_recipient`, `outcome_unknown`, `no_address`, `ceiling_reached`, `test_kernel_address`; the results of sending keep their names — `sent`, `failed`, `refused_by_recipient`, `outcome_unknown`, `not_sent`, `closed` ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)). A wake mapping naming a business property, or a field naming another concept's property: refused at freezing, by C10 |
| **Stages** ([§6](../2-stages.md#stages)) | **4** — the doors out, HTTP and e-mail, delivering once; gathering and waking agents, with C5; the operator's commands, doors 10 – 12 (D-354). **5** — the calls of the module lifecycle, doors 1 – 4. **8** — the doors of the installation's operations, doors 5 – 9 (D-354) |
| **Tests** | The cases of every section of [the doors out](../../../specification/spec/3-components/c11-doors-out.md), and the nine cases of the [closing](../../../specification/spec/3-components/c11-doors-out.md#closing); the proofs of the format's outgoing mapping; the load map measured from stage 1 ([§6](../3-testing.md#speed-and-load)); the target of at most 5 seconds behind, on our side only ([§6](../../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria), D-115, D-213, D-243) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c11-doors-out.md#its-doors) (D-352); each stage as in [stages](../2-stages.md#stages).

| # | Door | First built in stage |
|---|---|---|
|  | ***To the module lifecycle (C10)*** — every call outward ([concept](../../../specification/spec/3-components/c11-doors-out.md#concept-and-boundaries), point 1) |  |
| 1 | **Send a package** | 5 |
| 2 | **Send a draft or an offer to its home** | 5 |
| 3 | **Fetch a package** | 5 |
| 4 | **Fetch what waits in Community OS** | 5 |
|  | ***To the installation*** — *D-354:* called by **the installation's operations**, one per installation |  |
| 5 | **Fetch the signed list of releases** | **8** (D-354) |
| 6 | **Send the system's own e-mail** | 8 — observability |
| 7 | **Call the operator's webhook** | 8 — observability |
| 8 | **Watch another installation's health** | **8** (D-354) |
| 9 | **The age of the oldest message waiting** | 8 — observability |
|  | ***To the operator*** — *D-354:* **commands on the server run by the operator**, as "found an organisation" (D-345), since operators have no login (D-176); what they set is kept in **the installation's settings**, not in a kernel |  |
| 10 | **Open an address inside the network** | **4** (D-354) |
| 11 | **Add a certificate of an internal authority** | **4** (D-354) |
| 12 | **Change the limits** | **4** (D-354) |

## By stage

- *From [limits, and kinds of kernel](../../../specification/spec/3-components/c11-doors-out.md#limits-and-kinds-of-kernel), point 4:* the load map is step 1 of measuring (D-49), measured from stage 1 ([testing](../3-testing.md#speed-and-load)).

## Other notes for building

- *From [its doors](../../../specification/spec/3-components/c11-doors-out.md#its-doors), door 7:* the shape of the call to the operator's webhook is decided at implementation ([its list](../2-stages.md#matters-decided-at-implementation), D-354).
- *From [its doors](../../../specification/spec/3-components/c11-doors-out.md#its-doors), door 8:* how often another installation's health is watched is decided at implementation ([its list](../2-stages.md#matters-decided-at-implementation), D-354).
