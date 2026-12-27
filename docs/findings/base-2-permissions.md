# Base modules, part 2 — rights and roles

*Finding F-9, **approved** by the system's owner on 14 Dec 2026, with both recommendations: a member is given on purpose, apart from a recorded person; no one may add facts directly at birth — the content of the base module Permissions as far as stage 1 needs it: members and administrators, the rights the mechanisms read, "always at least one administrator who can log in", and the default read rules (D-392: approved by the system's owner before its code). **Amended on 15 Dec 2026** ([F-14](../findings.md)): the rules guard the data, not the name of the action. **Amended on 16 Dec 2026** ([F-22 – F-25](../findings.md)): a right is read at the time the action is recorded; a person's details are guarded by whatever path; what the read rules open. **Amended on 17 Dec 2026** ([F-29](../findings.md)): a role planned ahead is withdrawn by an act of its own. **Amended on 21 Dec 2026** ([F-44](../findings.md)): who may change a person is asked whatever the value, so that no guess is confirmed. **Amended on 24 Dec 2026** ([F-56](../findings.md)): who may change what is recorded is a change rule, a card of its own, no longer a constraint. **Amended on 28 Dec 2026** ([F-64](../findings.md)): a role planned ahead is withdrawn by a proposal too.*

**What the specification fixes** ([C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package); [C2 read rules](../../specification/spec/3-components/c2-model-store/09-read-rules.md#read-rules); [C4 who acts](../../specification/spec/3-components/c4-write-gate.md#who-acts-and-approval); [C10](../../specification/spec/3-components/c10-module-lifecycle.md); [C1 content](../../specification/spec/3-components/c1-kernel/03-content.md#relation-to-the-model)):

- Permissions is in the configuration layer (D-85). It holds roles; who may install; who may draft, freeze, and publish the organisation's own modules (D-164, D-168); who may add facts directly (D-196); recovery contacts; the constraint "always at least one administrator who can log in" (D-54, D-178).
- A role is a reference from another entity to the person, with its own start and end (CONCEPT-13).
- Permission to write is a constraint — *F-56:* a change rule, where it does not depend on the values sent —; who may read is a read rule; both read the reader's or the actor's roles from ordinary facts (D-82, D-94).
- "The responsible party" — the approver if there is one, otherwise the actor — so that an agent can do only what its person may (D-94).
- Birth: the founder is administrator; the administrator holds "may freeze", "who may install", and "record a person" (D-88, D-298, D-379). Who may invite and who may allow a client are content; allowing a client: every person, for themselves (D-175, D-176).
- Defaults of read rules: the organisation's own entity open to its members (D-186); private modules open to members, closed to outside parties and their agents (D-82); personal values open only where a rule names them (D-25).

## The module

| | |
|---|---|
| **Address** | `uniti-base/permissions` |
| **Layer** | Configuration |
| **Uses** | `uniti-base/system`, `uniti/party` |

## Roles — facts about this organisation

| Card | Label | On | Type | Notes |
|---|---|---|---|---|
| `members` | Members | `Organisation` | Many references to *Person* | The people who work in or for the organisation. Not every *Person* is one: a customer's contact is a *Person* too |
| `administrators` | Administrators | `Organisation` | Many references to *Person* | Each is a member |
| `direct_writers` | May add facts directly | `Organisation` | Many references to *Person* | The few granted the general door — an import, a migration (D-196). **Empty by default** |

A role starts and ends like any fact: its history shows who held it when.

## Rights — computed for a person, yes or no

Each is **open**: another module, or the organisation's own, may add a contribution that gives the right to more people ("the IT team may freeze"); none can take it from an administrator.

| Card | Label | By default, held by | Read by |
|---|---|---|---|
| `is_member` | Is a member | The members | Read rules |
| `is_administrator` | Is an administrator | The administrators | Constraints, read rules |
| `may_install` | May install | Administrators | The module lifecycle, installing (D-54) |
| `may_draft` | May draft the organisation's modules | Administrators | The module lifecycle (D-164) |
| `may_freeze` | May freeze the organisation's modules | Administrators | The module lifecycle (D-164) |
| `may_invite` | May invite | Administrators | Identity's acts (part 3) |
| `may_add_facts_directly` | May add facts directly | Those in `direct_writers` — no one at birth | The write gate, the general door (D-196) |

"May publish" (D-168) and recovery contacts come with their stages.

## The responsible party

| Card | Label | Gives |
|---|---|---|
| `responsible_party` | The responsible party | For the action being checked: its approver if it has one, otherwise its actor (D-94). A rule gives it both, since only a constraint, or a change rule (F-56), may read the action (CALC-40). Every rule of who may do what reads it — so an agent, never a person, can only act with the approval of a person who holds the right |

## Constraints

| Card | Rule | Refused with |
|---|---|---|
| `one_administrator` | There is always at least one administrator who holds a passkey not revoked — whose login has not been ended and who was not erased (part 3). An invitation is not enough, since it may never be used; only where no passkey was ever registered, as at the founding, is there none yet (F-55, 8) | "There must always be at least one administrator who has a passkey." |
| `administrators_are_members` | Every administrator is a member | "An administrator must be a member." |
| `who_records_people` | Recording a person: only when the responsible party is an administrator. An import of people, through the general door, is for those who may add facts directly | "Only an administrator may do this." |
| `direct_writers_are_members` | Everyone who may add facts directly is a member: the right is ended before the membership | "One who may add facts directly must be a member." |
| `role_given_once` | A person holds a role once at a time (F-29) | "This person already has this role, or it is planned for them." |
| `no_role_planned_after_its_end` | A role is not ended or withdrawn while the same person has it again from a later day (F-29) | "This person has this role again from a later day. Withdraw that first." |
| `withdrawn_before_it_begins` | Withdrawing is only for a role that has not begun when the act is recorded (F-29): at that time and before, the roles stay as they were (F-64) | "This has begun already. End it instead." |

## Change rules

*(F-56.)* Each is asked of the one who acts, whatever the value, before anything sent is compared with what is recorded; of an entity already there. Where another module guards the same property, both must say yes. The fourth, of a client's kind, is in [part 3](base-3-logins-and-agents.md).

| Card | Rule | Refused with |
|---|---|---|
| `who_changes_the_organisation` | **The members, the administrators, who may add facts directly, and the time zone change only when the responsible party is an administrator — by whatever path**: an act of its own, a fact added directly, a kind of action of another module (F-14). Of an organisation not yet there, at its founding, it is not asked | "Only an administrator may do this." |
| `who_changes_a_person` | The details of a person already recorded are changed by an administrator, or by the person themselves, **by whatever path, and whatever the value**: one who states the value already there is refused too (F-44); a new person may be recorded with them (F-23) | "Only an administrator or the person may change these details." |
| `who_changes_settings` | A setting of this organisation — its language, and those of every module — is changed only by an administrator (D-79), by whatever path | "Only an administrator may change this setting." |

**How a right is read** (F-14, F-22): **as it stood before the action**, so that no one uses a right the same action gives them; **at the time the action is recorded**, so that no date written on an act brings back a right already lost or one still to come, and a right holds until the end planned for it.

## Kinds of action

| Card | Label | The caller gives | Refused when |
|---|---|---|---|
| `add_member` | Make a person a member | The person | They are one already, or it is planned for them (F-29) |
| `end_membership` | End a person's membership | The person | They are still an administrator, or may still add facts directly; they are a member again from a later day |
| `appoint_administrator` | Appoint an administrator | The person, a member | They are one already, or it is planned for them |
| `remove_administrator` | Remove an administrator | The person | It would leave no administrator who holds a passkey; they are one again from a later day |
| `allow_direct_writing` | Allow a person to add facts directly | The person, a member | They may already, or it is planned for them |
| `end_direct_writing` | End a person's direct writing | The person | They may again from a later day |
| `withdraw_membership`, `withdraw_appointment`, `withdraw_direct_writing` | Withdraw a planned membership, appointment, or permission to add facts directly (F-29) | The person, a time at which it is in force — the moment it was to begin, or later —, a reason | It has begun; for a membership, a later role still rests on it |

**Founding** (part 1) also makes the founder a member and an administrator.

## Read rules — the defaults

| Card | Opens | To |
|---|---|---|
| `members_see_the_organisation` | This organisation: its name, time zone, language, installations, members, and administrators (D-186) | Members |
| `members_see_names` | The name of every member — personal, so named | Members |
| `members_see_actors` | Agents, outside systems, and the system — so that "who did this" can be shown | Members |
| `own_details` | A person's own name, e-mail, language, rights, and whether they can log in | The person themselves |
| `administrators_see_details` | Every person's name, e-mail, language, and whether they can log in and their rights (F-24) | Administrators |
| `administrators_see_direct_writers` | Who may add facts directly (F-24) | Administrators |

**Everything else stays closed**: a person who is not a member, and an outside system, see nothing of these. An agent reads only what both its person and its workflow allow; a chat with no workflow never reads a personal value (D-26, D-180).

## Examples

1. **Nusantara is founded.** Sari is recorded as a member and administrator in the same action. She may invite, install, and freeze from the start; no one may add facts directly.
2. **Sari makes Rina a member.** Rina now sees the organisation and her colleagues' names, but not their e-mails; she sees her own e-mail. Pak Joko, a customer's contact recorded as a *Person*, is not a member: he sees nothing, and cannot be invited — an invitation is only for a member (part 3).
3. **The last administrator.** Sari appoints Budi; then she removes herself — accepted, Budi remains. Budi tries to remove himself — refused: no administrator would be left.
4. **An agent cannot do more than its person.** Rina's Claude records a new person, with Rina as approver — refused: the responsible party is Rina, not an administrator. The same with Sari as approver — accepted.
5. **A migration.** Sari allows Dewi to add facts directly for an import of last year's sales; Dewi imports through the general door; Sari ends it the next day. Before and after, Dewi's import is refused.
6. **No way around** (F-14). Rina, a member, appoints herself: refused. Dewi, who may import, writes herself among the administrators: refused; an import by Sari may. A shop module whose "greet" quietly makes a person an administrator: refused for Rina. Budi, an administrator until 10 December, appoints himself on the 12th with the date of the 5th: refused.
7. **A handover planned ahead** (F-22). On the 20th Sari appoints Budi from the 25th, and ends her own role that day. Until then Sari acts as before and Budi may not, whatever date he writes; from the 25th it is the other way round.
   **Withdrawn** (F-29). On the 21st Budi says he has no time: Sari withdraws his appointment, with that reason, and on the 26th he may not. Had she appointed him from the 21st too, it is refused until the planned one is withdrawn.
8. **An import changes no one** (F-23). Dewi, who may import, brings in Pak Joko with his e-mail: accepted. She writes another e-mail for Sari, or later for Pak Joko: refused.
   **Nor confirms a guess** (F-44). Rina, a member, says that Sari's e-mail is what she guesses it to be: refused, in the same words for a right guess and a wrong one.
9. **The language setting.** Rina changes the organisation's language — refused: only an administrator may.

## Left to other parts

| What | Part |
|---|---|
| Inviting, passkeys, ending a login — which "can log in" reads —, allowing a client | 3 — logins and agents |
| "Change a setting", "correct a value", and the other generic kinds | 5 — repairing data |
| "May publish", recovery contacts, advance approvals, default read rules for the model itself and for messages out | Their stages |
