# Base modules, part 7 — the examples, first in words

*Finding [F-87](../findings.md), **proposed**, 30 Dec 2026 — nothing here is approved yet but the texts it refers to. The base modules hold rules and no examples, and a module cannot be frozen so. This part holds the list of what needs an example, the groups in which the system's owner approves them, and group 1 in full. An example is written into [`content/uniti-base/`](../../content/uniti-base/) only once its group is approved (D-392).*

*Follows: the specification v1.0.6; the standard v0.1.0; F-7, F-9 – F-14, F-22 – F-29, F-44, F-55, F-56, F-64, F-66 – F-70, F-78.*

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

**Tried:** all ten were written as module text, outside this repository, and run by the runner of examples (C10, door 4) with the set of Permissions. Each came out as the table says, both as a call of its kind and as an accept or reject example.

**Of 1.10:** on the login page a person meets identity's own words first: "This invitation was used already, or is too old. If you made your passkey, log in with it; otherwise ask for a new invitation." The rule's words are the second guard, behind the page.

**Question 1, for the system's owner.** Sari invites Pak Joko, who is no member. The approved text of part 3 says "Only a member can be invited."; the module says "Only a member can be invited, by one who may invite." The rule guards both, so Rina, a member who may not invite, is told the same words when she invites Dewi (3.8). *Proposal:* keep the longer words, true in both cases. All other results of group 1 follow from approved texts.

## The groups

Sixty-seven examples, in eight groups. Each is shown as group 1 is, when its turn comes. ✓ accepted, ✗ refused. *(S)* is written in System, *(A)* in Approvals, the others in Permissions. *Beyond* marks the six that no requirement asks for.

| Group | The question | Examples |
|---|---|---|
| **1** | Who gets in, and who decides that? | 1.1 – 1.10 above; 1.3 is *beyond*, kept as the pair of 1.4 |
| **2** | Who may leave, and who must stay? | 2.1 ✓ Sari ends her own role, Budi remains with a passkey · 2.2 ✗ the last administrator ends theirs · 2.3 ✗ Dewi's membership ends while she may still add facts directly · 2.4 ✓ that right ended first, then her membership · 2.5 ✗ Budi, planned from the 25th, is appointed on the 21st too · 2.6 ✓ the plan is withdrawn · 2.7 ✗ an appointment that has begun is withdrawn · 2.8 ✗ Budi's role is ended while he has it again from a later day |
| **3** | What may a member do alone, and what only an administrator? | 3.1 ✓ Rina changes her own e-mail · 3.2 ✗ Rina changes Sari's · 3.3 ✓ Sari corrects Budi's mistyped e-mail, *beyond* · 3.4 ✓ Sari sets the language to English · 3.5 ✗ Rina does · 3.6 ✗ Sari sets Indonesian, which has no texts yet · 3.7 ✓ Sari corrects the organisation's name · 3.8 ✗ Rina invites Dewi, *beyond* · 3.9 ✗ Dewi uses Rina's invitation, *beyond* · 3.10 ✗ Rina revokes Budi's passkey |
| **4** | Who may let an AI agent or an application in, and what may it do? | 4.1 ✓ Sari allows Claude for the first time *(S)* · 4.2 ✓ Rina allows Claude too, for exactly 30 days · 4.3 ✗ for 30 days and a second · 4.4 ✗ a second agent for the same client *(S)* · 4.5 ✗ the same client recorded twice *(S)* · 4.6 ✓ Sari marks the cashier application as the organisation's own · 4.7 ✗ Rina does · 4.8 ✓ Claude records Budi, approved by Sari, *beyond* · 4.9 ✗ Claude records Pak Joko, approved by Rina, *beyond* |
| **5** | Who says yes to what an agent proposes? | All *(A)*: 5.1 ✓ Claude proposes to Sari, in her task · 5.2 ✗ to Rina, who has left · 5.3 ✗ in Rina's task, as if in Sari's · 5.4 ✓ Sari approves · 5.5 ✗ Rina approves in Sari's place · 5.6 ✗ Sari approves twice · 5.7 the three statuses: waiting, done, failed to record |
| **6** | Who sees what, and who holds which right? | 6.1 what Sari sees of others · 6.2 what Rina, a member, sees and does not · 6.3 what Pak Joko sees: himself alone · 6.4 what Sari sees of a proposal to Rina *(A)* · 6.5 what Rina sees of it *(A)* · 6.6 who holds each of the nine rights · 6.7 who can log in, and which client is the organisation's own *(S)* |
| **7** | *Mechanical:* the organisation is founded once, and what it rests on changes only through its own act | One sentence each: 7.1 ✓ Nusantara is founded · 7.2 ✓ its one organisation is recorded *(S)* · 7.3 ✗ a second one *(S)* · 7.4 ✗ the time zone written directly · 7.5 ✗ the system renamed directly · 7.6 ✗ a member taken out by the general repair · 7.7 ✗ a kernel written directly *(S)* · 7.8 ✗ an outside system written directly *(S)* |
| **8** | *Mechanical:* logins, agents, and proposals change only through their own act | One sentence each: 8.1 ✓ Rina registers another passkey *(S)* · ✗ written or repaired directly: 8.2 a revoked passkey brought back *(S)* · 8.3 an invitation · 8.4 a client · 8.5 an agent *(S)* · 8.6 a task *(S)* · 8.7 a proposal *(A)* · 8.8 an approval *(A)* |

