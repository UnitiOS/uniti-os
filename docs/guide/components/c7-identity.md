# C7 — Identity — for building

*In short:* how identity ([C7 — Identity](../../../specification/spec/3-components/c7-identity.md)) is built: the build sheet, what each stage builds of it, when each door is first built, its libraries, and the numbers left to implementation. What identity does and promises — its doors among them — is in [its specification](../../../specification/spec/3-components/c7-identity.md); this file holds only who builds what, with what tools, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Fourteen numbered doors — to the doors in, the doors out, the module lifecycle, clients and people, and the operator: [its doors](../../../specification/spec/3-components/c7-identity.md#its-doors) |
| **Doors it uses** | **The graph (C2)**, doors 28 – 30: the outside systems and names of secrets a set needs, the workflow of a task, the concepts of actors ([C2 doors](../../../specification/spec/3-components/c2-model-store/03-doors.md)). **The read gate (C12)**, doors 6 – 8: what the confirmation page and the handover list show, released with the person as reader, and a passkey's name ([C12](../../../specification/spec/3-components/c12-read-gate.md#its-doors)); *D-355:* door 14, the record of releases, for the recipients shown on the page that erases a person (stage 8). **The write gate (C4):** an act confirmed on the page is recorded through it (D-21) — *D-354:* handed to it as the approval recorded; *D-375:* door 3, "check only", for "would be rejected now" on the page of an approval, its answer through **the read gate's door 4**. **The evaluator (C3)**, door 14: the acts of identity recorded since its position (D-344). **The kernel (C1)**, door 9: the birth of a main kernel at founding, relocation, destruction; *built, F-71:* door 13, whether a kernel is a test kernel, before what a trial alone does ([C1 doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors)). *D-354:* **The module lifecycle (C10):** its door "the birth of a kernel", after the kernel is made at founding (D-353) — *D-364:* given the founder and the time zone, written into the kernel's register; a confirmed act of freezing, installing, or confirming an expected result handed to it |
| **What it keeps** | **Per organisation, in its folder:** the logins and their passkeys; the map of logins to entities per kernel; tokens and issued keys only as fingerprints; the vault — secrets per kind of kernel, the signing keys of the authorisation server, the organisation's key for signing its private modules, the fingerprint key of the doors out, one per kernel (D-354) — encrypted by a key of the installation kept outside every organisation's folder and its backups, its own copy recorded on the sheet of keys ([§6](../4-operations.md), D-315; D-343). **Per installation:** the list of organisations, each with its certificate of name or marked unregistered. **Never** a password, nor a name or contact — those are properties in the kernel |
| **Kinds of action it owns** | Of the configuration layer, carried out only once recorded (D-178): invite; register or revoke a passkey (D-343); allow a client; mark a client's kind; end a login; issue or revoke a key; enter or remove a secret; grant an operator's login; take over; erase a person |
| **Codes of refusal** | `not_recognised`, `person_door_only`, `slowed`, `confirmation_closed` ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)) |
| **Stages** ([§6](../2-stages.md#stages)) | *D-343:* **1** — founding, invitations, passkeys, agents' login, marking a client's kind, the confirmation page for one act (D-341), and the vault holding the organisation's key made at founding (D-218); **3** — one confirmation for a list, ending a login, take over; **4** — secrets entered, incoming signatures, issued keys, woken agents' tokens; **5** — certificates of name and statements of recovery; **8** — relocation, erasure, an operator's login. The handover list grows with the stages |
| **Tests** | The cases of every section of [identity](../../../specification/spec/3-components/c7-identity.md), and the eight cases of the [closing](../../../specification/spec/3-components/c7-identity.md#closing). No example of the standard logs in (D-88) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c7-identity.md#its-doors) (D-352); each stage as in [stages](../2-stages.md#stages).

| # | Door | First built in stage |
|---|---|---|
|  | ***To other components*** |  |
| 1 | **Recognise a request** | 1; keys issued by an administrator and woken agents' tokens, 4 |
| 2 | **Check the signature of a message from outside** | 4 |
| 3 | **A secret for one call** | 4 |
| 4 | **The token of a woken agent's task** | 4 |
| 5 | **The fingerprint of what was sent** | 4 |
| 6 | **Sign as the home** | 5; the key made at founding, 1 |
|  | ***To clients and people*** |  |
| 7 | **The authorisation server** | 1 |
| 8 | **The login page** | 1 |
| 9 | **The page "allow this client"** | 1 |
| 10 | **Registering a passkey** | 1 |
| 11 | **A link to confirm** | 1; for a list, 3 |
| 12 | **The confirmation page** — a person's own door, level 1 | 1, one act, a proposal approved among them, with "would be rejected now" (D-375, F-65); 3, a list |
|  | ***To the operator and the registry*** |  |
| 13 | **Found an organisation** | 1, unregistered; certificates of name, 5 |
| 14 | **A statement of recovery** | 5 |

## By stage

The stages of building that touch identity are in the row "Stages" of [the build sheet](#build-sheet) and in [when each door is first built](#when-each-door-is-first-built); the handover list grows with the stages.

## Other notes for building

- *From [who comes](../../../specification/spec/3-components/c7-identity.md#who-comes), point 9:* the lives of an invitation and of a person's token, logging out, and how the wait grows are numbers at implementation ([its list](../2-stages.md#matters-decided-at-implementation)).
- *From [who comes](../../../specification/spec/3-components/c7-identity.md#who-comes), point 3:* the length of the short life of a confirmation, under WCAG's rule of timing, is set at implementation (D-309; [its list](../2-stages.md#matters-decided-at-implementation)).
- *From [who comes](../../../specification/spec/3-components/c7-identity.md#who-comes):* **What v1 builds for it:** the pages above, the usual endpoints of an OAuth authorisation server, the check of a passkey — with the library `webauthn-rs` (D-300, [§5](../../../specification/spec/5-technology.md#specification)) — and a store of logins per organisation. A permissive Rust library exists (`oxide-auth` 0.5, MIT or Apache 2.0); whether it covers OAuth 2.1 is not confirmed — chosen in implementation. *[B-31](../../decisions.md):* **written here**, and checked by a separate session against the published texts.
- *From [the life of an identity](../../../specification/spec/3-components/c7-identity.md#the-life-of-an-identity), recovery by the registry:* the length of the waiting period is decided at implementation ([its list](../2-stages.md#matters-decided-at-implementation)).
- *From [its doors](../../../specification/spec/3-components/c7-identity.md#its-doors), door 14:* who brings in a statement of recovery is decided at implementation ([its list](../2-stages.md#matters-decided-at-implementation), D-354).
