# Base modules, part 4 — approval at once

*Finding F-11, **approved** by the system's owner on 14 Dec 2026, with form A — the content of the base module Approvals and proposals as far as stage 1 needs it: an agent's writing proposed, and approved at once by its person on the confirmation page; and **where the proposed facts wait**, a form kept for ever (D-392: approved by the system's owner before its code). **Amended on 15 Dec 2026** ([F-14](../findings.md)): how a proposal and an approval are guarded. **Amended on 16 Dec 2026** ([F-22 – F-25](../findings.md)): when the approver must be a member, when an approval counts, and the task of a proposal. **Amended on 28 Dec 2026** ([F-62](../findings.md)): until stage 3 the approver is the person of the task, and no other.*

**What the specification fixes** ([§2 approval](../../specification/spec/2-architecture.md#approval); [C4 who acts](../../specification/spec/3-components/c4-write-gate.md#who-acts-and-approval); [C7 a person's own door](../../specification/spec/3-components/c7-identity.md#a-persons-own-door); [C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)):

- **"At once" is a proposal approved at once** — one mechanism with "later": the approval comes from the approver's own login, then the action is checked again and recorded **exactly as proposed** (D-21, D-94 point 3). An approved proposal is recorded automatically, the agent as actor and the person as approver (§2 path 4).
- **A chat agent's proposal is covered by the one-time permission the person gave when the task began**; the action is recorded only once the person confirms (D-297). Stage 1 builds this with the confirmation page for one act (D-341); approval later, in advance, and for a list stay in stage 3.
- **The proof of approval is a closed list, checked by the write gate:** recorded by the approver named, a *Person*, through the confirmation page with a passkey, bound to what was shown; never through an agent's door; **an approval of a proposal is used once** (D-26, D-94 point 4, D-173).
- **A proposal names its approver, a person**; whom is content (D-375). **Who may approve what is content**, written as constraints — the gate adds no "approver differs from actor" (D-21, D-94).
- **A proposal is checked too**, when it is made: an agent proposing what it may not touch is refused (C6, D-201). When the approval comes in it is checked through every stage again, with the frame of that moment; one whose action is then rejected is ended — "failed to record" — and trying again is a new proposal (D-93, D-94 point 7).
- **Its status is computed**: approved and its action recorded → done; approved with no action → failed to record; never from rejection records (CALC-43, D-94 point 7).
- **A proposal keeps its proposed facts as facts of their properties**, never one block of text, so that the personal mark reaches them and redaction can erase their values (D-171; C4 rejections, case 6).
- What must be seen is shown on the confirmation page — the proposed action, released with the approver as reader, and **"would be rejected now"** from the write gate's "check only" (D-173, D-375).

## Where the proposed facts wait — for the system's owner

The specification fixes the principle (D-171), not the form. Two forms were weighed; **decided by the system's owner: A**, since the form is kept for ever and decides who can see a waiting value.

| | **A. In the proposing action, apart** *(recommended)* | B. On stand-in entities |
|---|---|---|
| How | The action that records the proposal carries **the proposed action in a part of its own**, "proposed": its kind, name, reason, attachments, and its facts in the ordinary form of a fact — the real entity, the real property, the value, the valid time, the kind of fact. The kernel keeps them in the journal; **no reader ever takes them as truth** — not the value store, the indexes, search, or the evaluator | Each proposed fact recorded as a fact of its own entity, a "proposed line", which names the real entity, the kind of fact, and the valid time, and holds the value under the real property's address |
| Who sees a waiting value | **The read rules of the real entity and property**, unchanged: a proposed salary is seen by exactly those who may see that salary | Rules written again for the stand-ins — or a gap |
| Erasing a person | **Reached by entity and property**, as rejection records are (D-55, D-245) | Reached only by following the stand-ins' references |
| What changes | The form of an action in the kernel gains one part — the kernel's code (1c) and the write gate's stages learn it; the fact keeps the standard's form | The write gate accepts a property on an entity not of its concept — an exception to the standard's fit of a property (CONCEPT-6) |

**Recommended: A** — the same rules guard the waiting value as the real one, with no exception to the standard. The new part is noted for the standard as a candidate, beside approval as a recorded act (CF-07).

With A:

1. **The proposing action** is of the kind `propose`; its own facts record the `Proposal` entity; its part "proposed" holds the proposed action.
2. **A proposed fact has an identifier**, so that redaction can name it; it is never the target of a correction or a retraction. A new entity's identifier in a proposed fact is not "used" (FACT-5) until the approved action records it.
3. **The approved action** is a new action of the proposed kind, its facts copied exactly — new identifiers of facts, given by the gate —, the agent as actor, on behalf of its person, naming its task, the person as approver, and the approval as its proof (D-21).
4. **The read gate judges a proposed fact as the fact it would be**: the entity, the property, and the version used.

## Cards of Approvals and proposals (`uniti-base/approvals`)

### Concepts

| Card | Label | What it is |
|---|---|---|
| `Proposal` | Proposal | An action proposed for a person to approve. It holds the proposed action and names its approver |
| `Approval` | Approval | A person's approval of one proposal, given on the confirmation page |

### Properties

| Card | Label | On | Type | Notes |
|---|---|---|---|---|
| `approver` | Approver | `Proposal` | Reference to *Person* | Named when proposing. In a chat with no workflow, the person of the task; another only from stage 3 (F-62) |
| `task` | Task | `Proposal` | Reference to `Task` | The proposing action's own task |
| `status` | Status | `Proposal` | Computed choice: *waiting*, *done*, *failed to record* | Done: an action recorded under its approval. Failed to record: approved, no action |
| `approves` | Approves | `Approval` | Reference to `Proposal` | The one proposal approved |
| `confirmation` | Confirmation | `Approval` | Text | The fingerprint of what the confirmation page showed (D-173); stage 3 shares it among the approvals of one list (D-280). *Amended, 30 Dec 2026, [F-66](../findings.md):* opened only when named, and named by no rule, so nobody reads it, a person or an agent: guesses could be tried against it |

### Kinds of action

| Card | Label | Actor | Entities | The caller gives | A confirmation of will |
|---|---|---|---|---|---|
| `propose` | Propose | An agent in its task — a person in stage 3 | `proposal` new | The approver, if not the task's person (from stage 3, F-62); **the proposed action** — a kind of action and what it is given | — (covered by the task's allowing, D-297) |
| `approve` | Approve | The approver | `approval` new; `proposal` existing | — | Yes, on the confirmation page |

After `approve` is recorded, **the write gate records the proposed action**, checked again (§2 path 4).

### Rules

| Card | Kind | Rule |
|---|---|---|
| `approver_is_a_member` | Constraint | A proposal names as its approver one who is a member when it is made; one who leaves later leaves past proposals as they are (F-25). "The approver must be a member." |
| `proposed_in_its_task` | Constraint | A proposal's task is the task of the action that proposes it (F-25). "A proposal belongs to the task it is made in." |
| `approved_by_its_approver` | Constraint | An approval is recorded by the proposal's approver, a member when they approve (F-25). "Only the approver named may approve this, as a member." |
| `approved_once` | Constraint | A proposal has at most one approval. "This proposal was approved already." |
| `own_acts_only_proposal` | Constraint | A proposal is recorded only by proposing. After that one thing is added to it, once: that it was carried out — by the approved action, **whatever its kind**, and only once its approval is recorded, whatever the date of what it approves (F-14, F-25). "This changes only through its own act." |
| `own_acts_only_approval` | Constraint | An approval is recorded only by approving. "This changes only through its own act." |
| `own_proposals` | Read rule | A proposal and its approval — to its approver and to the person of its task |
| `administrators_see_proposals` | Read rule | Every proposal and approval — who, what kind, the approver, the status — to administrators |

**The proposed values** are released by the read rules of their own entity and property, in every case (form A).

## Examples

1. **Claude records a colleague for Sari.** In her chat Sari asks Claude to record Budi, with his e-mail. Claude proposes `record_person`; the proposal is checked with Sari as the responsible party and recorded, waiting. Claude hands Sari the link; on her phone the confirmation page shows "Record a person: Budi, budi@…" and "would be accepted". She touches her passkey: the approval is recorded, then the action — Claude as actor, for Sari, Sari as approver. Status: done.
2. **The link opened twice.** Sari opens the same link again later and confirms: refused, "This proposal was approved already." Nothing is recorded twice. *Since [F-65](../findings.md) the page says instead "Nothing to confirm", with what may have happened, so that it tells one who should not know nothing.*
3. **Claude tries to approve.** Claude sends the approval itself, with Sari's token: refused — an approval comes only from the confirmation page, with a passkey.
4. **Rina's agent asks too much.** Rina, a member but not an administrator, asks her agent to record a person. The proposal itself is refused when made — "Only an administrator may do this." — since the rule reads Rina: nothing waits.
5. **Changed in between.** Claude proposes appointing Rina administrator. Before Sari opens the link, Rina's membership is ended. The page shows "would be rejected now: every administrator is a member". *F-65:* it offers her nothing to confirm; the proposal waits on, and may be approved if it fits again. Were it to change in the very instant between her confirming and the recording: the approval is recorded, the action refused; status *failed to record*, and Claude may propose again.
6. **A waiting value and erasure.** A proposal waiting with Budi's phone, never approved. With form A, a salary or a phone in a waiting proposal is seen only by whoever may see it on Budi; and when Budi is erased (stage 8), the phone in the proposal is erased with the rest.

## Left to other parts and stages

| What | Where |
|---|---|
| Correct, retract, change a setting | Part 5 — repairing data |
| Approval later from "my list", in advance with limits, one confirmation for a list; a person proposing; reminders | Stage 3 |
| Proposals of agents woken by reactions, their subject, and "does the condition still hold" | Stage 4 |
| Erasure reaching waiting proposals | Stage 8 |
