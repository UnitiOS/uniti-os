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

**Findings waiting:** [F-1 – F-100](docs/findings.md), all decided but F-46, F-63, F-87, F-88, F-93, and one point each of F-73, F-95, F-96, and F-97, proposed; among them: what the kernel checks of an identifier and a value; the exact writing of the journal, with an action's own words kept in the value store; erasing those words, out of scope of v1; the kernel's register and the exact writing of the doors that read; the exact writing of the attachment store; the mark "searchable" in the kernel's register, and the exact writing of search; base modules part 1, the organisation and who acts; English as the main language; part 2, rights and roles; part 3, logins and agents; part 4, approval at once, the proposed facts waiting in a part of their own of the proposing action; part 5, repairing data, administrators and each person their own details; the exact writing of the base modules, with the write gate itself checking who may repair; the rules guarding the data, not the name of the action; a journal that lost records kept closed; scanning one property; base modules part 6, the parts that were missing from the cards; what an entity is cannot be taken away to escape its rules; what a core operation does with a value it does not take, and how large a number may be; where the units come from; a kernel open once at a time, and a value that cannot be read never passed over; a right asked at the time an act is recorded; a person's details guarded by whatever path; what the read rules open; proposals, agents, and tasks; an act of identity that no one confirmed, always refused; an entity said to have been something else before; a planned role withdrawn by an act of its own; what the kernel does with damage, a storing that failed, and a value redacted; an action's authority and confidence kept where they can be erased; what of a formula is refused before it is computed, and what is a warning; the writing of a module where the tables leave it open; merging two records of one person, by an administrator; the first form of the page description; what the standard's candidate for a display profile lacks; who may change what is recorded, a card of the module; the numbers and the writing of the limits; search, what refers to an entity, and a setting changed; what an action proposes, as the kernel keeps it. Folded at the end of stage 1. **Still to decide:** the form of a list of units, before the first module that needs another unit (F-20). **To end before any kernel holds real data:** indexes of another format are dropped before they are built again (F-21, 4). **Parked by a finding:** none.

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

### Thin first — the order since 2 January 2027

