# Operations

*In short:* this file holds how Uniti's own installations are run, and who holds which key. *D-385:* **for now every key is held in software**, encrypted with a passphrase, the root's copies kept offline — no hardware and no cost — until revisited before any installation outside Uniti's own trusts the root; the key of releases is held by the system's owner, *D-371:* as is the key of the home of the base modules until Community OS takes it over, and builds for the preview are signed by a working key of CI (D-303, D-305, D-314). A release is built twice, on CI and on a clean machine apart, and signed only if the two are equal (D-308). Security releases, the review of libraries, backups off the machine, and notices to the operator are carried out as below (D-328 – D-331); a second person guards against the system's owner's absence — postponed with the hardware (D-332, D-385) —, and what cannot be made again is written down when made (D-315).

## Keys and releases

The chain of signatures every installation checks — the root, the working keys, what each may sign, and what an installation does when a key is revoked — is in [§5](../../specification/spec/5-technology.md#the-chain-of-signatures) (D-303, D-307). Here is who holds them.

*(D-303)* **Holding the keys.**

| | |
|---|---|
| **The root key** | *D-385:* **a file encrypted with a passphrase, its copies kept offline in two places**, used rarely: only to certify the working keys and to revoke them |
| **The working keys** | **Community OS's key for the community modules, in its vault** (as D-218); **the key of the system's releases, held by the system's owner**; **the key of names** — who holds it: D-314, below; *D-371:* **the key of the home of the base modules** — who holds it: below; **the working key of CI**, for the preview only (D-305) |
| **Its cost** | *D-385:* none — the keys in software; a small ceremony whenever a working key is replaced |

*(D-385)* **The keys in software, for now.**

| | |
|---|---|
| **Every key** | Made with OpenSSH (D-380), **in software, its private half encrypted with a passphrase** the system's owner alone knows; made by the system's owner on their own machine, from a script of the repository of implementation — **the coding agents never see a passphrase or a private key** |
| **The root** | Its copies **kept offline, in two places**, on media not left plugged in; used only to certify and to revoke |
| **CI's working key** | In the CI service's encrypted secrets, certified for the preview only (D-305) |
| **The working keys the system's owner holds** | In software, encrypted: the key of the home of the base modules made in stage 0 with the root (D-371); the key of names and the key of releases when first needed |
| **Revisited** | **Before any installation outside Uniti's own trusts the root** — the first release, or the first organisation's own installation — or sooner, when there are funds: whether the root and the working keys move to hardware security keys, and the second person (D-332) |
| **Stated openly** | A key in software is copied by whoever reaches its file and its passphrase. Until revisited, the worst case reaches only Uniti's own installations; before freezing, the preview may be reset (D-317). **The root must not be lost**: it is replaced only by itself signing its successor (D-307, rule 5) |
| *Why* | No one outside Uniti will trust the root for a long time; the system must first run; hardware bought now buys little |
| *Not chosen* | Three hardware security keys now (D-381, withdrawn the same day) — their price before any user; a root apart for the preview only — a second root to replace later, with no gain while every key is in software |

*(D-314)* **Who holds the key of names**, with D-312.

| | |
|---|---|
| **Until Community OS is live** | **Held by the system's owner**, as the key of releases (D-385). Few organisations are founded in production then — at first Uniti alone |
| **When Community OS is live** | The root certifies **a new key of names in Community OS's vault**; the key of names the system's owner held is **retired, not revoked**, so the certificates it issued stay valid |
| *Not chosen* | The key of names in the vault of the organisation Uniti from the start — easier, but on a server that is online, the weakness that took the root offline (D-303) |

*(D-371)* **The key of the home of the base modules**, a working key with its own purpose, on the pattern of the key of names (D-316). What it may sign: [§5](../../specification/spec/5-technology.md#the-chain-of-signatures).

| | |
|---|---|
| **Made** | **In stage 0**, beside CI's working key; certified by the root for the base modules only; written on the sheet of the keys (D-315) |
| **Until Community OS is built** | **Held by the system's owner**, as the key of names (D-314, D-385). **From stage 1 it signs every version of `uniti-base`**, frozen at build time with its freeze record — the system's owner named as who froze and who confirmed each expected result ([C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package)) |
| **When Community OS is built** | **Community OS takes it over as the signer of `uniti-base`**; every version signed before stays valid |
| *Not chosen* | The release's signature, then the base modules frozen again when the kernel of Uniti is born — that kernel cannot sign its own birth package; the base modules as part of the release — exports carrying them with no home's signature |

*(D-305)* **Two kinds of release**, so that the preview is installed by itself while the key of releases stays in the system's owner's hands (D-303). What each is trusted by: [§5](../../specification/spec/5-technology.md#releases).

| Kind | Signed by |
|---|---|
| **A build for the preview** | **A working key of CI**, certified by the root **for the preview only**; made by itself at every merge, installed by pull within minutes ([explore: running](../../specification/explore/running.md#cicd)). *D-376:* **in stages 1 – 8 it also signs the community modules the preview's tests need**, gone with its reset (D-317) |
| **A release** | **The system's owner, with the key of releases** (D-385), once it is built twice (D-308, below) |

| | |
|---|---|
| **Why** | The working rhythm of the agents and the system's owner's supervision through results kept; a CI broken into reaches only the preview, which may be reset; what reaches production and organisations bears only the system's owner's signature. One more working key of D-303, of narrow reach |
| **Not chosen** | Every build signed by the system's owner — the strictest, but a touch of the hardware key after every build slows the agents' work; the key of releases kept in CI — against D-303: a CI broken into would reach every installation |

*(D-308)* **A release is built twice.** CI builds it; **a second, clean machine apart builds it again from the same source**; **The system's owner signs only if the fingerprints of the two are equal.** The build made reproducible in implementation. Builds for the preview stay as D-305.

*Why:* a signature proves where a release comes from, not what it holds; a CI broken into would otherwise reach production with the system's owner's signature. Releases are few, and the check is mechanical — supervision through results. *Not chosen:* building only on the system's owner's machine — the machine becomes the target, and the system's owner runs the builds; signing what CI built, the risk stated — production resting wholly on CI.

## Uniti's own installations

Root question: **how are the mechanisms already decided — signed releases built twice (D-305, D-308), backups encrypted and copied continuously (D-154, D-219), alarms sent by the system itself (D-238) — carried out for Uniti's own installations, and what happens when the system's owner is away?**

*(D-328)* **Security releases.** What an operator sees — the private way of reporting, the notice, the signed list of releases fetched once a day — is in [§5](../../specification/spec/5-technology.md#releases). How a fix is released:

| | |
|---|---|
| **The release** | **An ordinary release of fixes**, built twice and signed by the system's owner (D-308). **No short way**: a short way would itself be a weakness |

*(D-329)* **Who reviews an update of a library.** The system's owner supervises through results, not code, and an agent does not judge its own work, so **a separate session of an agent reviews it**, by a fixed list: why the update, its notes of changes; the libraries it brings in; its licence and scripts of installing; new reach to files, the network, or code not checked as safe; known advisories. **Its report is attached to the request to merge**, and the system's owner approves the merge from the report, as for every change. **The libraries of cryptography and of passkeys are always marked** in the report. It is part of the path of [change control](3-testing.md#change-control) for an update of a library.

*(D-330)* **Backups off the machine.**

- **A store of objects at a provider other than the machines'**, so that one account or one provider in trouble does not take both. *D-393:* The provider and its country chosen and checked **before phase 2**, when the preview is first backed up, before buying ([its list](2-stages.md#matters-decided-at-implementation)).
- **The preview is backed up from phase 2**, since Community OS is built there and its content is real work; before, it may be reset (D-318).
- *F-15:* **A backup holds the journal and the value store at one position**, and a restore brings no index back: a journal older than its values opens closed for writing. How a copy is taken so while the kernel writes is chosen with the store.
- **Recovery tried once before production** (D-315), **then tried again automatically and regularly** on a machine for the purpose; how often, at implementation.

*(D-331)* **Notices to the operator.** A server wholly down cannot send its own alarm. **Installations may watch each other's address of health**, the addresses a setting of the operator, and **raise an alarm when one falls silent** ([C11](../../specification/spec/3-components/c11-doors-out.md#its-doors), door 8) — no outside service; **the preview and production watch each other**. **Alarms reach the system's owner two ways**, e-mail and a webhook to their phone (D-238, point 2; [C11](../../specification/spec/3-components/c11-doors-out.md#its-doors), doors 6 – 7), so that an alarm arrives when e-mail is what failed. A silent installation is an alarm in the list of D-238 ([§4](../../specification/spec/4-cross-cutting.md#what-the-operator-sees)).

## The second person

*D-385:* **Postponed with the hardware security keys**, until the keys are revisited; until then the sheet (D-315) says where the root's copies are kept. *(D-332)* **A second person.** While the system's owner is the only operator and the only holder of the root, their long absence would leave production with no operator and the root unusable. **One of the two hardware keys of the root is kept in a sealed custody** — a place or a person the system's owner trusts — **its PIN sealed apart, with another person**, together with the sheet of the keys (D-315). **No one else holds daily access**, and the key cannot be used without both. Who, and where, are only on the sheet, **never a secret** written there. *Not chosen:* no second person until there is a team — the risk stated openly; a second operator now — full access to one more person from the start.

## The maintainer's handbook

*(D-315)* Root question: **the keys, the vault, the credentials, and the mechanisms must not rest on the system's owner's memory alone — when, and how, are they written down?**

| | |
|---|---|
| **The handbook** | Two layers — **understanding** (how the system works, in plain words) and **doing** (procedures step by step: keys, the vault, backup and recovery, releases, incidents) — **written after implementation, from the system that runs**, not from assumptions |
| **During implementation** | The coding agents are its main users, and **the specification is their understanding**; no handbook is written |
| **The exception** | **What is made during implementation and cannot be made again is recorded when it is made**, as a short sheet, not a book: when a key is made — what was made, where every copy is kept, who knows; **never a secret**; when production starts — how to restore from a backup, **tried at least once** |
| *Not chosen* | Written during the stages — procedures on tools that do not exist yet, written again later; no exception — the keys and recovery only in the system's owner's memory while production runs before v1 is done |
