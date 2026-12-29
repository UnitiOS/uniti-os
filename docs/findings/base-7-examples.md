# Base modules, part 7 — the examples, first in words

*Finding [F-87](../findings.md), **proposed**, 30 Dec 2026 — nothing here is approved yet but the texts it refers to. The base modules hold rules and no examples, and a module cannot be frozen so. This part holds the list of what needs an example, the groups in which the system's owner approves them, groups 1 – 6 in full, and groups 7 and 8, which are mechanical, in one sentence each. An example is written into [`content/uniti-base/`](../../content/uniti-base/) only once its group is approved (D-392).*

*Follows: the specification v1.0.6; the standard v0.1.0; F-7, F-9 – F-14, F-22 – F-29, F-44, F-55, F-56, F-62, F-64 – F-70, F-78, F-88.*

## Group 1 — who gets in, and who decides that?

Nusantara has one administrator, Sari. Rina and Budi work there. Pak Joko is the contact of a customer.

| # | The situation | What is tried | What should happen, and the words told | Rule it proves | From |
|---|---|---|---|---|---|
| 1.1 | Rina is not known to the system yet | Sari, the administrator, records her: "Rina Hartono" | **Accepted.** Rina is recorded as a person, and nothing more: she is no member yet | `who_records_people` | part 1, example 2 |
| 1.2 | Rina is a member, not an administrator | Rina records Pak Joko | **Refused:** "Only an administrator may do this." | `who_records_people` | part 1, example 2 |
| 1.3 | Rina is recorded, not a member | Sari makes her a member | **Accepted** | `who_changes_the_organisation` | part 2, example 2 |
| 1.4 | Rina is a member | Rina makes herself an administrator | **Refused:** "Only an administrator may do this." | `who_changes_the_organisation` | part 2, example 6 |
| 1.5 | Budi is a member | Sari appoints him administrator | **Accepted.** Sari and Budi are both administrators | `administrators_are_members`, `role_given_once` | part 2, example 3 |
| 1.6 | Pak Joko is recorded, not a member | Sari appoints him administrator | **Refused:** "An administrator must be a member." | `administrators_are_members` | part 2, constraints |
| 1.7 | Rina is a member, with no login yet | Sari invites her | **Accepted.** An invitation for Rina is made | `invite_only_members` | part 3, example 2 |
| 1.8 | Pak Joko is recorded, not a member | Sari invites him | **Refused:** "Only a member can be invited, by one who may invite." — **question 1, on the words** | `invite_only_members` | part 3, example 2 |
| 1.9 | Rina has her invitation, not used | Rina opens it and makes her passkey | **Accepted.** The passkey is Rina's, and the invitation is used | `invitation_used_once`, `passkey_by_its_holder` | part 3, examples 1 and 2 |
| 1.10 | Rina has used her invitation | The same link is used again, for another passkey | **Refused:** "This invitation was used already, or is not for you." | `invitation_used_once` | part 3, example 1 |

**Of 1.10:** on the login page a person meets identity's own words first: "This invitation was used already, or is too old. If you made your passkey, log in with it; otherwise ask for a new invitation." The rule's words are the second guard, behind the page.

**Question 1, for the system's owner.** Sari invites Pak Joko, who is no member. The approved text of part 3 says "Only a member can be invited."; the module says "Only a member can be invited, by one who may invite." The rule guards both, so Rina, a member who may not invite, is told the same words when she invites Dewi (3.8). *Proposal:* keep the longer words, true in both cases. All other results of group 1 follow from approved texts.

## Group 2 — who may leave, and who must stay?

Budi is a member; in 2.1 and 2.2 he is an administrator too, with a passkey. Dewi may add facts directly, for an import.

