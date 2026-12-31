# C1 — Kernel — for building

*In short:* how the kernel ([C1 — Kernel](../../../specification/spec/3-components/c1-kernel/README.md)) is built: its build sheet, what each stage builds of it, when each door is first built, the storage chosen — a journal of our own, SQLite and DuckDB, one folder per organisation — and how each part is tested, the joint session on storage and speed with its numbers and open risks, the lessons behind the kernel's rules, and the tests and numbers left to implementation. The specification of the kernel — what it does and promises — is in [its folder](../../../specification/spec/3-components/c1-kernel/README.md); this file holds only who builds what, when, and how it is checked.

## Build sheet

*Derived from the specification of the component and the files it links; no new decision.*

| | |
|---|---|
| **Doors it offers** | Thirteen numbered doors, and finding an action by its actor and request key: [its doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors) (D-48, D-364). To the write gate (C4) — 1 add an action, or a group, under the order guard; 2, 5, 10; 7 held for this actor?; 8 record a rejection; 9 the time zone at its correction; 13 the kernel's state. To the evaluator (C3) — 2 – 6 and 10, door 3 with its counted variant for the meta view (D-356); door 6 the stream of changes, C3 its one follower for meaning (D-109); 13. To the module lifecycle (C10) — 2, installation facts (D-65); *D-364:* 9, to make and discard test and example kernels, and to write the register of the number of values (D-46) — *F-6:* and of the mark `searchable` — and the default time zone. To the read gate (C12) — 7 fetch a file and its holders, 8 read rejections, 10, 11 search, 12 actions by actor or kind, 13 (D-110, D-355, D-364). To reactions (C5) — 13, which clock (D-188). To the doors in (C6) — 7 store an upload with its uploader (D-194, D-364); to presentation (C13) — 7 store a document's file (D-354). To identity (C7) and operator procedures — 9. To export, once released by C12 — 6 |
| **Doors it uses** | Not stated: the text names no call of the kernel to another component. The recorded time and the order number are given to it by C4 ([action and fact](../../../specification/spec/3-components/c1-kernel/03-content.md#action-and-fact)) |
| **What it keeps** | **Per organisation, in its folder** ([physical form](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form), row 1): **the truth** — the journal in closed segments, each action chained to the one before, each record with its format's version; the value store, every value; the rejection records, a journal of their own; the attachments by fingerprint, each with its list of holders (D-306) — the waiting room's holders with the uploader and the instant (D-364) —, orphan files removed after 24 hours (D-196); the register of the number of values (D-46), of the mark `searchable` (F-6), and of the default time zone (D-364); installations as ordinary facts. **Derived, rebuilt:** the per-entity index, the indexes by action, by outside identifier, and for search, in SQLite; the two-range cards, in DuckDB. **Held in the folder for others:** the local module store and the drafts (D-171), the record of releases (C12, D-179), the store of identity (C7, D-174, D-177), the notes "attempt started" of the doors out (C11, D-211). Only the truth is backed up — continuously, recovery to any position of the last 30 days, backups encrypted per organisation (D-219) |
| **Kinds of action or forms it owns** | **Forms:** the form of an action and of a fact (D-43); the standard's six fact kinds and seven value types, the rules that keep the record whole checked again (D-44); the four kinds of kernel (D-40); the format of the journal (D-153). **Kinds of action:** none of its own — the kernel knows no meaning (D-32); the birth action (D-41), redaction (D-55), and "restore the previous value" (D-76) pass the write gate; the base modules it rests on are listed in [relation to the model](../../../specification/spec/3-components/c1-kernel/03-content.md#relation-to-the-model) |
| **Codes of refusal** | `writing_closed`, with C4 (D-240) ([§4, the catalogue of codes](../../../specification/spec/4-cross-cutting.md#the-catalogue-of-codes)). The kernel's own refusals — the order guard, a rule of form found again — are errors to C4, never rejection records (D-44, D-48); a code for them: not stated. `redacted` is a mark of a value, not a code (§4) |
| **Stages** ([stages](../2-stages.md#stages)) | **1** — the kernel: the journal, the value store, two times, corrections (D-322); the birth of a main kernel at founding, and the bare birth of an example kernel ([what stage 1 takes from later stages](../2-stages.md#what-stage-1-takes-from-later-stages), D-350). *D-364:* derived stores, each only as far as its capability needs (D-322) — **1**, the per-entity index, the index by request key, the index of references (door 10), and the search index; **2**, the two-range cards; **3**, the indexes by actor and by kind. **5** — test kernels (D-364). **6** — scenario kernels. **8** — the tests of reliability, the load test at Nusantara's size, many organisations on one server, export and relocation verified, erasure and retention. Per door: [when each door is first built](#when-each-door-is-first-built) |
| **Tests** | The standard's conformance examples on reading facts and the system's own cases beyond them ([reading at two times](../../../specification/spec/3-components/c1-kernel/03-content.md#reading-at-two-times)); the tests named per row of [physical form](#tested-in-implementation) and for [the standby](#tested-in-implementation); the four needs of reading and the paths kept as design, in the load test of the whole system ([the guide's testing](../3-testing.md#speed-and-load), step 3 of measuring, not a stage of building; D-370); the triggers of the open risks of [the closing](#the-joint-session-on-storage-and-speed--its-closing); the minimal mechanical tests of [the guide's testing](../3-testing.md#the-method) (D-128, D-135) |

## When each door is first built

From [its doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors) (D-48, D-364), derived from [stages](../2-stages.md#stages) with [what stage 1 takes from later stages](../2-stages.md#what-stage-1-takes-from-later-stages) (D-350).

| # | Door | First built in stage |
|---|---|---|
| 1 | **Add an action** | **1** — the kernel (D-322) |
| 2 | **Facts that hold** | **1** |
| 3 | **Scan one property** | **1**; several properties at once, from the two-range cards, **2**; the counted variant for the meta view, **5**, with the health measures (D-364) |
| 4 | **History** | **1** — two times (D-322) |
| 5 | **Whole entity** | **1** |
| 6 | **Stream of changes** | **1**; for export, **8** |
| 7 | **Attachments** | **1** — storing an upload with its uploader, held for this actor, fetching a file for C12 (D-354, D-364); storing the file of a document issued, **7** (D-354) |
| 8 | **Rejections** | **1** — recording, built with the write gate (step 1e), whose reading of a request gives a rejected action its form; reading them for C12, **3** (D-354) |
| 9 | **Managing kernels** | **1** — the birth of a main kernel and of an example kernel, the registers (D-350, D-364); test kernels, **5** (D-364); scenario kernels, **6**; export, relocation, destruction, **8** |
| 10 | **Who refers to this entity** | **1** |
| 11 | **Search by written values** | **1** — for picking a reference (D-355, D-364) |
| 12 | **Actions by actor or kind** | **1** — one action that proposes, by its identifier (F-65); **3** — the lists (D-364) |
| 13 | **The kernel's state** | **1** (D-364) |


## By stage

*D-370:* the load test grows from stage 1, and runs in full at stage 8 ([stages](../2-stages.md#stages), D-322). Each item below is part of it — step 3 of measuring, not a stage of building.

- *From [how each path of work is served](#how-each-path-of-work-is-served):* the paths kept as design — path 4, imports beside real writing in path 5, path 6, and the four reading needs — are tested in step 3 of measuring, the load test of the whole system ([testing](../3-testing.md#speed-and-load)).
- *From [physical form](#tested-in-implementation):* every test named in the physical form is run in step 3 of measuring ([testing](../3-testing.md#speed-and-load)).
- *From [the closing](#the-joint-session-on-storage-and-speed--its-closing), the open risks:* the trigger of Nusantara's heavy report at two times, and of writing one after another in little memory, is the load test of the whole system — step 3 of measuring ([testing](../3-testing.md#speed-and-load)).

## Physical form — the storage chosen

*What the kernel's storage promises — what is kept, backed up, and recovered — is in [the specification's physical form](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form); this section holds how it is built and tested.*

*(D-153)* **The physical form**, at the level of principles and shape, on paper (D-125, D-149): the detail comes in implementation, where every test named here is run ([testing](../3-testing.md#speed-and-load)). It rests on the stack of v1 — a journal file of our own, SQLite, DuckDB, embedded ([§5](../../../specification/spec/5-technology.md#specification), [the inner technology](../1-technology.md#the-stack-of-v1), D-151) — and on [the layers of storage](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form).

*(D-121)* **Custom only where Uniti is specific:** the data model and the format of the truth, the journal, are the system's own; the indexes, the column engine, search, the storage engine, and operations are existing engines, each replaceable later by our own, one at a time, behind the kernel's doors. **A fully custom database is out of v1:** the proof that data is never lost is costly. DuckDB holds only derived storage, so a change of its file format costs a rebuild, nothing more.

*(D-117)* **Why a journal as the truth.** Rows per fact are the facts rearranged, written alongside. *Why:* a journal makes "only appended, enforced" simple, makes the export of the journal, with its value store, the export of the truth (D-370), and its format can be simple and documented to last. *Not chosen:* a ledger alone, one row per fact as the truth — about ten rows and their indexes per action, and the truth tied to a database's tables; a journal alone — no fast reading per entity.

| Row of the specification | The storage chosen |
|---|---|
| 1. Each organisation's data, kept apart | **One folder per organisation** (D-121), holding everything the row lists — the truth, the local module store and the drafts, the record of releases, the store of identity, the notes "attempt started" of the doors out; the vault encrypted by a key of the installation kept apart from the folder (D-177) |
| 10. Attachments | Files named by their fingerprint, in the organisation's folder, outside the databases; object storage in a cloud only as an optional addition (D-120) |
| 11. Indexes | Per entity, by action, by outside identifier, and for search, in SQLite, as derived storage; the two-range cards in DuckDB. The search index is done by the built-in search, with no added engine (D-122). **Indexes by action:** two small indexes, (actor, position) and (kind of action, position), one row per action; by request key its own index (D-28); by time none needed (D-119) |

*F-2:* **the exact writing of the journal** — one line per action, written as a module document is, chained by SHA-256, each record naming its group; segments of 64 MiB; what a crash leaves past the last confirmed group cut on opening — and **the value store** holding every value and every action's own words — its name, reason, confidence level, and basis of authority (*F-31*) —, in SQLite: [the findings](../../findings.md). In the organisation's folder: `journal/` and `values.sqlite`.

*F-58, B-22:* **the records of rejections** — `rejections/`, a journal of the same writing whose records hold a `rejection`, and `rejected.sqlite`, a value store of their own, which also holds each request key with the position of its record. **The fingerprint of what was sent** (*F-38*) is kept with an action's own words, under `<action>/sent`, and destroyed with any value of that action.

*F-61:* **what an action proposes** is in the same record, its words and values in the same value store; `index.sqlite` holds only the identifiers of its facts (`indexed_proposed`) and its files. The guard holds its facts to what it asks of facts recorded.

*F-15:* **a journal that ends before what is known to be confirmed is a broken chain** — known from a note the value store keeps with every group, and from the derived indexes. A backup holds the journal and the value store at one position; a restore brings no index back.

*F-21:* **a kernel is open once at a time** — `kernel.lock` in the organisation's folder, locked by the operating system while the kernel is open; another opening, in the same program too, is refused. **A value missing or damaged** is noted by the derived indexes when they are built (`indexed_unread`), and doors 10 and 11 are refused while its fact is in force at the times asked; put back, the next opening builds the indexes again — beside the old, in one transaction, swapped only when whole, which needs the disk for both for a while. Indexes of another format cannot be read, so they are dropped first.

*F-97:* **the entities of a concept are found without reading the others**: `index.sqlite` holds each type by the concept it names (`indexed_type`), beside the facts of a property by their position, and door 3 answers what a scan of every type would. A type that is not known, redacted or not read, is given for every concept; past a broken chain with something withheld, every type is read. A type whose stored value is not what the index took from it is refused to whoever asks for what it was, as at door 10 (F-21). **The indexes of an older format are built again at the next opening** — 2.8 s for 20,000 actions of 120,000 facts, 34 % larger than before.

*F-30:* **a value redacted is destroyed** in `values.sqlite`, after the journal holds the redaction and before the indexes take it, so that catching up finishes what a crash stopped. SQLite's `secure_delete` overwrites what is deleted, but not the copies left in a page when its rows are moved (28 of 50,000 values found again, in the separate check). So **the values are rows only ever added at the end and never taken out** (`held_value`), their keys in a table of their own (`held_key`); a value destroyed, or forgotten after a crash, is written over with as many spaces, in place. The tables of `index.sqlite` that hold texts are copied to new ones at every group that redacts — the references too when one was redacted —, the old dropped and so overwritten whole; catching up does it once at its end, marked in the indexes so that a crash does not lose it. Then both write-ahead logs are emptied (`wal_checkpoint(TRUNCATE)`). Both databases keep their temporary tables in memory (`temp_store`): SQLite would write them, values included, to the system's own temporary folder. A new version of SQLite is tried against the test that looks for twenty thousand values in the file. **A chain found broken** is noted in the file `chain-broken` until the whole chain holds: an opening with the note reads the whole journal, about a second for each 60 MB (F-15). **A group the disk refused** is cut from its segment; a failed cut closes writing until the next opening. *Not built, with no stage yet:* the check of closed segments in the background within 7 days (D-243) — it needs a program that runs the kernel (step 1e) —, and the pointer to a place (D-274, D-290) in the form of a fact. *Left for the action that redacts* (D-55): the content of attached files, rejection records, backups.

*F-4:* **the register** — the kernel's kind, its zone as an offset, one value or many per address — is kept in `values.sqlite` with the values; **the derived indexes** in `index.sqlite`: the per-entity index (entity, property, position, place), the references by the entity referred to, and the actions by position, identifier, and actor with request key, each action's frame — the action without its facts — kept for provenance. No value but a referred identifier is kept there. The guard reads from them, per group, only what the group names. They follow the journal with no wait of their own for the disk (path 1), are caught up on opening and before each group — the journal read from the record before the position needed, found by its place in its segment (F-15) —, and are dropped and built again when another format is found. The per-entity index has a second order, by property, for door 3 (F-16). *For now* catching up reads the journal action by action, a thousand to a transaction, and building them again takes the whole journal in one (F-21); the bulk rebuild of path 7 comes with the load test.

*F-5:* **the attachment store** — `attachments/`, each file under its SHA-256, written to a temporary name, forced to the disk, then named — and its **waiting room** in `files.sqlite`; the files each action names are kept in the derived indexes, so a file's holders and "is it named?" are read from there. Orphans are removed when the program asks, with the time from the clock; *for now* nothing asks, until the program runs the kernel (step 1e). Copying a file to the standby before its action is confirmed (row 10) comes with the standby.

*B-8:* **an action not yet recorded** may be given to doors 2, 3, 4, 5, and 10, which then answer as if it followed the last one (`store/src/reading.rs`, `Plus`); its facts take the same steps of reading, and nothing of it is kept. Door 2 also answers for facts by their identifier, and door 4 for the valid times alone, from an index of them.

*F-6:* **the search index** is in `index.sqlite`, in SQLite's own full-text search with the tokenizer `trigram`, which finds any three letters in a row without reading every value; a text of fewer than three letters reads the values of the properties asked. It holds the text of the properties the register marks `searchable` and follows the marks at once — a mark taken away removes the text, a mark added to a property with facts builds the derived indexes again. A redacted text is overwritten in the file (`secure_delete`, and the full-text index's own). The values that match are then read at *T*, as door 2 reads them, so only what holds is given.

### How each path of work is served

*(D-117, D-155)* *Confirmed by measuring* (D-155): paths 1, 2, 3, 5 (in bulk), 7, and 8. *Kept as design, tested in implementation* ([testing](../3-testing.md#speed-and-load)): path 4, imports beside real writing in path 5, path 6, and the four reading needs. What each path promises: [the specification](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form).

| Path | How it is served |
|---|---|
| **1. Writing one action** | Only three steps are held in order: "still valid?", numbering, durable storing; checking runs in parallel (D-97). **A single writer per kernel** orders checked actions in memory and stores them **in groups**, one wait for disk and copy per group. **Only the values and the journal wait for the disk**; the per-entity index and the cards follow, and on start what they lack is built again from the journal (D-142). Kept values read by the write gate live **in the evaluator's memory, outside the disk transaction**, updated in order right after each group is stored; the gate waits for the evaluator's position, so it never judges with a value behind (D-106). *Not chosen:* one transaction per action with a lock, as the PoC; consensus over many machines |
| **2. Light and medium reads** | From kept values in memory, or from the facts of one entity through **the per-entity index** — entity, property, valid time, position. A past *T* as known now: from timelines; as known then: from that entity's facts. One item is always answered with the latest value — if kept values lag, the evaluator waits briefly or computes from the facts |
| **3. Heavy reports, now and past** | **The two-range cards**: every fact with valid from / until and known from / until, possibly several rows per fact after a backdated change; reading at two times becomes a range filter in a column engine, **embedded**. The cards are derived: rewritten on a backdated correction, always rebuildable; the journal stays only appended. The evaluator computes in memory, in batches of entities; rules are never translated into SQL (D-148). *D-370:* the analytical copy — the cards — is derived storage beside the journal; whether heavy reports run on the standby is set by the load test. Cards are the kernel's; summaries the evaluator's |
| **4. Following the stream of changes** | Every follower keeps **a bookmark** (the position read). The evaluator follows on the main machine, in memory, never behind for what the gate reads; the analytical copy — the cards, derived storage beside the journal — follows at most 5 seconds behind (D-370). A giant action — a backdated change of tariff on hundreds of thousands of policies — may hold other writers waiting; the fix to test: the work split per entity across cores, the order kept per entity, totals merged at the end |
| **5. Migration in bulk** | Stored in groups; values read by rules updated per action; other kept values and the cards **built at the end**, in bulk |
| **6. Many organisations** | **One folder per organisation**. **Sleep:** a snapshot of kept values to disk, then released from memory. **Wake:** load the compiled model and the snapshot, replay the actions since. Organisations on **the same module versions share one compiled model** in memory. Heavy reports from the cards; whether on the standby is set by the load test (D-370). One path for all organisations, small ones included, with no special path without cards |
| **7. Rebuilding derived storage** | **In bulk, in parallel**: the whole journal read, sorted, written into the per-entity index and the cards; **kept values computed from the cards per entity** — allowed, since a kept value equals a calculation from the facts. Built beside the old, then swapped at one position — the same mechanism as preparing the next module set (D-106). Snapshots serve recovery too |

### Tested in implementation

Every test named here is run in step 3 of measuring, the load test of the whole system ([testing](../3-testing.md#speed-and-load)). Rows as in [the specification](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form).

| # | Topic | Tested in implementation |
|---|---|---|
| 1 | Each organisation's data | Rebuilding within its targets ([§6](../../../specification/spec/6-targets-and-conformance.md#targets-and-failure-criteria), criterion 10) |
| 2 | The journal | The chain checked on start, in the background, by the standby, and on export; a failure closing writing (D-238, D-240, D-243) |
| 4 | Redaction | No value left after a redaction, except in backups of at most 30 days |
| 5 | Backup and recovery | Recovery to a point in time, with identical results |
| 7 | Upgrades | An upgrade under load |
| 9 | Export and relocation | Export, load, the same fingerprints |
| 10 | Attachments | A machine failing right after a confirmation: the attachment is there |
| 11 | Indexes | The time of rebuilding |

*(D-154)* **The standby.** The weakest point of stack B (D-151): replication and moving to the standby are assembled by us, in the layer where losing one confirmed action cannot be traded. Tested in implementation: cutting the power and crashes; a machine failing during writing, with no confirmed action lost; the switch within 15 minutes; the old machine coming back and refused. If stack B fails them, stack A is tried, and only the technology of storage is reopened (D-151).

### Product facts checked for part S3 (13 Nov 2026)

Checked against the sources named, on 13 Nov 2026. Facts, not decisions.

| Product | Facts | Source |
|---|---|---|
| PostgreSQL | The latest stable major version is 18 (18.7, 12 Nov 2026); version 19 is at release candidate 2. The PostgreSQL licence, permissive | [postgresql.org](https://www.postgresql.org/) |
| PostgreSQL, many databases | Each database has its own copy of the system catalog; connection pools are per database; no documented limit on the number of databases was found | [AWS guidance on PostgreSQL for many tenants](https://docs.aws.amazon.com/prescriptive-guidance/latest/saas-multitenant-managed-postgresql/matrix.html) |
| SQLite | Version 3.54.1 (16 Oct 2026); public domain; one writer at any instant; at most 281 TB; its makers advise client/server when many writers cannot queue or the data grows to the scale of terabytes | [When to use](https://sqlite.org/whentouse.html), [limits](https://sqlite.org/limits.html), [changes](https://sqlite.org/changes.html) |
| DuckDB | Version 2.0.0 LTS (21 Oct 2026), supported until at least October 2027; MIT; the intellectual property is held by the non-profit DuckDB Foundation, whose statutes keep it under MIT; runs in-process, with a client-server protocol added in 2.0 as an extension; versions before 2.0 cannot read files created by 2.0 | [Announcement of 2.0](https://duckdb.org/2026/10/21/announcing-duckdb-200), [FAQ](https://duckdb.org/faq) |
| RocksDB | Dual licence, Apache 2.0 or GPLv2; maintained by Meta; version 11.8.1 (28 July 2026) | [Wikipedia](https://en.wikipedia.org/wiki/RocksDB) |
| XTDB | MPL 2.0; JUXT, its company, has been acquired by Grid Dynamics | [GitHub](https://github.com/xtdb/xtdb), [announcement](https://discuss.xtdb.com/t/ann-juxt-to-become-part-of-grid-dynamics/497) |
| MCP SDKs | Official SDKs exist for Go and for Rust; their tiers were not verified | [SDK tiers](https://modelcontextprotocol.io/community/sdk-tiers) |

**Not checked:** that SQLite's file format has been stable for over twenty years — stated from memory, with no source.

## The joint session on storage and speed — its closing

*(D-155)* The joint session on storage and speed (D-111) was closed by its part S9; what was left after measuring was decided on paper, without new code (D-149). Its hypotheses are settled in [the specification's physical form](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form) and in [how each path of work is served](#how-each-path-of-work-is-served) — which were confirmed by measuring and which are tested in implementation; the changes it brought are in [doors](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors) 1 and 3, and in [C3, what is kept ready](../../../specification/spec/3-components/c3-evaluator.md#what-is-kept-ready) — the evaluator kept in memory per organisation while it is awake, inside the one program, its kept values limited in memory and kept on disk past the limit (D-150, D-370). The numbers it leaves open: [C1 closing](../../../specification/spec/3-components/c1-kernel/06-closing.md#closing).

*(D-125)* **The three questions of the session:**

| # | Question | Answer |
|---|---|---|
| 1 | Can the language and the technology be used? | **Yes.** Rust passed its gate (D-129); the module format (D-131), the small compiler (D-138), and the core (D-140) passed; the stack of v1 is decided (D-151) |
| 2 | Do the components already designed run together, with correct results? | **Yes.** The flow module → compiler → write gate → evaluator → kernel gave the reference's results byte for byte, every planted fault caught, run again from the start (D-140, D-145) |
| 3 | Is the speed reasonable against the targets? | **Mostly.** At Nusantara's volume every target met — two thin — except the heavy report, failed by computing, not storage (D-147, D-148); the insurer's scale an estimate (D-124). What falls short is an open risk with a trigger, below |

**Open risks, each with its trigger:**

| Risk | Where it stands | Trigger |
|---|---|---|
| Nusantara's heavy report at two times, ≤ 10 seconds | 66 – 74 s; reachable only with summaries kept ready (D-148) | The load test of the whole system ([testing](../3-testing.md#speed-and-load)) |
| Writing one after another in little memory | 42 actions a second at 15 million in 2.5 GB, measured with a warm cache (D-150) | The same |
| The insurer's valuation, ≤ 1 hour | An estimate of about 1.4 – 5.8 hours (D-147) | The insurer's scale in full, before v1 is offered to a large organisation (D-124) |
| Stack B's reliability — replication and backup assembled by us; SQLite at the scale of terabytes, RocksDB in reserve | Designed on paper (D-153, D-154) | Its tests in implementation; if they fail, stack A (D-151) |

*(D-124)* **The insurer's scale is an estimate from a curve, not a proof.** Its full test, on a reference machine, is due **before v1 is offered to a large organisation**; if it misses, only the technology of storage is reopened — it sits behind the kernel's doors. The prototype's numbers are read with headroom: the read gate and reactions were not in it, and both add work per read and per write.

## Lessons behind the rules

*(D-363)* What the PoC and the prototype taught, each linked to the rule it stands behind. The rules are in the specification; the history is in [the log](../../../specification/log.md).

| Rule | Lesson |
|---|---|
| [Fact kinds](../../../specification/spec/3-components/c1-kernel/03-content.md#fact-kinds-values-and-entities): checking their rules is split as a double guard, the write gate and the kernel (D-44) | Like the PoC's double guard: triggers plus revoked rights |
| [Values](../../../specification/spec/3-components/c1-kernel/03-content.md#fact-kinds-values-and-entities): numbers kept as exact decimals (VALUE-4) | Unlike the PoC, which kept every value as text |
| [Door 3](../../../specification/spec/3-components/c1-kernel/04-doors.md#doors): the kernel filters and hands the properties sorted per entity; the evaluator joins and computes (D-155, D-148) | Joining two properties is the most expensive work in storage by fact, as the evaluation of the PoC showed |
| [The value store](../../../specification/spec/3-components/c1-kernel/05-physical-form.md#physical-form), row 3: every value, not only personal data | The prototype stored every value so and met its targets (D-140, D-142) |

## Other notes for building

- *From [the closing](../../../specification/spec/3-components/c1-kernel/06-closing.md#closing):* the numbers this specification leaves open — the limit "too costly" of the evaluator, in counts of work (D-102); when hot items are queued (D-97); what counts as cheap (D-102) — are set in the load test.
- *From [the closing](#the-joint-session-on-storage-and-speed--its-closing):* **the minimal mechanical tests** are those of [testing](../3-testing.md#the-method): the method of proof and the checks kept (D-135), the judge as a ladder (D-128). Nothing is added.

## Background — the first kernel design

Background, not decisions. Checked on 28 Oct 2026 against the first design (`../../../archived/`) and the standard.

- **The reason for the kernel:** ordinary enterprise systems keep the outcome of a decision and throw away its meaning (context, reasons); storage is now cheap and AI is good at using what was thrown away. Generating tables and forms from metadata is not new (ERPNext has done it for over ten years), so **what sets Uniti apart is being a substrate of evidence**: storage as claims with provenance in every field, not data overwritten.
- **The PoC's kernel differs from the standard in its implementation**, not its concept: recorded time from the caller, the reading rule, source kinds in the schema, values as text, confidence per fact instead of per action. No code of the PoC is used in v1 (D-156; [§5](../../../specification/spec/5-technology.md#specification)).
- **Definitions live in the graph, not the log:** modules are used across organisations, while a kernel belongs to one; the kernel records only their installation, at two times.
- **A warning from the first design:** keeping the kernel small **does not remove complexity, it moves it** to projections and the translator of rules. The kernel is the easiest part to build; its value is not that it is hard but that it **cannot be fixed later**.

**Sources of this background** (moved from the kernel's specification, D-363):

- From the first kernel design (`../../../archived/06-SPEK-KERNEL.md` §1–2), confirmed against the standard and the system design on 28 Oct 2026.
- **The first kernel design** (Aug 2026, the basis of PoC 1): `../../../archived/06-SPEK-KERNEL.md`, `01-ARSITEKTUR.md`, `07-LAPISAN-DAN-BI.md`. History, not a source of truth; read for the reasons behind the design.
- **What P2 carried over from P1:** `PoC/P2.md` §2.
- **An observation store, when added, linked to the kernel by the same entity identifiers**, as in the first design (`../../../archived/07-LAPISAN-DAN-BI.md` §3) — [concept](../../../specification/spec/3-components/c1-kernel/01-concept.md).
