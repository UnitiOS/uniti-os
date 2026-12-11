# Uniti OS

**Uniti OS v1** — the implementation. What the system does is in [the specification](specification/spec/); how it is built and run, in [the implementation guide](specification/implementation/README.md); the form of its models, in [the Uniti Standard](standard/README.md). Both are held here at a locked version, as git submodules:

| Source | Locked at |
|---|---|
| The specification and the implementation guide | `v1.0.2` |
| The Uniti Standard | `v0.1.0` |

Clone with `git clone --recurse-submodules`, or run `git submodule update --init` after cloning.

Licensed under the [Apache License 2.0](LICENSE).

## Progress

Built in [stages](specification/implementation/2-stages.md#stages) 0 – 8, each adding one capability through every layer.

| Stage | Capability | Status |
|---|---|---|
| **0** | **Preparing** | **Under way** |
| 1 | Remember | — |
| 2 | Understand, Answer & Explain | — |
| 3 | Act | — |
| 4 | Notice | — |
| 5 | Learn and build | — |
| 6 | Anticipate | — |
| 7 | Presentation and documents | — |
| 8 | Hardening and freezing | — |

### Stage 0 — preparing

**Done when:** a server is installed from nothing by the recipe, and a signed build installs itself — on a local virtual machine standing for the preview, then on the preview's one VM on AWS (D-390), the build fetched from GitHub. The domain and the front page come later, outside the cloud.

| Step | Status |
|---|---|
| The coding agents' environment — rules of work, agents of their own | Done |
| The specification and the standard locked as submodules | Done; the specification at `v1.0.2` |
| The rule of merging — the main branch protected | Done |
| Minimal CI, as plain scripts — formatting, lints, tests, libraries | In review |
| The matters of stage 0: the tool for the browser's libraries (Yarn 4), the waiting period for new versions (seven days) | Done; published in `v1.0.2` |
| The keys, in software: the root, CI's working key, the key of the base modules, and their sheet | Made by the system's owner on 11 Dec 2026; their public halves in `keys/`; the sheet kept by the system's owner |
| A signed build at every merge | In review; CI's key is in place, so the first merge publishes `preview-N` |
| Installing by pull — fetch, check the signature, install, check health, go back on failure | In review; checked locally |
| The recipe of installation, tried on a local virtual machine | In review; `deploy/check-recipe.sh` passed 11 of 11 on a fresh Debian 13 |
| The cloud for the preview: AWS, one small VM in the cheapest region, a budget alert (D-390) | Account connected; budget alert set; the VM made after this merge |
| The front page — prepared; put on line with the domain, outside the cloud | — |

**Parked by a finding:** none.

## For coding agents

Read [`CLAUDE.md`](CLAUDE.md) first.