| # | The situation | What is tried | What should happen, and the words told | Rule it proves | From |
|---|---|---|---|---|---|
| 2.1 | Sari and Budi are both administrators | Sari ends her own role | **Accepted.** Budi is the only administrator; Sari is still a member | `one_administrator`, `no_role_planned_after_its_end` | part 2, example 3 |
| 2.2 | Budi is the last administrator | Budi ends his own role | **Refused:** "There must always be at least one administrator who has a passkey." | `one_administrator` | part 2, example 3 |
| 2.3 | Dewi is a member, and may add facts directly | Sari ends Dewi's membership | **Refused:** "One who may add facts directly must be a member." | `direct_writers_are_members` | part 2, constraints and kinds of action |
| 2.4 | Dewi's right to add facts directly was ended first | Sari ends Dewi's membership | **Accepted.** Dewi is no longer a member | `direct_writers_are_members` | part 2, constraints |
| 2.5 | On the 20th Budi was appointed administrator from the 25th | On the 21st Sari appoints him from today too | **Refused:** "This person already has this role, or it is planned for them." | `role_given_once` | part 2, example 7 |
| 2.6 | The same | On the 21st Budi has no time, and Sari withdraws the appointment, with that reason | **Accepted.** On the 26th Budi is no administrator | `withdrawn_before_it_begins` | part 2, example 7 |
| 2.7 | The same, and it is the 26th: his role has begun | Sari withdraws the appointment | **Refused:** "This has begun already. End it instead." | `withdrawn_before_it_begins` | part 2, constraints (F-29) |
| 2.8 | Budi pauses: his role ends on the 10th, and begins again on the 25th | On the 6th Sari ends his role at once | **Refused:** "This person has this role again from a later day. Withdraw that first." | `no_role_planned_after_its_end` | part 2, constraints (F-29) |

**No question.** Every result and every word follows from an approved text.

## Group 3 — what may a member do alone, and what only an administrator?

Sari is the administrator. Rina, Budi, and Dewi are members.

| # | The situation | What is tried | What should happen, and the words told | Rule it proves | From |
|---|---|---|---|---|---|
| 3.1 | Budi is recorded as "Budi Santoso" | Budi changes his own name to "Budi Santosa" | **Accepted** | `who_changes_a_person` | part 5, example 2 |
| 3.2 | Sari's e-mail is recorded | Rina changes it | **Refused:** "Only an administrator or the person may change these details." The words are the same when Rina states the address that is there already, so no guess is confirmed | `who_changes_a_person` | part 2, change rules and example 8 (F-44) |
| 3.3 | Budi's e-mail was recorded with a typing mistake | Sari corrects it, reason "typo" | **Accepted.** Read now: the right one. Read as known the day before: the wrong one, as it was | *beyond* | part 5, example 1 |
| 3.4 | The organisation's language is English, as at its founding | Sari sets it to English | **Accepted.** English is the only language the system has texts in, so no other can be accepted yet | `who_changes_settings`, `language_known` | part 2, change rules; part 5, `language_known` |
| 3.5 | The same | Rina sets it to English | **Refused:** "Only an administrator may change this setting." | `who_changes_settings` | part 2, example 9 |
| 3.6 | The same | Sari sets it to Indonesian, reason "our staff" | **Refused:** "The system has no texts in this language yet." | `language_known` | part 5, example 6 |
| 3.7 | A word is missing in the organisation's name | Sari corrects the name, with a reason | **Accepted.** The roles stay as they were | `roles_by_their_own_acts` | part 5, `may_repair` and what the generic kinds never touch |
| 3.8 | Dewi is a member | Rina, who may not invite, invites her | **Refused:** "Only a member can be invited, by one who may invite." — *the words of question 1* | *beyond:* the other half of `invite_only_members` | part 2, `may_invite` |
| 3.9 | Rina has an invitation, not used | Dewi uses it to make a passkey of her own | **Refused:** "This invitation was used already, or is not for you." | *beyond:* the other half of `invitation_used_once` | part 3, `invitation_used_once` |
| 3.10 | Budi has a passkey | Rina revokes it | **Refused:** "Only the holder or an administrator may do this." | `passkey_by_its_holder` | part 3, `passkey_by_its_holder` |

**No question of its own**; 3.8 waits for the words of question 1.

## Group 4 — who may let an AI agent or an application in, and what may it do?

