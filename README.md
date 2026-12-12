# Uniti OS

**Uniti OS v1** — the implementation. What the system does is in [the specification](specification/spec/); how it is built and run, in [the implementation guide](specification/implementation/README.md); the form of its models, in [the Uniti Standard](standard/README.md). Both are held here at a locked version, as git submodules:

| Source | Locked at |
|---|---|
| The specification and the implementation guide | `v1.0.5` |
| The Uniti Standard | `v0.1.0` |

Clone with `git clone --recurse-submodules`, or run `git submodule update --init` after cloning.

Licensed under the [Apache License 2.0](LICENSE).

## Progress

Built in [stages](specification/implementation/2-stages.md#stages) 0 – 8, each adding one capability through every layer.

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
| 1b | The graph's compiler: reading module text, checking it, linking a set; the standard's cases through the translator | Under way — parts 1 – 3 done (reading a document, its fingerprint; the form readers and the intermediate representation; linking a set, the checks of completeness); part 4 (the system's forms of stage 1 — the kind of action and the read rule with their examples, the default of a setting; the samples of read rules brought in line) in review |
| 1c | The kernel: the journal, the value store, two times, corrections | — |
| 1d | The content of the base modules, approved by the system's owner first (D-392); the birth package frozen and signed with the key of the base modules | — |
| 1e | The write gate's stages, the read gate's floor, the evaluator's part for the birth package, the clock | — |
| 1f | Identity: founding, invitations, passkeys, the confirmation page for one act, agents' login (D-391) | — |
| 1g | The API and MCP generated | — |
| 1h | The shell with the generated base; the visual prototype, judged by the system's owner by looking (started early, beside the others) | — |
| 1i | The example of the capability, the outside agent's test, the report | — |

### Stage 0 — preparing (done)

A server is installed from nothing by the recipe, and a signed build installs itself — tried on a local virtual machine, then on the preview's VM on AWS, where `preview-5` installed itself on 12 Dec 2026.

**Parked by a finding:** none.

## For coding agents

Read [`CLAUDE.md`](CLAUDE.md) first.
