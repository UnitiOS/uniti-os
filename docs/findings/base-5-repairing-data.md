# Base modules, part 5 — repairing data

*Finding F-12, **approved** by the system's owner on 14 Dec 2026, with option A — the generic kinds of action that repair data, as far as stage 1 needs them: correct a value, retract a value, change a setting; who may use them, and what they never touch (D-392: approved by the system's owner before its code). **Amended on 15 Dec 2026, approved by the system's owner** ([F-13](../findings.md), point 9): the write gate itself checks who may repair, and a module opens repair of its data by a kind of action of its own, not by a contribution. **Amended on 16 Dec 2026** ([F-22 – F-25](../findings.md)): the write gate reads the right to repair at the time the action is recorded; until an outside system has kinds of action of its own, none records one; for the entity of an example kernel the rule refuses the generic kinds and a fact added directly, and no more.*

**What the specification fixes** ([C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package); [C2 settings](../../specification/spec/3-components/c2-model-store/06-settings.md); [C2 the kind of action](../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-kind-of-action); [C1 reading at two times](../../specification/spec/3-components/c1-kernel/03-content.md#reading-at-two-times); [C4 special actions](../../specification/spec/3-components/c4-write-gate.md#special-actions)):

- **Generic kinds of action** serve any property, so that agents — which act only through kinds of action — can repair a mistake, with no kind per property (D-71, D-85). They exist **only in the configuration layer**; the caller names the property (`which_property`) and the entity (`which_concept: any`).
- **"Correct a value" and "retract a value"**, for any property, **a reason required**; an agent uses them only where its workflow lists them (D-159). A correction says "the value in force was never true; this one was, all along"; a retraction "it was never true, and nothing takes its place".
- **"Change a setting"**, for a property marked `setting`, **a reason required** — every change of a setting goes through it (D-79). **Who may change each setting and its sensible bounds are ordinary constraints**, required of every setting by the mandatory quality rules.
- **A kind of action judges nothing**: who may use it is content, in constraints that read the responsible party (D-94).
- **Retracting a correction** leaves no value; the write gate **warns**, and points to a new correction (D-76).
- **"Restore the previous value"** and **"merge entities"** are special actions of the write gate (D-76, D-96), built with the special actions in stage 3.
- **Identity reads only the facts of its own kinds** (D-178, D-344); the time zone is corrected only while no fact has a date as its valid time (D-54).

## The hole closed

A generic kind reaches **every** property. A rule written for one kind of action — "only a manager approves an order" — does not see "correct a value" setting the order's status. So who may use the generic kinds, and what they may touch, is decided here, once, for every module.

## Who may repair — decided by the system's owner: A

| | **A. Administrators, and each person their own details** *(recommended)* | B. Whoever could record the value |
|---|---|---|
| How | The right **`may_repair`**: the organisation's administrators. A person may also repair **their own details** — the name, e-mail, and own language System gives a *Person*, never a property another module adds, such as a salary — with "change a person's details". **A module opens repair of its own data by a kind of action of its own** — "correct a sale", with its own constraint on who may and when | Anyone may use the generic kinds; every module's rules decide, property by property |
| Safe | **Closed unless opened**: a rule forgotten in a module opens nothing | Every module must write its rules for the generic kinds too; **one forgotten rule is a hole** |
| Easy | A cashier's typo is repaired by an administrator, until a module opens it | Whoever typed it repairs it |

**Recommended: A** — closed unless opened, as read rules and settings already are (D-25, D-79); the business opens repair where it wants, in its own modules.

**Why not by a contribution to `may_repair`** *(amended on 15 Dec 2026)*: the right is computed for a person and does not know which record is repaired, so a module opening it for cashiers would open the repair of every module's data — salaries too. A kind of action of the module names the concept and the properties it corrects (mode `correct` or `retract`), and an ordinary constraint says who may.

## Cards added to System (`uniti-base/system`)

### Kinds of action

| Card | Label | Entities | The caller gives | Mode |
|---|---|---|---|---|
| `correct_value` | Correct a value | `entity` existing, of any concept | The property (`any`); the right value; a reason | `correct` |
| `retract_value` | Retract a value | `entity` existing, of any concept | The property (`any`); a reason | `retract` |
| `change_setting` | Change a setting | `entity` existing, of any concept | The property (`setting`); the new value; a reason | Set |

`correct_value` is for a property with one value; for a property with many, `retract_value` takes the wrong member out and the kind that adds puts the right one in (the compiler's check: `correct` only for one value).

## Cards added to Permissions (`uniti-base/permissions`)

| Card | Kind | Rule |
|---|---|---|
| `may_repair` | Right, **closed** | The organisation's administrators, read from the role itself, not from the open right `is_administrator`. No module can contribute |
| `who_repairs` | **A fence of the write gate**, not a constraint (F-13, point 9) | `correct_value` and `retract_value` only when the responsible party may repair. "Only an administrator may repair this value." A person fixes their own name, e-mail, and language with `change_person` |
| `repaired_by_their_own_acts` | The fence, for a setting; a constraint per concept for the rest | The generic kinds never touch **a setting** (only `change_setting` does), **the organisation's roles, time zone, and installations**, or **any fact of an invitation, a passkey, a client, an agent, an outside system, a task, a proposal, an approval, the system, or a kernel**: those change only through their own kinds, which identity and the write gate read. *F-14:* the constraints name the kinds that may, so that a fact added directly and a kind of another module are refused too, not only the generic kinds. "This changes only through its own act." |
| `language_known` | Constraint | The organisation's language is one the system has texts for — in v1, English (F-8). "The system has no texts in this language yet." |

`who_changes_settings` (part 2) already keeps settings to administrators.

## Examples

1. **A typo in an e-mail.** Sari recorded Budi's e-mail as `budi@nusantra.id`. She corrects it to `budi@nusantara.id`, reason "typo". Read now: the right one. Read "as known yesterday": the wrong one, as it was — both kept.
2. **Budi fixes his own name.** With "change a person's details", Budi changes "Budi Santoso" to "Budi Santosa": his own details, accepted. Were a payroll module to record his salary on him, he could not correct that — even if the payroll module wrote no rule about it.
3. **Rina tries.** Rina, a member, tries to correct Budi's e-mail: refused, "Only an administrator may repair this value."
4. **Claude repairs for Sari.** Sari asks Claude to correct the berth of a boat; Claude proposes `correct_value`, Sari approves at once on the confirmation page (part 4). Recorded: by Claude, for Sari, approved by Sari. *[F-71](../findings.md), approved 31 Dec 2026:* asked to fix an e-mail, as this example first had it, Claude is refused, whatever it guesses: what is personal is closed to an agent in a chat. Sari repairs that herself.
5. **Around identity.** Sari tries to retract "revoked" on Rina's lost phone's passkey, to bring it back: refused, "This changes only through its own act." Rina registers a new passkey instead.
6. **The language.** Sari changes the organisation's language to Indonesian, reason "our staff": refused while the system has no Indonesian texts. With no reason: refused, a reason is required.
7. **Retracting a correction.** Sari retracts the correction of example 1. The write gate warns that no e-mail will be left, and points to a new correction.
8. **A module opens its own data.** A sales module has the kind "correct a sale", for cashiers. Rina, a cashier, corrects a sale's quantity: accepted. With "correct a value" she corrects nothing, neither a sale nor a salary: refused, "Only an administrator may repair this value."

## Left to other stages

| What | Where |
|---|---|
| "Restore the previous value", "merge entities", redaction | Stage 3, with the special actions |
| A workflow listing the generic kinds for its agent; an advance approval naming a setting | Stage 3 |
| Settings of installed modules — the responsible person of reactions, paused | Stages 4 and 5 |
| Erasing a person | Stage 8 |