Claude is an AI agent. "To allow" is to let it work for oneself, for a time. *(S)*: written in System.

| # | The situation | What is tried | What should happen, and the words told | Rule it proves | From |
|---|---|---|---|---|---|
| 4.1 *(S)* | Claude is not known to Nusantara | At 09:00 Sari allows it, for 8 hours | **Accepted.** Recorded at once: Claude as a client, its agent "Claude at Nusantara", and a task for Sari until 17:00. Claude is not marked as the organisation's own | `agent_of_one_client`, `client_known_once`, `own_acts_only_agent`, `own_acts_only_task` | part 3, example 4 |
| 4.2 | Claude is known already | Rina allows it too, for exactly 30 days | **Accepted.** The same client and the same agent, with a new task for Rina | `allow_for_oneself` | part 3, example 5 and `lives_until` |
| 4.3 | The same | Rina allows it for 30 days and one second | **Refused:** "A task can only be for yourself, for at most 30 days." | `allow_for_oneself` | part 3, `allow_for_oneself` |
| 4.4 *(S)* | Claude has its agent | A second agent is recorded for Claude | **Refused:** "A client has one agent, and an agent one client." | `agent_of_one_client` | part 3, `agent_of_one_client` |
| 4.5 *(S)* | Claude is recorded | Claude is recorded once more, as if it were new | **Refused:** "This client is recorded already." | `client_known_once` | part 3, `client_known_once` |
| 4.6 | The cashier application is recorded, not marked | Sari marks it as the organisation's own | **Accepted** | `client_kind_by_administrators`, `own_acts_only_client` | part 3, example 6 |
| 4.7 | The same | Rina marks it | **Refused:** "Only an administrator may do this." | `client_kind_by_administrators` | part 3, `client_kind_by_administrators` |
| 4.8 | Claude works for Sari | Claude records Budi, and Sari approves | **Accepted.** An agent may do what its person may | *beyond* | part 2, example 4 |
| 4.9 | Claude works for Rina, who is no administrator | Claude records Pak Joko, and Rina approves | **Refused:** "Only an administrator may do this." An agent can do no more than its person | *beyond* | part 2, example 4; part 4, example 4 |

**No question.** 4.4 and 4.5 are guards: identity recognises a client it knows (F-86), so a person does not come to them.

## Group 5 — who says yes to what an agent proposes?

An agent only proposes; a person approves. All are written in Approvals.

| # | The situation | What is tried | What should happen, and the words told | Rule it proves | From |
|---|---|---|---|---|---|
| 5.1 | Claude works for Sari | Claude proposes something to her | **Accepted.** The proposal waits for Sari | `approver_is_a_member`, `proposed_in_its_task`, `own_acts_only_proposal` | part 4, example 1 |
| 5.2 | Claude works for Rina, whose membership was ended | Claude proposes something to her | **Refused:** "The approver must be a member." | `approver_is_a_member` | part 4, `approver_is_a_member` |
| 5.3 | Claude works for Sari, and for Rina, each in a task of its own | In Rina's task, Claude proposes as if it were in Sari's | **Refused:** "A proposal belongs to the task it is made in." | `proposed_in_its_task` | part 4, `proposed_in_its_task` |
| 5.4 | A proposal waits for Sari | Sari approves it | **Accepted** | `approved_by_its_approver`, `approved_once`, `own_acts_only_approval` | part 4, example 1 |
| 5.5 | The same | Rina approves it in Sari's place | **Refused:** "Only the approver named may approve this, as a member." | `approved_by_its_approver` | part 4, `approved_by_its_approver` |
| 5.6 | Sari has approved it | Sari approves it again | **Refused:** "This proposal was approved already." | `approved_once` | part 4, example 2 |
| 5.7 | Three proposals: one not approved; one approved, but its action was not recorded; one approved, and its action recorded | Their status is read | ***waiting***; ***failed to record***; ***done*** | `status` | part 4, `status` |