**Every line of the groups was tried in a first draft**, with the set of its own module, and answered as written here. The results of groups 2 – 8 are still to be held against the approved texts, line by line, when each group is written out; where one does not follow, it is a question there.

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
| | `own_acts_only_kernel` | **cannot be** | 7.7 |
| | `own_acts_only_outsidesystem` | **cannot be** | 7.8 |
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
| | `founded_once` | 7.1 | **cannot be alone** |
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

## What the system contradicts, or what cannot be proved

Handed to the coordinator; neither the approved texts nor the modules are changed here.

1. **An outside system can never be accepted.** `own_acts_only_outsidesystem` refuses every act until an outside system has kinds of its own, in stage 3 (F-25, 6), so no accepted example can exist, and **System cannot be frozen as it stands** (PROOF-15). The kernel's rule has the same hole, known since F-68.
2. **`founded_once` never refuses alone.** Whatever founds a second organisation is refused by `own_acts_only_organisation` too, in other words; leaving the time zone out only brings the refusal of a required value. So it can have no refused example (PROOF-32), and **Permissions cannot be frozen as it stands**. The rule adds nothing the other does not refuse, only its words.
3. **One who has the role already is refused in other words than approved.** Part 2 says of making a member, or appointing, one who is so already: refused, "This person already has this role, or it is planned for them." The write gate refuses first, `action_not_fitting_kind`, "this value is in force already" (D-159, rule 9, as in F-78). Refused either way; only a role still planned is told in the approved words (2.5).
4. **The words of an invitation refused** are longer than those approved: question 1 above.

**Two readings to be confirmed, purely technical.** Whether a `call` that is recorded or rejected counts as the accepted or refused example of PROOF-15: nothing says so, and the map of coverage is not built; group 1 passes in both forms. And that PROOF-16, examples from two domains, does not bind the base modules: it is of the vocabulary, the standard's shared content (`content/README` §3 and §4), which these are not.

## Who confirms an expected result

*Not decided here.* The specification asks that every expected result be confirmed by **a person, or an independent session that does not see the rule**, and refuses freezing while one was written by an agent alone (C10, *Quality*, point 3; stage 5 of the freeze gate). A person's confirmation counts only from a door they use directly, and is noted in the freeze record. The rules here and these examples were both written by an agent. What this means for approving in groups:

- **Approval is given row by row, by its number**, not to a group as a whole: what is confirmed is one expected result.
- **An approval given in conversation approves the content (D-392); it is not yet the confirmation of the freeze record.** That is given again at freezing, from the person's own door — or by an independent session.
- **A row changed after its approval is approved again.** The table and the module text must therefore say the same, result and words.
- **If an independent session confirms**, it is given the situation and what is tried, with the approved texts, but neither the expected result nor the rule; the columns are kept apart for that.
- **That the system gives the same answer confirms nothing**: it shows only that the rule does what it says (`form/08` §2.5).

**Names and addresses in the examples are made up** (PROOF-9): an e-mail is written under `.example`, where the approved texts use addresses that could be real.
