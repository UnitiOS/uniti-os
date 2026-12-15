# C4 — Write gate — for building

*In short:* how the write gate ([C4 — Write gate](../../../specification/spec/3-components/c4-write-gate.md)) is built: its build sheet, with what each stage builds of it, when each door is first built, and the numbers left to implementation. What the write gate does and promises — its stages of checking among them — is in [its specification](../../../specification/spec/3-components/c4-write-gate.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Three numbered doors — submit, the result by request key, check only — to the doors in, reactions, the module lifecycle, identity, the doors out, and presentation: [its doors](../../../specification/spec/3-components/c4-write-gate.md#its-doors) (D-367) |
| **Doors it uses** | **The kernel (C1)** ([C1 doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors)): door 1, add an action under the order guard "follows order number *N*" (D-48); doors 2, 5, and 10 — facts that hold, a whole entity, who refers to an entity; door 7, *D-364:* "held for this actor?"; door 8, rejections; *D-364:* door 9, the default time zone written at its correction; door 13, the kernel's state — its kind and whether writing is open; finding an action by its request key, also among rejection records (D-28, D-97). **The graph (C2)**, doors 6 – 13 ([C2 doors](../../../specification/spec/3-components/c2-model-store/03-doors.md#doors), D-90). **The evaluator (C3)** ([C3 doors](../../../specification/spec/3-components/c3-evaluator.md#the-evaluators-doors)): door 3, check constraints plus this action, with its read set; door 4, the totals of limits (D-100); door 11, "still valid?" (D-109). **The read gate (C12)**, door 9: its verdict whether an entity is there for an agent (D-186; [C12](../../../specification/spec/3-components/c12-read-gate.md#its-doors)). **The clock (C5)**, door 1: the instant, for the recorded time (D-188), and for comparing a move of a scenario's clock (D-354) ([C5](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors)). **Identity (C7):** who acts — received through the doors in (C6), from identity's door 1, not established ([C7](../../../specification/spec/3-components/c7-identity.md#its-doors)) |
| **What it keeps** | Nothing stored of its own — storing is C1's. Through the kernel: actions, and rejection records with the system's parts, each with its request key and fingerprint ([order](../../../specification/spec/3-components/c4-write-gate.md#order-and-actions-at-the-same-time), rule g). While checking: the read set of each action, and the queue of a hot item |
| **Kinds of action or forms it owns** | No kind of action stated as its own; it handles specially those listed in [special actions](../../../specification/spec/3-components/c4-write-gate.md#special-actions). Forms: the system's parts of a rejection record and the six answers to the writer ([rejections](../../../specification/spec/3-components/c4-write-gate.md#rejections-answers-and-doors), points 1 and 3) |
| **Codes of refusal** | ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)) **Shared:** `key_reused`, `not_tried`, `system_error`, `writing_closed`. **Its own checks**, stage 3: `unknown_action_kind`, `action_not_fitting_kind`, `file_not_uploaded`, `no_right_add_facts`, `not_in_may_do`, `proposal_only`, `own_setting`, `setting_not_named`, `outside_subject`, `not_there`, `task_life`, `actions_per_task`, `actions_per_period`, `value_per_action`, `total_per_task`, `only_for`, `approval_through_agent_door`; stage 4: `reference_broken`; stage 6: `approval_missing`; special actions: `type_still_used`, `not_previous_value`, `redaction_not_present`, `held_by_law`, `cut_overtaken`; *D-354:* `clock_backwards`, a move of a scenario's clock back, compared with C5's door 1. **Warnings:** `correction_retracted`, `old_gap`, `old_violation`. Beside these, a constraint's address and a rule ID of the standard (D-98) |
| **Stages** ([stages](../2-stages.md#stages)) | **1** — the write gate's stages; approval at once, through the confirmation page for one act (D-341); **3** — approval later and in advance; one confirmation for a list (D-280); proposals; agents and workflows at the gate; special actions; "my list". Per door: [when each door is first built](#when-each-door-is-first-built) |
| **Tests** | The cases of every section of [the write gate](../../../specification/spec/3-components/c4-write-gate.md), and the 14 conformance examples of the [closing](../../../specification/spec/3-components/c4-write-gate.md#closing). The fit of values: the mechanical conformance tests in implementation ([checking one action](../../../specification/spec/3-components/c4-write-gate.md#checking-one-action), limit stated openly) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c4-write-gate.md#its-doors) (D-367), derived from [stages](../2-stages.md#stages) with [what stage 1 takes from later stages](../2-stages.md#what-stage-1-takes-from-later-stages) (D-350).

| # | Door | First built in stage |
|---|---|---|
| 1 | **Submit** | **1** — persons through the doors in, identity's acts, the birth action, and the examples of an example kernel (D-350); from the other callers with their stage: reactions and the doors out, **4**; the cut of an installation with its reports, **5**; presentation's result of an issue, **7** (D-354) |
| 2 | **The result by request key** | **1** — request keys (D-28) |
| 3 | **Check only** | **3** — the approver, and "would be rejected now" for presentation (D-368) and on identity's confirmation page (D-375); with the next set, **5**; a form before saving: not stated |

## By stage

The stages of building that touch the write gate are in the row "Stages" of [the build sheet](#build-sheet). The stages of the write gate's own checking — frame, fact form, fences, structure, constraints, proof of approval — are behaviour, in [checking one action](../../../specification/spec/3-components/c4-write-gate.md#checking-one-action).

## Other notes for building

- *From [order and actions at the same time](../../../specification/spec/3-components/c4-write-gate.md#order-and-actions-at-the-same-time), point 6, hot items:* when the queue starts is set in implementation, in the load test ([C1 closing](../../../specification/spec/3-components/c1-kernel/06-closing.md#closing), D-155).
- *From [F-13](../../findings.md), point 9:* stage 3 holds one fence more, built in **1e** with the others — `correct_value` and `retract_value` only when the responsible party holds `may_repair` (`no_right_repair`), and never on a property marked `setting` (`action_not_fitting_kind`). The write gate's manifest declares the three addresses.
- *From [F-18](../../findings.md):* stage 3 holds another, built in **1e** — the type of an entity of a configuration-layer concept is never ended, corrected, or retracted, by any kind or by the general door; and `found` is accepted only from the birth of a kernel. The stories of [`tools/base-rules/`](../../../tools/base-rules/check.py) show the hole it closes.