**No question.** Of 5.5 and 5.6: a person at the page does not come to these words. The page says that there is nothing to confirm, alike for a proposal of another, one approved already, and none at all (F-65, 3); the rules are the second guard. Example 2 of part 4 still says that the person is told "This proposal was approved already."

## Group 6 — who sees what, and who holds which right?

Sari is the administrator; Rina and Dewi are members; Dewi may add facts directly; Pak Joko is recorded, not a member.

| # | Who | Sees | Does not see | From |
|---|---|---|---|---|
| 6.1 | **Sari**, the administrator | Everyone's name, e-mail, rights, and whether they can log in; who may add facts directly; every invitation, whose each passkey is, every task | The inner code of a passkey, which nobody sees | part 2, read rules; part 3, `administrators_see_logins`; F-24 |
| 6.2 | **Rina**, a member | The organisation, its members and administrators; Dewi's name; her own e-mail, rights, invitation, passkey, and task; Claude, the system, and a bank recorded as an outside system | Dewi's e-mail, rights, whether she can log in, her invitation, passkey, and task; who may add facts directly; anything of Pak Joko | part 2, read rules and example 2; part 3, `own_logins`, `members_see_clients` |
| 6.3 | **Pak Joko**, not a member | His own name and e-mail — **question 2** | Everything else: Sari, the organisation, Claude | part 2, `own_details` |
| 6.4 *(A)* | **Sari**, of a proposal waiting for Rina | That it is there, who approves it, its status, and its approval | The inner code of the confirmation, which nobody sees | part 4, `administrators_see_proposals`; F-66 |
| 6.5 *(A)* | **Rina**, of the same proposal | The same | The same code; any proposal to Sari | part 4, `own_proposals`; F-66 |

**6.6 — who holds which right** (part 2, rights; part 3, `may_allow_client`; part 5, `may_repair`):

| | Sari, administrator | Rina, member | Dewi, member who may add facts directly | Pak Joko, no member |
|---|---|---|---|---|
| Is a member | Yes | Yes | Yes | No |
| Is an administrator | Yes | No | No | No |
| May install | Yes | No | No | No |
| May draft the organisation's modules | Yes | No | No | No |
| May freeze the organisation's modules | Yes | No | No | No |
| May invite | Yes | No | No | No |
| May repair | Yes | No | No | No |
| May allow a client, for oneself | Yes | Yes | Yes | No |
| May add facts directly | **No** | No | Yes | No |

**6.7 *(S)* — who can log in, and which application is the organisation's own** (part 2, `one_administrator`; part 3, "can log in", as amended by F-55; F-10):

| Of | Expected |
|---|---|
| Rina, who has a passkey | Can log in |
| Budi, invited four days ago, the invitation not used | Can log in, also past its 72 hours |
| Dewi, whose only passkey was revoked | Cannot |
| Pak Joko, never invited | Cannot |
| Claude, not marked | Not the organisation's own |
| The cashier application, marked by Sari | The organisation's own |

**Question 2, for the system's owner.** What does a person who is no member see: nothing, or themselves alone? Part 2 says both. Its example 2 says of Pak Joko "he sees nothing"; its read rule `own_details` opens a person's own name and e-mail to "the person themselves", with no word of being a member. The module follows the rule. *Proposal:* themselves alone, and the example is made to say so. It opens nothing of others, and today changes nothing for him: he cannot be invited, so he has no login.

## Group 7 — mechanical: the organisation is founded once, and what it rests on changes only through its own act

One sentence each. "Directly" is writing a fact without the act made for it, tried by one who may add facts directly.

