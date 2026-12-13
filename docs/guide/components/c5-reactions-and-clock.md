# C5 — Reactions and clock — for building

*In short:* how reactions and the clock ([C5 — Reactions and clock](../../../specification/spec/3-components/c5-reactions-and-clock.md)) are built: the build sheet, what each stage builds, and when each door is first built. What the component does and promises — its doors among them — is in [its specification](../../../specification/spec/3-components/c5-reactions-and-clock.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Three doors — the instant of the kernel's one clock, how far it has run, and the firings of an example of the kind `react` — numbered in [its doors](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors) |
| **Doors it uses** | **The evaluator (C3):** door 12, the changes of conditions, and which entities are yes at the start of a period; door 4, the totals read before waking an agent, and its settings — the responsible person, paused, the time zone — at the position it acts at (D-354); the list of firings set off by knowledge later corrected ([C3 doors](../../../specification/spec/3-components/c3-evaluator.md#the-evaluators-doors)). **The graph (C2):** door 20, a reaction — condition, time plan, once per, late, gather, consequence ([C2 doors](../../../specification/spec/3-components/c2-model-store/03-doors.md)). **The write gate (C4):** a reaction's own action, a group's firing, and "not carried out" recorded through it (path 3). *D-364:* **The kernel (C1)**, door 13: the kernel's kind, which tells which clock door 1 reads (D-188; [C1 doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors)). **Identity (C7):** none — the token of a woken agent's task is issued by identity's door 4 when the doors out deliver the waking ([C7](../../../specification/spec/3-components/c7-identity.md#its-doors), D-354), not called by C5. Sending follows path 6 through the read gate and the doors out (C12, C11), not called by C5 |
| **What it keeps** | **How far it has run** — a position and a tick — moved forward only past what is decided and recorded; what else it keeps may be lost (discipline 4). Open windows of gathering — how they are kept: not stated. **Never** a schedule (D-109), a firing held for later (D-191), or a second store of the firing log (D-192); a scenario's clock moves are facts of the scenario |
| **Kinds of action it owns** | **"Not carried out"**, its reasons "limit reached" and "paused" — a base kind of action in System (D-191, D-192). Settings in System: **the responsible person of a module's reactions** (D-190) and **pausing per installed module** (D-192). **"Move the scenario's clock"**, a kind in System, recorded through the write gate (D-354). The form of a reaction is the graph's ([the module text format](../../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-reaction)) |
| **Codes of refusal** | `actions_per_period` (as "limit reached"), `paused`, `clock_backwards` ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)) |
| **Stages** ([§6](../2-stages.md#stages)) | **1** — its door crate with the instant of each kernel's one clock, for the write gate's recorded time and the read gate's time of reading ([§6, what stage 1 takes from later stages](../2-stages.md#what-stage-1-takes-from-later-stages), D-350); **4** — reactions and the clock's ticks; gathering and waking agents. "My list", where the responsible person is told, is stage 3; scenario kernels are stage 6, a scenario's clock and its move with them (D-354) — whether its reactions come with them: not stated |
| **Tests** | The cases of every section of [reactions and the clock](../../../specification/spec/3-components/c5-reactions-and-clock.md), and the nine cases of the [closing](../../../specification/spec/3-components/c5-reactions-and-clock.md#closing); examples of the kind `react` (D-193; [deciding what fires](../../../specification/spec/3-components/c5-reactions-and-clock.md#deciding-what-fires), point 7; [a reaction's own action](../../../specification/spec/3-components/c5-reactions-and-clock.md#a-reactions-own-action), point 6). Targets: a firing set off by an action ≤ 5 seconds, by time the next tick + 5 seconds (D-243) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors) (D-352); each stage as in [stages](../2-stages.md#stages).

| # | Door | First built in stage |
|---|---|---|
| 1 | **The instant** — the kernel's one clock, read as an instant | **1** for main, test, and example kernels (D-350); a scenario's, **6** (D-354) |
| 2 | **How far it has run** | 4 |
| 3 | **The firings of an example of the kind `react`** | 4 — the examples of reactions ([the system's suites](../../../specification/spec/conformance/README.md)) |

## By stage

- *From [the clock and "now"](../../../specification/spec/3-components/c5-reactions-and-clock.md#the-clock-and-now), point 3:* a scenario's clock, its move forward, and the refusal `clock_backwards` are built in stage 6.
- *From [its doors](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors), door 3:* in stage 1 the firings of an example of the kind `react` are also asked by the harness of conformance (D-350).
- *From [its doors](../../../specification/spec/3-components/c5-reactions-and-clock.md#its-doors), not doors of C5:* moving a scenario's clock forward, recorded as the System kind "move the scenario's clock", is stage 6; the count shown before installing or resuming with `fire_existing` is shown by the module lifecycle in stage 5.