Every capability thin and usable first, then made better ([B-38](docs/decisions.md), [the rounds](docs/guide/2-stages.md#thin-first)). What stage 1 had left, below, is taken up where a round needs it.

| Round | Status |
|---|---|
| **1. Built-in modules, and installing** | **Done, 2 Jan 2027** — people, items, payments, and tasks are built, with the content the system's owner approved ([F-99](docs/findings.md)); a module is installed from a page of the system ([F-98](docs/findings.md)); the released program serves an organisation at its domain ([B-40](docs/decisions.md)). Checked separately, and repaired. Founded on the server, where the system's owner logged in with their passkey |
| **2. The Studio** | **Under way**, in three steps ([B-41](docs/decisions.md)). **1. A module of one's own**: built — drafted on a page, its form seen beside it, installed with a passkey, changed and installed again ([F-101](docs/findings.md)). 2. How it looks: columns, order, a board: —. 3. Made by one's own AI, checked and installed by a person: — |
| 3. Answers | — |
| 4. Noticing and acting | — |
| 5. Anticipating, and documents | — |

#### For later

What a round refuses with a clear message and does not build ([B-39](docs/decisions.md)). Worked through before anyone from outside uses the system. *What the slices of stage 1 left out is [below](#what-slice-1-leaves-out).*

| Round | Left for later | Until then |
|---|---|---|
| 1 | Installing a module that has settings of its own ([F-98](docs/findings.md)) | Refused, naming the settings |
| 1 | Removing a module; the report of what will behave differently; the chain of other authors' modules | Not offered |
| 1 | The owner name of an organisation's own application ([F-98](docs/findings.md)) | `local/application` for every organisation |
| 1 | A person recorded together with their phone ([F-99](docs/findings.md)) | Recorded first, the phone given after |
| 1 | The organisation's own currency | The rupiah stands first, three others to choose |
| 1 | The page of modules in the menu only for one who may install ([F-98](docs/findings.md)) | Every member sees it; the write gate refuses the others |
| 1 | A test that fails when the proof of an approval is switched off (`proved`, the write gate) | No door reaches it today: what comes before refuses first. It stays as the second line |
| 1 | A founder's new link after its 72 hours; changing the organisation's address; the updater updating itself ([the recipe](deploy/)) | By hand, by the operator |
| 1 | A copy of the organisation's data kept off the server | The last three copies, made before each update, on the same disk |
| 1 | Installing, as the separate check found it: a choice list that was open and is closed by a new version is not noticed (`lost_in`); a setting with no default, or not of the organisation, is not refused; the modules that come along are not named on the page; the right is judged by the write gate alone, after the next version of the application was stored | No module in the package has such a list or setting; one who may not install leaves a version that is never used |
| 1 | What a build that failed left behind (`tried-*`) is never removed; copies are kept by their number, and not for 30 days at most (D-230) | By hand. The updater refuses, loudly, where there is no room for a copy |
| 1 | Three departures of an agent's way in, each to be explained to the system's owner and decided by them: an agent is named by where it comes from ([F-90](docs/findings.md)); an action with too many things is refused with one reason ([F-95](docs/findings.md), 3); whether an agent's list of actions follows its person's rights ([F-96](docs/findings.md)) | The door for agents stays shut in every release, and opens only after the three are decided |
| 1 | Two entries named Task in the menu, one of them what an agent works under | Both shown; the look is made better in every round |
| 1 | **How the whole system looks: the main complaint of the system's owner**, 2 Jan 2027, at their first login | It works, and is plain. It is made beautiful after the Studio |
| 2 | Removing an installed module of one's own, or setting aside only the changes made since it was installed ([F-101](docs/findings.md)) | A draft never installed is discarded; an installed one stays, and is renamed and added to. The organisation to try with is emptied as a whole, by the operator |
| 2 | In the Studio: calculations, rules of one's own, who may other than every member, values of more than one, the order of values changed, a choice renamed | Not offered |
| 2 | A value that points to what another module of one's own records: a new version of that module would then wait for this one (CHANGE-16) | Not among those to choose; two things that point to each other are made in one module |
| 2 | A built-in module moved to its next version while a module of one's own uses the one before (CHANGE-16) | There is only v1 of each. Before the first v2: the modules of one's own are written again on it, and installed together |
| 2 | At freezing: examples, what a concept includes and excludes, the warnings of quality, the words in another language than the main one, a freeze record of its own | The author's words stand as the meaning; they are marked as English; who froze is who installed, in that action |
| 2 | The one judge asked while one drafts ([F-101](docs/findings.md)) | Asked at installing, before anything is frozen; what the Studio itself can see is missing is said there at once |
| 2 | A version frozen whose installing then failed leaves its names unused in the store; the meaning of an installed thing may be rewritten, where the standard allows only making it clearer | No fact is touched by either. The next version takes the next number |
| 2 | A damaged file of a draft | Left out of the list, and told as a fault where it is opened; the others, and the page of modules, go on |
| 2 | More than one draft of a module; two persons who change one draft at the same moment | One draft for each module; the later step stands beside the earlier one, and neither is lost |

### Stage 1 — remember

**Done when:** the standard's conformance cases with no calculation rule pass; **a person records and reads in the shell, and an agent on an outside platform reads and writes through MCP**; reading at two times. Tried on a local installation (`localhost`) until a domain exists (D-386).

**The order of what remains** ([B-6](docs/decisions.md), [the slices](docs/guide/2-stages.md#stage-1-in-slices)): six slices, the last in three parts ([B-28](docs/decisions.md)), all components growing together. The steps below say what stage 1 holds in full; the slices, in what order.

| Slice | Done when | Status |
|---|---|---|
| **0. The seams** | What slices 1 and 2 ask between components is written, and what the specification leaves open tried on a small example | Done — the question which module set a kernel uses ([B-7](docs/decisions.md)); the page description, with four sample pages ([F-35](docs/findings.md)) |
| 1. Born and remembered | By tests: an organisation is born, a person is recorded, a member reads them, an outsider does not | Done, 21 Dec 2026 — a member reads Budi, one from outside does not; the evaluator over facts ([B-8](docs/decisions.md)); the write gate, the birth, and the clock ([B-9](docs/decisions.md)); the read gate ([B-10](docs/decisions.md)); [what it leaves out](#what-slice-1-leaves-out). **What the separate checks found is repaired, and checked again:** [below](#to-repair-before-slice-1-is-done) |
| 2. Shown | A view module changes, the page changes, the shell does not | **Done, 23 Dec 2026** — the order of a form's fields decided ([F-48](docs/findings.md)); **2a done**: pages composed — the generated base's list, detail, and form, and a list of a view module, tried by tests on a trial organisation ([B-13](docs/decisions.md)); checked by a separate session and repaired, 23 December; **2b done**, checked by a separate session and repaired: the doors in, on the local machine — a page is asked for and a person recorded over HTTP, tried by `scripts/trial.sh` ([F-50](docs/findings.md), [B-14](docs/decisions.md)); **2c done**, checked three times by a separate session and repaired: the shell in the browser, tried by the keyboard alone and at the width of a phone; a view module changed, its page changed, and the shell was the same file ([B-15](docs/decisions.md)). The system's owner saw it, 23 December: very basic still, and enough to go on. **What view modules give in richer work** is shown by an example to look at, [the claims desk](prototypes/claim/README.md): fairly right in its direction, on the condition that nothing behind it breaks the concept. Checked the same day: the shell and presentation name no concept of a module; a module they had never met — boats for hire — was drawn, and one recorded, by the same files of the shell; a view that carries a colour is refused (`module.8`). A person is named by their name in a generated list too ([F-49](docs/findings.md)). [What it leaves out](#what-slice-2-leaves-out) |
| **3. Who you are** | A real person records and reads through the shell | **Done, 27 Dec 2026**, closed by the system's owner after their trial with a real device. *Not reported as tried with one:* the button "Register a passkey" of the list of passkeys; the walk through the browser tries it at every check |
| **4. An agent** | An agent proposes, a person approves, it is recorded | **Under way** — the kernel keeps what is proposed, apart from the facts ([F-61](docs/findings.md)). **The example module it is tried on, boat hire, is in the trial** ([B-29](docs/decisions.md)), its content approved by the system's owner. **The write gate takes what an agent proposes, and records it once its person approves** ([F-62](docs/findings.md)), by tests: no door for agents is open yet. **The confirmation page approves a proposal** ([F-65](docs/findings.md)): tried by the system's owner in a trial, where an agent had proposed three things ([B-32](docs/decisions.md)). **The read gate lets an agent in a chat read what its person may, but nothing personal** ([F-66](docs/findings.md)), by tests. **A person allows an agent on a page of its own** ([F-74](docs/findings.md), [B-31](docs/decisions.md)), and it is named everywhere by where it comes from ([F-90](docs/findings.md)). **The schema of the doors is cut to what each reader may read** ([F-91](docs/findings.md)), by tests. **Which agents connect is decided: those registered in advance** ([F-75](docs/findings.md)); **and what they may propose: nothing that is closed to them, as a person's name or e-mail** ([F-71](docs/findings.md)), built. **An agent comes in at `/mcp`, reads, proposes, and hands its person the link; the door is closed in every build**, opened by tests alone ([F-81](docs/findings.md) – [F-85](docs/findings.md), [F-92](docs/findings.md), [F-94](docs/findings.md) – [F-96](docs/findings.md), [B-36](docs/decisions.md)). Next: the separate check of it, the page of allowing judged by the system's owner, and the door opened in a trial |
| **5a. Corrections and files** | A person corrects and retracts what was recorded, attaches a file, and reads a page as it was known before | — |
| **5b. The base modules' own pages** | They are drawn by a view module, its sample pages approved by the system's owner first ([B-11](docs/decisions.md)) | — |
| **5c. Frozen and tried** | The birth package is frozen and signed, the outside agent's test passes: stage 1 is done | — |

| Step | What | Status |
|---|---|---|
| 1a | The components' folders, their manifests, and the checker of manifests in CI (D-323 – D-325, D-394) | Done; the checker built again after [the review](#the-review-of-16-december-2026) ([B-4](docs/decisions.md)) |
| 1b | The graph's compiler: reading module text, checking it, linking a set; the standard's cases through the translator | **Under way** — done: reading a document and its fingerprint; the form readers and the intermediate representation; linking a set and the checks of completeness; the system's forms of stage 1; the names, types, and units inside formulas, the level of every rule, and the other repairs of [the review](#the-review-of-16-december-2026) ([F-33, F-34](docs/findings.md)). The model's answers to other components are built with their callers (1e) |
| 1c | The kernel: the journal, the value store, two times, corrections | Under way — parts 1 – 2 done (the form of an action and a fact, the kernel's own guard, reading at two times; the journal and the value store on disk, door 1 — adding an action); part 3 done (the register, the derived indexes, the doors that read — 2, 4, 5, 6, 10, 13 — and door 9's birth and register); part 4 done (attachments, door 7); part 5 done (search, door 11); part 6 done — repairs after an evaluation: a journal that lost records closes writing instead of erasing values ([F-15](docs/findings.md)), following the changes no longer reads the whole segment, indexes and orphans safe from a crash half way; and door 3, scanning one property, which had been left out unrecorded ([F-16](docs/findings.md)); part 7 done — repairs after a second evaluation: a kernel is open once at a time, and a value missing or damaged is never passed over ([F-21](docs/findings.md)); part 8 done — the repairs of [the review](#the-review-of-16-december-2026) ([F-30](docs/findings.md)). **Not built, with no step yet:** the check of closed segments in the background, and the pointer to a place on a document. Rejections (door 8) are built with the write gate (1e); so is what an action proposes ([F-61](docs/findings.md)) |
| 1d | The content of the base modules, written here as findings and approved by the system's owner first (D-392, D-399); the birth package frozen and signed with the key of the base modules | Under way — six parts for stage 1: the organisation and who acts; rights and roles; logins and agents; approval at once; repairing data; the parts the standard requires of every card. Part 1 approved ([F-7](docs/findings/base-1-organisation.md)), with English as the main language and every other an option ([F-8](docs/findings.md)); part 2 approved ([F-9](docs/findings/base-2-permissions.md)); part 3 approved ([F-10](docs/findings/base-3-logins-and-agents.md)); part 4 approved ([F-11](docs/findings/base-4-approval-at-once.md)); part 5 approved ([F-12](docs/findings/base-5-repairing-data.md)); part 6 approved ([F-17](docs/findings/base-6-missing-parts.md)). **The content stage 1 needs is complete**, and a test keeps it so. The birth package: part 1 done — the three documents in [`content/uniti-base/`](content/uniti-base/), read and linked with no finding ([F-13](docs/findings.md), [B-1](docs/decisions.md)); part 2 done — their rules guard the data, tried on stories with the reference calculator ([F-14](docs/findings.md), [B-2](docs/decisions.md)); part 3 done — the holes the review found in who may do and see what ([F-22 – F-25](docs/findings.md)); still missing for stage 1: the read rules of the model itself, the application `uniti-base/birth`; next, their examples (with the evaluator, 1e), then freezing and the signature |
| 1e | The write gate's stages, with the kernel's rejection records (door 8) and the action's part "proposed", which the kernel keeps and never reads as truth ([F-11](docs/findings/base-4-approval-at-once.md)), and its fences "may repair" ([F-13](docs/findings.md), point 9) and "the type of a configuration-layer entity is never taken away", with founding only at birth ([F-18](docs/findings.md)), "nothing dated before an entity is what it is" ([F-27](docs/findings.md)), and "an act of identity only from identity" ([F-26](docs/findings.md)); the read gate's floor, the evaluator's part for the birth package, the clock | Under way — the evaluator: part 1 done (exact numbers, units, and times, held against the standard's reference calculator, [F-19](docs/findings.md)); part 2 done: formulas and constraints over facts, every example of the standard run, those its form refuses through the write gate ([B-8](docs/decisions.md), [F-37](docs/findings.md)); the write gate for persons ([B-9](docs/decisions.md)), the clock, and the read gate for one entity and a list, with the record of releases ([B-10](docs/decisions.md), [F-42](docs/findings.md)); **every action rejected is kept, and a request key sent again gives its first result or, with other content, is refused** ([F-58](docs/findings.md), [F-38](docs/findings.md), [B-22](docs/decisions.md)); **the kernel keeps what is proposed** ([F-61](docs/findings.md)), and **the gate checks it, and checks and records it again once approved** ([F-62](docs/findings.md)). The strict reader of JSON, which took `\u+041` for "A", repaired with 1c, part 7 |
| 1e, beside | **The module lifecycle's part for stage 1**, left out of this list until the review: the set resolver, planning a birth and installing it, the runner of examples, the store of frozen versions (door 49); *the model's own view (the meta view) comes in stage 5* ([F-80](docs/findings.md)) — [the order of building](docs/guide/2-stages.md) | Under way — the set resolver, the founding, the store of frozen versions ([B-9](docs/decisions.md)); **the runner of examples**: `compute`, `accept`, `reject`, `call`, and `sees`, each in a kernel of its own, thrown away after it ([F-67 – F-70](docs/findings.md)): of the 356 of the standard and the system's suites, 263 pass, 90 are told as not run with their reason, 2 wait for the folding ([F-78](docs/findings.md)), and 1 is replaced; **next, the examples of the base modules, which have none**: the system's owner agreed on 30 Dec 2026 that they are written, and approves them in small groups; [all 67, in eight groups, each tried](docs/findings/base-7-examples.md), wait for them ([F-87](docs/findings.md)), and three rules that no example can prove ([F-88](docs/findings.md)) |
| 1f | Identity: founding, invitations, passkeys, the confirmation page for one act, agents' login (D-391) | Under way — slice 3: **the founder makes a passkey with their invitation, logs in, and logs out** ([F-51](docs/findings.md), [B-18](docs/decisions.md)); **a second person is made a member, invited on the confirmation page, and logs in** ([F-52](docs/findings.md), [F-53](docs/findings.md), [B-19](docs/decisions.md)); **a passkey is added, and a lost one revoked; one who lost all is invited again** ([F-55](docs/findings.md)); **who may change what is recorded is said by the modules alone**, no longer copied in the write gate ([F-56](docs/findings.md), [B-20](docs/decisions.md)); next, the safeguards before a door opens to the outside: **the limits of requests, of connections, and of time are built** ([F-57](docs/findings.md), [B-21](docs/decisions.md)); **the records of rejections are built** ([F-58](docs/findings.md)); **what a fault leaves is opened again by itself** ([F-59](docs/findings.md), [B-23](docs/decisions.md)); ending a login stays in stage 3 ([B-25](docs/decisions.md)); **the whole way of a person is tried in a browser at every check** ([B-24](docs/decisions.md)); **a login with a real device was tried by the system's owner, and works** (26 Dec 2026); what the trial shows is being repaired: the list of passkeys also offers to add one ([F-55](docs/findings.md)); **a person allows an agent on a page of its own, with their passkey, and it is given a token** ([F-73, F-74, F-79](docs/findings.md)), tried with a stand-in in the trial ([B-35](docs/decisions.md)): the page waits for the system's owner to look at it, no real agent is known yet ([F-75](docs/findings.md)), and no door for agents is open |
| 1g | The API and MCP generated; no person's free writing taken as an action's source or request key ([F-31](docs/findings.md)) | — |
| 1h | The shell with the generated base; the visual prototype, judged by the system's owner by looking (started early, beside the others) | Under way — the first prototype not accepted (20 December): its concept settled with the system's owner on 20 December: a renderer of what modules say ([B-6](docs/decisions.md)); built in slice 2, with one small view module; **slice 3: a list is searched, and one chosen by it in a form; a setting is changed; a page says what refers to it** ([F-60](docs/findings.md), [B-26](docs/decisions.md), [B-27](docs/decisions.md)) |
| 1i | The example of the capability, the outside agent's test, the report | — |

### To repair before slice 1 is done

Found by the separate checks of 20 – 21 December. *Repaired* — with a test each, and checked again by the separate sessions until they found nothing more: the evaluator, the write gate, and the read gate conform, with the departures stated in the findings.

| Part | Fault | Status |
|---|---|---|
| Base modules | "Change a person" confirmed a guessed e-mail ([F-44](docs/findings.md)), tried on the gate | Decided, 21 December, and repaired |
| Evaluator | A zero, or a number, without a unit passed as an exchange rate. A member with no type yet changed the reason told. A value nested very deep stopped the program. The keys of `group` and `fold` hung on an order there is none of. A computed property with many values gave empty members ([F-39, F-40](docs/findings.md)) | Repaired |
| Graph | A draft that could not be read whole could be used; a version missing in the middle was not seen at the start; two cases of the store had no test | Repaired |
| Write gate | Small corrections of what the writer is told; the cases the second check could not run are run, and found nothing new but this: | Repaired |
| | Who may change the organisation's language and time zone, a client's kind, and every setting of the organisation is asked first; a setting changes by "change a setting" alone, never by a fact added directly; a club's own time zone is its own ([F-43](docs/findings.md), [F-47](docs/findings.md)) | Decided, 21 December, and repaired |
| | A party recorded too broadly never becomes a person ([F-46](docs/findings.md)) | Later: no base module records one |
| | A module's own guarded values told by guessing: a limit to state ([F-47](docs/findings.md), 2) | Before the birth package is frozen |
| Read gate | Of an entity of two concepts, a rule for one opened the properties of the other. A fault in a condition told that a hidden entity is there, and stopped a whole list. Read with no property named, it named what no rule opens. One entity was given without its scope ([F-45](docs/findings.md)). The record of releases lost entries if it was opened twice ([F-42](docs/findings.md)) | Repaired |
| | The record of releases did not say whose a personal value is where a computed property of another entity carries it ([F-42](docs/findings.md), 8) | Decided, 21 December, and repaired |

### What slice 1 leaves out

On purpose, each closed until it is built: refused, or answered as a fault, never passed over — but the one marked.

| Left out | Until |
|---|---|
| An agent that reads, at the read gate | Slice 4 |
| An agent is told no value worked out of personal ones, not even a total of many people's ([F-66](docs/findings.md), 4) | Stage 2, with traces |
| A closing that asks what only a person has, as a role, closes to every agent, whoever it works for, unless it first asks whether the reader has it ([F-66](docs/findings.md), 1) | Asked of the system's owner before stage 5, when organisations write closings |
| **What must stand before `/mcp` is opened in any build**: how many proposals may wait for one person, and how one says no to a proposal, for today it waits for ever ([F-97](docs/findings.md)); the longest text, a reason's too ([F-95](docs/findings.md)); MCP's public suite, a real client, and the texts of OAuth compared line by line ([B-36](docs/decisions.md)) | The next round |
| **The write gate's door 4 asks for a person with no approver**, which is right only while the gate refuses every approver a person names. Once another person may approve, a kind it names could pass | Changed with approval by another person, stage 3, with its test |
| **Where the type of an entity is redacted while it is in force, nearly nothing can be recorded any more**: every rule over a concept ends in a fault. The write gate allows no redaction yet | A finding before the write gate allows a redaction |
| At the doors for agents: a token for the organisation's address over HTTP, the map and cards (D-202), "my list", several actions in one request, a search without a concept, sorting, marks of freshness | Each with the stage that needs it; the map and cards before the test of stage 8 at the latest |
| **A founder whose first link lapses, after 72 hours, before anyone has logged in has no way in**, and no administrator is there to invite them again. A trial asks for another link; a true organisation has none | When true organisations are founded |
| **The write gate trusts the task it is given for an agent** ([F-72](docs/findings.md)): a door for agents takes it from the login alone, never from what the agent sends, or one person would be given another's result | Tested with the first door for agents, slice 4 |
| **What the outside agent's test of stage 1 needs and is not there** ([its material](docs/outside-agent-test/stage-1.md)): an agent that proposes ([F-71](docs/findings.md)), the link to the page of approving in the answer to a proposal, reading at another time through the tools, a script that prepares the organisation it starts from. The map and cards are not built: the test says so until they are | Before the test, slice 5c |
| Asking the doors "at least as of position *N*", or as known at a position: they offer the valid time, and as known at an instant. Whoever reads after their own write sees it, for one kernel answers one request after another | When readings are answered from a copy that may lag, or stage 2 |
| A file an agent uploads is held for the agent alone, not for its person too ([F-76](docs/findings.md)) | Before agents may upload |
| **A list set as a whole by a proposal, and changed by another meanwhile, ends as neither list** ([F-62](docs/findings.md), 6) | Before a kind that sets a whole list is installed |
| A fold in descending order, and the operations of a later stage: a rule that uses one is a fault where it is reached, nothing recorded, and its example is not run ([F-70](docs/findings.md)). *Until 29 Dec 2026 a constraint that used one was passed over in silence; no module had any* | Stage 2 |
| **If the store of logins is lost**, everybody is invited again, and a client already recorded cannot be allowed again: catching up from the acts of identity (the evaluator's door 14) is not built. **If it is set back, as from a copy, a passkey revoked since is taken again**: only that catching up mends it | Before an organisation with real data |
| The examples of the version before, run against the new one ([F-70](docs/findings.md)) | Stage 5, with freezing |
| A number too large, met while a constraint of an example is computed, stops the run of that module, the example named | With the freezing, stage 5 |
| An example of the kind `sees` whose read rule breaks down passes where it expects the closing: the read gate closes, rightly, and tells why only to the log | Before the freezing of the birth package |
| A test kernel is discarded by nobody yet ([F-77](docs/findings.md)) | Stage 5 |
| Approval by another than the agent's person, later, or in advance; a person who proposes; workflows | Stage 3 |
| Outside systems, at the write gate. *An outside system that reads is judged by the read rules, as anyone* | Stages 3 and 4 |
| **A value just given is changed no sooner than the second after**: two of one second have no order (FACT-10). A person is never so fast; an agent, or a program, may be, and is told only "it is not later than what it replaces" | With the doors for agents, slice 4 |
| A proposal that names a file is refused ([F-61](docs/findings.md), 5) | Slice 5a, once who may open it, and how long it is held and kept, are decided |
| Reading the records of rejections, for a person | Stage 3 |
| **Not closed:** erasing the personal values of these records after a year ([F-58](docs/findings.md)) | Before a real organisation exists |
| Correcting the organisation's time zone: refused, and told to try again after a change, which does not help yet | Slice 5 |
| In the local store: the freeze record, the owner's statements, and the check of the home's signature; a last version lost that nothing uses is not seen at the start | Step 1d, and stage 5 |
| Making a value unreadable, and merging two records of one person | Stage 3 |
| Free questions, the sort asked for, whose statement a value is, files, the model itself — at the read gate | Slices 2 – 5, and stage 2 |
| The signature of the birth package, and installing anything after the birth | Step 1d, and stage 5 |

### What slice 2 leaves out

On purpose, each refused until it is built, never passed over — but those marked.

| Left out | Until |
|---|---|
| Views of every pattern but the list; a reading for a subject; items but a property; extensions of views | Stage 7 — refused, `module.4` |
| A page at another time, "as we knew it on …" | Slice 5 |
| **Not checked:** an application that holds a view (`module.7`, second half) | Freezing, step 1d |
| **Not checked:** whose module a card is of: every one is told, as every module of a set is a community one until the Studio | Stage 5 |
| The sort asked for — a list stands in the order of identifiers, which says nothing to a person; conditions for showing; named readings and work lists; things to handle | Slice 5b, and stage 2 |
| **The pace grows with the number of entities**, for each request reads them all once or a few times ([B-27](docs/decisions.md)). Among 2,000 persons the work of a page of a list takes 90 ms and of one person's page 115 ms, told at the next beat of 50 ms ([F-60](docs/findings.md)), where the targets are 300 and 50 ([§6](specification/spec/6-targets-and-conformance.md)) | Kept values, stage 2 |
| The reader's own language: every page is in the organisation's main language, English, the only one the modules have words in, and the only one the rules accept | With the first module with words in another language |
| An organisation's own modules, read by its members only, and its read rules over the meta view: none can be installed yet | Stage 5 |
| **Not refused:** a form's first values, and the units a number is given in: the field asks for a number and no unit, and the write gate refuses a number that lacks one. No kind of the base modules asks for such a number | Stage 3 |
| An automated check of the rules of accessibility over every pattern in CI, and a run with a screen reader (D-370): **the usual tool, `axe-core`, is under MPL-2.0, which the rules of libraries refuse** without the system's owner's exception | Slice 5 — to decide |
| An invitation recorded just before the program stops has no link; the person is invited again. Never used, it counts for ever as "can log in" ([F-52](docs/findings.md), 2), though no longer as the last administrator ([F-55](docs/findings.md), 8) | Before an organisation other than a trial is founded |
| **The confirmation page confirms three acts: inviting, revoking a passkey, and approving a proposal**; an act that waits is lost when the program starts again, and its link is asked for again ([F-52](docs/findings.md)) | The others with their stages |
| **The page of a proposal in the shell does not say what it proposes**, and offers "Approve" also where it is approved already: the confirmation page says so | The card of a proposal (D-368), stage 3 |
| **One whose membership has ended can still log in**, and add a passkey: ending a login is not built ([F-55](docs/findings.md)) | Stage 3, and before a door opens to the outside ([B-25](docs/decisions.md)) |
| A link for another device, not opened, is lost when the program starts again; the person makes a new one ([F-55](docs/findings.md), 9) | None needed |
| "Check only" while a form is typed (D-279): a refusal is told when it is sent | Slice 5 |
| A trial is a test kernel on the local machine, never the preview's server: a passkey needs an address with a domain and HTTPS, which there is none of yet | With a domain |
| An invitation made while the clock ran far ahead is dead once the clock is right, and a founder has no other; for a trial, a new one is begun | Before an organisation other than a trial is founded |
| **Of the limits, not built** ([F-57](docs/findings.md)): where a flood comes from, in the log; the operator changing a limit; the load of questions; the summary told to administrators | The first, before a door opens to the outside; then stages 2 and 3 |
| **Not closed:** a server starts the program again by itself, and a start opens writing once the chain passes its check, though a change of the very last record was met before; only the operator should ([F-59](docs/findings.md)) | Before an organisation is served from a server |
| No alarm tells the operator of a fault ([F-59](docs/findings.md)): it is in the log alone | With the operator's tools |
| Which of several new entities of one name a missing or misplaced part belongs to: a refusal of the call's form names the part alone. No kind takes several yet | The first kind that does |
| The description of the doors generated from the modules; a kind that does not exist is refused by the write gate, not at the door | Slice 4 |

### The review of 16 December 2026

Before the shell is built further, four separate sessions checked everything built so far against the text of the standard and the specification. **None of the four parts conformed fully; the architecture stands.** Repaired in this order, each part checked again by a separate session before its request to merge. *Confirmed* — tried again, or read in the code, by the agent that repairs; the others are confirmed when their part is repaired, or struck out with the reason.

| Part | What was found | Status |
|---|---|---|
| **Base modules** | Who may do what, and who sees what: [F-22 – F-25](docs/findings.md) | Repaired, 17 December |
| | An act of identity that no one confirmed is refused by no one ([F-26](docs/findings.md)); an entity said to have been something else before escapes the rules ([F-27](docs/findings.md)) | Decided; built with the write gate (1e) |
| | Merging two records of one person, which the fence of F-18 forbids ([F-28](docs/findings.md)) | Decided, 20 December: by an administrator only; the fence built with the write gate (1e) |
| | A role planned ahead could not be withdrawn, and one given twice came back after it was removed | Repaired, 17 December ([F-29](docs/findings.md)) |
| | The organisation's name may be changed by anyone with a path, a direct fact or another module's kind (*confirmed*). `is_administrator` and `may_invite` can be widened by any module installed; any module may say a proposal approved was carried out. One who may add facts directly can say of a person that they are an organisation too, and no one can take it back (F-18) | To decide before freezing |
| **Kernel** | A break found in the chain while running did not close writing. A redacted value was still given by door 6, and not destroyed. A damaged attachment was given, and kept when uploaded again. After a crash the open segment was not forced to the disk before the indexes followed. "Writing closed" answered for an action that was recorded. A property not registered was taken by door 1, then stopped door 5 | Repaired, 17 December ([F-30](docs/findings.md)) |
| | What a writer is told when it is not known whether an action was recorded | Decided, 20 December: an answer of its own, "not known whether this was recorded" ([F-32](docs/findings.md)); built with the write gate (1e) |
| | An action's authority and confidence are plain text in the journal, where redaction never reaches (*confirmed*; kept for ever) | Repaired, 18 December: kept with the values ([F-31](docs/findings.md)) |
| **The graph's compiler** | Names, types, and units inside formulas are not checked (*confirmed*). A wrong unit or an unknown choice is accepted for money and settings. A computed property may be stated as a fact. Some sound modules are refused, some names too loose | Repaired, 18 December ([F-33, F-34](docs/findings.md)) |
| **The checker of manifests** | It passes every one of fifteen breaches tried — a grouped or renamed import, the program calling the kernel's door 1 (*confirmed*). The rule for the shell is not built | Repaired, 19 December ([B-4](docs/decisions.md)). Which paths are the doors' is added to the shell's rule with them (1g) |
| **The architecture** | "Every fact of an action refers to its file" (F-5, 4) opens a file to more readers than the specification does. The order of a form's fields is said in two ways by the specification | The order of fields decided, 21 December: by a heuristic of the generated base, and set by a view ([F-48](docs/findings.md)). The file, to decide before slice 5a, with the files of proposals ([F-61](docs/findings.md)) |
| | Components that call each other both ways, which two Rust crates cannot do (found with [B-4](docs/decisions.md)). **In stage 1:** the module lifecycle runs examples through the evaluator, the write gate, and the read gate, and they ask it which module set a kernel uses. Later: the clock with the write gate and with the evaluator; the module lifecycle with identity, with the doors in, and with the doors out | Stage 1's decided, 20 December ([B-7](docs/decisions.md)): the question's form is in the graph's door 1. Those of stages 4 and 5 are listed by a test, and decided before the work of their stage |

### Stage 0 — preparing (done)

A server is installed from nothing by the recipe, and a signed build installs itself — tried on a local virtual machine, then on the preview's VM on AWS, where `preview-5` installed itself on 12 Dec 2026.

**The handing over, completed on 13 Dec 2026** (D-399): the implementation guide, the decisions about building, and the progress moved here from the specification's repository, which now holds the specification only; findings wait here and are folded into it at the end of each stage; the rules of work rewritten, with a hook that refuses an edit of the specification or the standard, and one that formats Rust after an edit.

## For coding agents

Read [`CLAUDE.md`](CLAUDE.md) first.