| # | What should happen | Rule it proves | From |
|---|---|---|---|
| 7.1 | Sari founds Nusantara, and becomes its first member and administrator: **accepted** | `own_acts_only_organisation`, `own_acts_only_system`; `founded_once` | part 1, example 1; part 2, example 1 |
| 7.2 *(S)* | The one organisation is recorded with the system beside it: **accepted** | `one_organisation` | F-14, 4 |
| 7.3 *(S)* | A second organisation is recorded: **refused**, "This kernel already has its one organisation." — **question 3** | `one_organisation` | F-14, 4 |
| 7.4 | Sari writes another time zone directly: **refused**, "This changes only through its own act." | `own_acts_only_organisation` | part 5, what changes only through its own act |
| 7.5 | Sari renames the system directly: **refused**, in the same words | `own_acts_only_system` | the same; F-14, 3 |
| 7.6 | Sari takes Rina out of the members with "retract a value": **refused**, in the same words | `roles_by_their_own_acts` | part 5, the same |
| 7.7 *(S)* | A kernel is written directly: **refused**, in the same words — *falls away if F-88 is approved* | `own_acts_only_kernel` | part 5, the same |
| 7.8 *(S)* | An outside system is written directly: **refused**, in the same words — *falls away if F-88 is approved* | `own_acts_only_outsidesystem` | part 5, the same; F-25, 6 |

**Question 3, for the system's owner.** The rule of 7.3 was decided (F-14, 4), but its words were never shown: "This kernel already has its one organisation." *Kernel* is a word of ours. *Proposal:* "There is one organisation here already." Only one who may add facts directly could meet it: founding is only at the birth of a kernel.

## Group 8 — mechanical: logins, agents, and proposals change only through their own act

| # | What should happen | Rule it proves | From |
|---|---|---|---|
| 8.1 *(S)* | Rina, who has a passkey, registers another for herself: **accepted** | `own_acts_only_passkey` | part 3, `own_acts_only_…`; F-55 |
| 8.2 *(S)* | Sari brings back the revoked passkey of Rina's lost phone with "retract a value": **refused**, "This changes only through its own act." | `own_acts_only_passkey` | part 5, example 5 |
| 8.3 | Dewi writes an invitation for Sari directly: **refused**, in the same words, as all below | `own_acts_only_invitation` | part 3, `own_acts_only_…` |
| 8.4 | Dewi renames the client Claude directly: **refused** | `own_acts_only_client` | the same |
| 8.5 *(S)* | Dewi renames the agent "Claude at Nusantara" directly: **refused** | `own_acts_only_agent` | the same |
| 8.6 *(S)* | Dewi makes Rina's task last longer directly: **refused** | `own_acts_only_task` | the same |
| 8.7 *(A)* | Dewi writes Rina as the approver of a proposal to Sari directly: **refused** | `own_acts_only_proposal` | part 4, `own_acts_only_proposal` |
| 8.8 *(A)* | Sari writes an approval directly, without the confirmation page: **refused** | `own_acts_only_approval` | part 4, `own_acts_only_approval` |

**No question.** Words and results follow from parts 3 – 5.

## How they were tried

**All sixty-seven were written as module text, outside this repository, and run by the runner of examples** (C10, door 4), each with the set of its own module: the accepted and the refused as `accept` and `reject`, 5.7, 6.6 and 6.7 as `compute`, 6.1 – 6.5 as `sees`. Each came out as written here, and each refusal came from the one rule named.

