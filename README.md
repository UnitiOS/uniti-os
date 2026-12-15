# Uniti OS

**Uniti OS v1** — the implementation. What the system does is in [the specification](specification/spec/); the form of its models, in [the Uniti Standard](standard/README.md). Both are held here at a locked version, as git submodules:

| Source | Locked at |
|---|---|
| The specification | `v1.0.6` |
| The Uniti Standard | `v0.1.0` |

Kept in this repository, beside the code:

| | |
|---|---|
| [`docs/guide/`](docs/guide/README.md) | **The implementation guide** — who builds v1, with what tools, in what order, how it is tested and run; a build sheet per component |
| [`docs/findings.md`](docs/findings.md) | **Findings for the specification** — what building found wrong or silent in it; once approved they bind the code, and they are folded into the specification at the end of each stage |
| [`docs/decisions.md`](docs/decisions.md) | **Decisions about building** — tools, the cloud, keys, the rules of work |

Clone with `git clone --recurse-submodules`, or run `git submodule update --init` after cloning.

Licensed under the [Apache License 2.0](LICENSE).

## Progress

Built in [stages](docs/guide/2-stages.md#stages) 0 – 8, each adding one capability through every layer. **This README is the only place of progress.**

**Findings waiting:** twenty-one, approved but for three points of F-21 — [F-1 – F-21](docs/findings.md): what the kernel checks of an identifier and a value; the exact writing of the journal, with an action's own words kept in the value store; erasing those words, out of scope of v1; the kernel's register and the exact writing of the doors that read; the exact writing of the attachment store; the mark "searchable" in the kernel's register, and the exact writing of search; base modules part 1, the organisation and who acts; English as the main language; part 2, rights and roles; part 3, logins and agents; part 4, approval at once, the proposed facts waiting in a part of their own of the proposing action; part 5, repairing data, administrators and each person their own details; the exact writing of the base modules, with the write gate itself checking who may repair; the rules guarding the data, not the name of the action; a journal that lost records kept closed; scanning one property; base modules part 6, the parts that were missing from the cards; what an entity is cannot be taken away to escape its rules; what a core operation does with a value it does not take, and how large a number may be; where the units come from; a kernel open once at a time, and a value that cannot be read never passed over. Folded at the end of stage 1. **Still to decide:** whether a question is refused, and whether writing goes on, while a value is damaged, and whether indexes of another format may be dropped before they are built again (F-21, 3 and 4); the form of a list of units, before the first module that needs another unit (F-20). **Parked by a finding:** none.

| Stage | Capability | Status |
|---|---|---|
| 0 | Preparing | Done, 12 Dec 2026 |
| **1** | **Remember** | **Under way** |
| 2 | Understand, Answer & Explain | — |
| 3 | Act | — |
| 4 | Notice | — |
| 5 | Learn and build | — |
| 6 | Anticipate | — |
| 7 | Presentation and documents | — |
| 8 | Hardening and freezing | — |

### Stage 1 — remember

**Done when:** the standard's conformance cases with no calculation rule pass; **a person records and reads in the shell, and an agent on an outside platform reads and writes through MCP**; reading at two times. Tried on a local installation (`localhost`) until a domain exists (D-386).

| Step | What | Status |
|---|---|---|
| 1a | The components' folders, their manifests, and the checker of manifests in CI (D-323 – D-325, D-394) | Done |
| 1b | The graph's compiler: reading module text, checking it, linking a set; the standard's cases through the translator | Done — reading a document and its fingerprint; the form readers and the intermediate representation; linking a set and the checks of completeness; the system's forms of stage 1. The model's answers to other components are built with their callers (1e) |
| 1c | The kernel: the journal, the value store, two times, corrections | Under way — parts 1 – 2 done (the form of an action and a fact, the kernel's own guard, reading at two times; the journal and the value store on disk, door 1 — adding an action); part 3 done (the register, the derived indexes, the doors that read — 2, 4, 5, 6, 10, 13 — and door 9's birth and register); part 4 done (attachments, door 7); part 5 done (search, door 11); part 6 done — repairs after an evaluation: a journal that lost records closes writing instead of erasing values ([F-15](docs/findings.md)), following the changes no longer reads the whole segment, indexes and orphans safe from a crash half way; and door 3, scanning one property, which had been left out unrecorded ([F-16](docs/findings.md)); part 7 in review — repairs after a second evaluation: a kernel is open once at a time, and a value missing or damaged is never passed over ([F-21](docs/findings.md)). Rejections (door 8) are built with the write gate (1e), which gives them their form |
| 1d | The content of the base modules, written here as findings and approved by the system's owner first (D-392, D-399); the birth package frozen and signed with the key of the base modules | Under way — six parts for stage 1: the organisation and who acts; rights and roles; logins and agents; approval at once; repairing data; the parts the standard requires of every card. Part 1 approved ([F-7](docs/findings/base-1-organisation.md)), with English as the main language and every other an option ([F-8](docs/findings.md)); part 2 approved ([F-9](docs/findings/base-2-permissions.md)); part 3 approved ([F-10](docs/findings/base-3-logins-and-agents.md)); part 4 approved ([F-11](docs/findings/base-4-approval-at-once.md)); part 5 approved ([F-12](docs/findings/base-5-repairing-data.md)); part 6 approved ([F-17](docs/findings/base-6-missing-parts.md)). **The content stage 1 needs is complete**, and a test keeps it so. The birth package: part 1 done — the three documents in [`content/uniti-base/`](content/uniti-base/), read and linked with no finding ([F-13](docs/findings.md), [B-1](docs/decisions.md)); part 2 done — their rules guard the data, tried on stories with the reference calculator ([F-14](docs/findings.md), [B-2](docs/decisions.md)); next, their examples (with the evaluator, 1e), then freezing and the signature |
| 1e | The write gate's stages, with the kernel's rejection records (door 8) and the action's part "proposed", which the kernel keeps and never reads as truth ([F-11](docs/findings/base-4-approval-at-once.md)), and its fences "may repair" ([F-13](docs/findings.md), point 9) and "the type of a configuration-layer entity is never taken away", with founding only at birth ([F-18](docs/findings.md)); the read gate's floor, the evaluator's part for the birth package, the clock | Under way — the evaluator: part 1 done (exact numbers, units, and times, held against the standard's reference calculator, [F-19](docs/findings.md)); next, formulas and constraints over facts. The strict reader of JSON, which took `\u+041` for "A", repaired with 1c, part 7 |
| 1f | Identity: founding, invitations, passkeys, the confirmation page for one act, agents' login (D-391) | — |
| 1g | The API and MCP generated | — |
| 1h | The shell with the generated base; the visual prototype, judged by the system's owner by looking (started early, beside the others) | — |
| 1i | The example of the capability, the outside agent's test, the report | — |

### Stage 0 — preparing (done)

A server is installed from nothing by the recipe, and a signed build installs itself — tried on a local virtual machine, then on the preview's VM on AWS, where `preview-5` installed itself on 12 Dec 2026.

**The handing over, completed on 13 Dec 2026** (D-399): the implementation guide, the decisions about building, and the progress moved here from the specification's repository, which now holds the specification only; findings wait here and are folded into it at the end of each stage; the rules of work rewritten, with a hook that refuses an edit of the specification or the standard, and one that formats Rust after an edit.

## For coding agents

Read [`CLAUDE.md`](CLAUDE.md) first.