**An example tries the rule alone.** In a real organisation the write gate or a page may stop the same thing earlier, in other words: where that is known it is said beside the group, or [below](#where-the-words-told-are-not-the-approved-ones).

## The groups

Sixty-seven examples, in eight groups. ✓ accepted, ✗ refused. *(S)* is written in System, *(A)* in Approvals, the others in Permissions. *Beyond* marks the six that no requirement asks for. Three questions in all: on 1.8, 6.3, and 7.3.

| Group | The question | Examples |
|---|---|---|
| **1** | Who gets in, and who decides that? | 1.1 – 1.10 above; 1.3 is *beyond*, kept as the pair of 1.4 |
| **2** | Who may leave, and who must stay? | 2.1 ✓ Sari ends her own role, Budi remains with a passkey · 2.2 ✗ the last administrator ends theirs · 2.3 ✗ Dewi's membership ends while she may still add facts directly · 2.4 ✓ that right ended first, then her membership · 2.5 ✗ Budi, planned from the 25th, is appointed on the 21st too · 2.6 ✓ the plan is withdrawn · 2.7 ✗ an appointment that has begun is withdrawn · 2.8 ✗ Budi's role is ended while he has it again from a later day |
| **3** | What may a member do alone, and what only an administrator? | 3.1 ✓ Budi changes his own name · 3.2 ✗ Rina changes Sari's · 3.3 ✓ Sari corrects Budi's mistyped e-mail, *beyond* · 3.4 ✓ Sari sets the language to English · 3.5 ✗ Rina does · 3.6 ✗ Sari sets Indonesian, which has no texts yet · 3.7 ✓ Sari corrects the organisation's name · 3.8 ✗ Rina invites Dewi, *beyond* · 3.9 ✗ Dewi uses Rina's invitation, *beyond* · 3.10 ✗ Rina revokes Budi's passkey |
| **4** | Who may let an AI agent or an application in, and what may it do? | 4.1 ✓ Sari allows Claude for the first time *(S)* · 4.2 ✓ Rina allows Claude too, for exactly 30 days · 4.3 ✗ for 30 days and a second · 4.4 ✗ a second agent for the same client *(S)* · 4.5 ✗ the same client recorded twice *(S)* · 4.6 ✓ Sari marks the cashier application as the organisation's own · 4.7 ✗ Rina does · 4.8 ✓ Claude records Budi, approved by Sari, *beyond* · 4.9 ✗ Claude records Pak Joko, approved by Rina, *beyond* |
| **5** | Who says yes to what an agent proposes? | All *(A)*: 5.1 ✓ Claude proposes to Sari, in her task · 5.2 ✗ to Rina, who has left · 5.3 ✗ in Rina's task, as if in Sari's · 5.4 ✓ Sari approves · 5.5 ✗ Rina approves in Sari's place · 5.6 ✗ Sari approves twice · 5.7 the three statuses: waiting, done, failed to record |
| **6** | Who sees what, and who holds which right? | 6.1 what Sari sees of others · 6.2 what Rina, a member, sees and does not · 6.3 what Pak Joko sees: himself alone · 6.4 what Sari sees of a proposal to Rina *(A)* · 6.5 what Rina sees of it *(A)* · 6.6 who holds each of the nine rights · 6.7 who can log in, and which client is the organisation's own *(S)* |
| **7** | *Mechanical:* the organisation is founded once, and what it rests on changes only through its own act | One sentence each: 7.1 ✓ Nusantara is founded · 7.2 ✓ its one organisation is recorded *(S)* · 7.3 ✗ a second one *(S)* · 7.4 ✗ the time zone written directly · 7.5 ✗ the system renamed directly · 7.6 ✗ a member taken out by the general repair · 7.7 ✗ a kernel written directly *(S)* · 7.8 ✗ an outside system written directly *(S)* |
| **8** | *Mechanical:* logins, agents, and proposals change only through their own act | One sentence each: 8.1 ✓ Rina registers another passkey *(S)* · ✗ written or repaired directly: 8.2 a revoked passkey brought back *(S)* · 8.3 an invitation · 8.4 a client · 8.5 an agent *(S)* · 8.6 a task *(S)* · 8.7 a proposal *(A)* · 8.8 an approval *(A)* |

## What needs an example

### The requirements

| What | Must it, to be frozen? | Where the text says so | How many |
|---|---|---|---|
| **A constraint** | **Yes:** one accepted, and one refused by that constraint | PROOF-15; `form/08` §2.5, §2.6; PROOF-18 | 32 × 2 = 64 |
| **A change rule** | **Yes:** the same | F-56, point 9 | 4 × 2 = 8 |
| **A computed property** | **Yes:** one computed | PROOF-13 | 12 × 1 = 12 |
| **A contribution** | Yes | PROOF-14 | There is none |
| **A read rule** | **No, but it ought to:** one no example sees is a dead rule, a measure of health that never refuses | C10, *Quality*, point 2; the module text format, *The example of a read rule*, "Quality" | 22 |
| **A setting** | No, but its range ought to be covered | C2, *Concept*, "Rules disguised as settings", guard 3; C2, *Settings*, the four boxes, a warning of the Studio | 1, the language |
| **A kind of action** | No check asks for one, though "each new form gets its kind" of example; only a reaction must have one (`reaction.9`) | C2, *Rules and examples*, gap 1 | 23 |
| **A rule that may be not computable** | It ought to | PROOF-17 | Left out: only where there is no organisation yet |
| **A helper, a concept, a property, a list** | No | — | — |

**Eighty-four is the number of requirements, not of examples**: 64 + 8 + 12. The earlier count is right as that. The examples are fewer:

| | Examples |
|---|---|
| **Refused:** one for each rule, since an example of a refusal passes only if every refusal comes from the rule it names (PROOF-32). 36 rules, less one that never refuses alone (below) | **35** |
| **Accepted:** one act may be accepted by several rules at once. Counted for a rule only where that rule had something to judge, not where it merely stood by | **18** |
| **Computed:** one example asks several questions, so one for each module | **3** |
| ***The fewest for freezing*** | ***56*** |
| **Read rules:** five readers see all 22. Tried: each rule taken out in turn makes one of the five fail | **5** |
| **Beyond:** the pair of 1.4; the other half of two rules that guard two things (3.8, 3.9); three approved examples a business asks about first (3.3, 4.8, 4.9) | **6** |
| ***In the groups*** | ***67*** |

**An example lives in the module of its rule, and runs with that module's own set** (PROOF-6), so System's rules are proved in System, where nobody is an administrator yet.

### Rule by rule

| Module | Rule | Accepted | Refused |
|---|---|---|---|
| **System** | `agent_of_one_client` | 4.1 | 4.4 |
| | `client_known_once` | 4.1 | 4.5 |
| | `one_organisation` | 7.2 | 7.3 |
| | `own_acts_only_agent` | 4.1 | 8.5 |
| | `own_acts_only_task` | 4.1 | 8.6 |
| | `own_acts_only_passkey` | 8.1 | 8.2 |
| | `own_acts_only_kernel` | **cannot be** (F-88) | 7.7 |
| | `own_acts_only_outsidesystem` | **cannot be** (F-88) | 7.8 |
| | `can_log_in`, `is_own_application` (computed) | 6.7 | — |
| **Permissions** | `who_records_people` | 1.1 | 1.2 |
| | `who_changes_the_organisation` (change rule) | 1.5 | 1.4 |
| | `administrators_are_members` | 1.5 | 1.6 |
| | `invite_only_members` | 1.7 | 1.8 |
| | `invitation_used_once` | 1.9 | 1.10 |
| | `one_administrator` | 2.1 | 2.2 |
| | `direct_writers_are_members` | 2.4 | 2.3 |
| | `role_given_once` | 1.5 | 2.5 |
| | `withdrawn_before_it_begins` | 2.6 | 2.7 |
| | `no_role_planned_after_its_end` | 2.1 | 2.8 |
| | `who_changes_a_person` (change rule) | 3.1 | 3.2 |
| | `who_changes_settings` (change rule) | 3.4 | 3.5 |
| | `language_known` | 3.4 | 3.6 |
| | `passkey_by_its_holder` | 1.9 | 3.10 |
| | `allow_for_oneself` | 4.2 | 4.3 |
| | `client_kind_by_administrators` (change rule) | 4.6 | 4.7 |
| | `founded_once` | 7.1 | **cannot be alone** (F-88) |
| | `own_acts_only_organisation` | 7.1 | 7.4 |
| | `own_acts_only_system` | 7.1 | 7.5 |
| | `roles_by_their_own_acts` | 3.7 | 7.6 |
| | `own_acts_only_invitation` | 1.7 | 8.3 |
| | `own_acts_only_client` | 4.6 | 8.4 |
| | The nine rights (computed) | 6.6 | — |
| | The 18 read rules | 6.1 – 6.3 | — |
| **Approvals** | `approver_is_a_member` | 5.1 | 5.2 |
| | `proposed_in_its_task` | 5.1 | 5.3 |
| | `approved_by_its_approver` | 5.4 | 5.5 |
| | `approved_once` | 5.4 | 5.6 |
| | `own_acts_only_proposal` | 5.1 | 8.7 |
| | `own_acts_only_approval` | 5.4 | 8.8 |
| | `status` (computed) | 5.7 | — |
| | The four read rules | 6.4, 6.5 | — |

**One half left unshown:** `allow_for_oneself` also refuses one who is no member; such a person has no login to try it with.

### Approved examples that are no examples of a module

They were approved in parts 1 – 5 and stay so, but what decides them is the system, not a rule of a module, so the system's own tests prove them: a time zone corrected only while nothing has a date (part 1, 3); an import refused to one who may not add facts directly (part 2, 5); a link opened twice, a lost phone, and Claude's task at its end (part 3, 1, 3, 4); an agent that approves, a proposal changed in between, a waiting value (part 4, 3, 5, 6); a repair tried by a member, and the warning on retracting a correction (part 5, 3 and 7).

## What cannot be proved

**Three rules can never have the examples freezing asks of them**, so System and Permissions cannot be frozen as they stand: [F-88](../findings.md), with its proposal, waits for the system's owner. If it is approved, 7.7 and 7.8 fall away, the bank leaves 6.2, and `founded_once` leaves 7.1: sixty-five examples stay. *Tried on copies outside this repository, with the three rules, the two concepts, and what names them taken out: the modules compile, and all sixty-five pass.*

**Two readings, settled.** A rule is proved by examples of the kinds `accept` and `reject`; a `call` may stand beside, never instead (PROOF-15). PROOF-16, examples from two domains, does not bind the base modules: it is of the vocabulary, the standard's shared content.

## Where the words told are not the approved ones

The refusal is right in each; only the words differ. **The shell and the confirmation page show the words of the system as they are**, and put none of their own in their place.

| What a person does | Approved | What they read on the page |
|---|---|---|
| Sari makes Rina a member, or appoints her, and she is so already | "This person already has this role, or it is planned for them." | "Nothing was recorded", then "This is recorded already: Members. Nothing was changed." *([F-89](../findings.md); before it: "this value is in force already".)* The write gate refuses before the rule is asked. The approved words are told only of a role still planned (2.5) |
| Rina corrects a value with "correct a value" | "Only an administrator may repair this value." (part 5) | The approved words, since [F-89](../findings.md) |
| Sari invites Pak Joko (1.8) | "Only a member can be invited." (part 3) | The page first shows the act as if it could be done; after her passkey: "Not done: Invite a person", then "Only a member can be invited, by one who may invite.", then "Nothing was changed." |
| Sari opens the link of a proposal she has approved (5.6) | "This proposal was approved already." (part 4) | "Nothing to confirm", then one sentence for every case: "There is nothing to confirm here: it was confirmed already, is too old, was asked for by someone else, waits for someone else to approve, or is about a passkey that is revoked. …" (F-65, 3) |

## Who confirms an expected result

*Not decided here.* The specification asks that every expected result be confirmed by **a person, or an independent session that does not see the rule**, and refuses freezing while one was written by an agent alone (C10, *Quality*, point 3; stage 5 of the freeze gate). A person's confirmation counts only from a door they use directly, and is noted in the freeze record. The rules here and these examples were both written by an agent. What this means for approving in groups:

- **Approval is given row by row, by its number**, not to a group as a whole: what is confirmed is one expected result.
- **An approval given in conversation approves the content (D-392); it is not yet the confirmation of the freeze record.** That is given again at freezing, from the person's own door — or by an independent session.
- **A row changed after its approval is approved again.** The table and the module text must therefore say the same, result and words.
- **If an independent session confirms**, it is given the situation and what is tried, with the approved texts, but neither the expected result nor the rule; the columns are kept apart for that.
- **That the system gives the same answer confirms nothing**: it shows only that the rule does what it says (`form/08` §2.5).

**Names and addresses in the examples are made up** (PROOF-9): an e-mail is written under `.example`, where the approved texts use addresses that could be real.
