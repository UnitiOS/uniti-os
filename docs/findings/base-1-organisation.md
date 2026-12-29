# Base modules, part 1 — the organisation and who acts

*Finding F-7, **approved** by the system's owner on 14 Dec 2026, with the two language cards of F-8 — the content of the base module System as far as stage 1 needs it: the organisation itself, the kinds of actor, the birth action, recording a person (D-392: approved by the system's owner before its code).*

**What the specification fixes** ([C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package); [C1 relation to the model](../../specification/spec/3-components/c1-kernel/03-content.md#relation-to-the-model); [C4 who acts](../../specification/spec/3-components/c4-write-gate.md#who-acts-and-approval); [C7 the life of an identity](../../specification/spec/3-components/c7-identity.md#the-life-of-an-identity)):

- System is in the configuration layer, owned by `uniti-base` (D-84, D-85, D-342).
- The organisation itself has a concept of its own, apart from the *Organization* of `uniti/party`; a helper "this organisation" (D-79).
- Agent and outside system are kinds of actor, never a *Person*; the system is one entity per kernel, recorded by the birth action, the actor of the reactions' own actions (D-26, D-81, D-94).
- The birth action records the organisation, its default time zone, the founder as a *Person* and administrator, and the system entity; it installs the birth package and records the defaults of its settings (D-41, D-88).
- A person's name and contacts are properties marked personal (D-172). "Record a person" is a kind of action of System (D-379).
- Installations are facts about the organisation; in an example kernel, about an entity standing for the kernel (D-364) — *amended, 29 Dec 2026, [F-68](../findings.md):* an example kernel records none.
- The time zone is corrected by an action of System, only while no fact has a date as its valid time (D-41, D-54, D-364).

**What it leaves open, and this part writes:** the addresses, the cards, their parts, and their labels. **Labels in English**, the main language; a label in another language may be added later as content, with no code (F-8).

## The module

| | |
|---|---|
| **Address** | `uniti-base/system` |
| **Layer** | Configuration — cannot be uninstalled, only grows |
| **Uses** | `uniti/party` (for *Person* and *Party*) |

## Concepts

| Card | Label | What it is | Parent |
|---|---|---|---|
| `Organisation` | This organisation | The organisation that owns this kernel. One entity per main kernel, recorded at founding. Not a customer or a supplier: those are *Organization* of `uniti/party` | — |
| `Agent` | Agent | An AI agent that works for people through a client — "Claude at Nusantara". One per client per organisation. Never a person, so its actions always name an approver | — |
| `OutsideSystem` | Outside system | Another system that sends messages in, such as a payment provider. The actor of what it sends | — |
| `System` | The system | The organisation's own automation: the actor of what reactions record themselves. One per kernel; it has no login | — |
| `Kernel` | Kernel | Only in an example kernel, which has no organisation: the entity that carries its installations, and nothing else — *since [F-68](../findings.md) nothing uses it; whether it stays is the system's owner's, before freezing* | — |

*Person* is the standard's (`uniti/party/Person`); this module only adds properties to it.

## Properties

| Card | Label | On | Type | Personal | Notes |
|---|---|---|---|---|---|
| `name` | Name | `Organisation`, `Person`, `Agent`, `OutsideSystem`, `System` | Text | **Yes on *Person***, no elsewhere | The title of each card (D-289). Searchable on *Person* and `Organisation` |
| `email` | E-mail | `Person` | Text | Yes | Optional. Where an invitation can be sent, once e-mail exists (capability layer) |
| `time_zone` | Time zone | `Organisation` | Text, an offset such as `+07:00` | No | The default time zone (VALUE-10). Also written into the kernel's register |
| `client` | Client | `Agent` | Reference to `Client` (*F-10*; first a text) | No | The agent's client — its identifier on the `Client` card (part 3). One agent per client |
| `belongs_to` | Belongs to | `OutsideSystem` | Reference to *Party* | No | The party the outside system belongs to — a bank, a supplier (D-207) |
| `installed_application` | Installed application | `Organisation`, `Kernel` | Text, `owner/module@version` | No | The application in force, read by the set resolver (D-65). Changed only by installing |
| `installed_set` | Installed set | `Organisation`, `Kernel` | Text, a fingerprint `sha256:…` | No | The fingerprint of the module set installed with it (D-63) |
| `language` | Language | `Organisation` | Text, a language code (BCP 47) | No | **A setting**, default `en`: the organisation's language (D-225; F-8) |
| `own_language` | Own language | `Person` | Text, a language code (BCP 47) | Yes | Optional: the person's own choice, read by the system only to choose the language of what they are shown (D-225; F-8) |

A property marked personal is opened only by a read rule that names it (D-25).

## Kinds of action

| Card | Label | Who may (part 2) | Entities | The caller gives | Fixed |
|---|---|---|---|---|---|
| `found` | Found the organisation | Only at birth, by the door "found an organisation" | `organisation` new `Organisation`; `founder` new *Person*; `system` new `System` | The organisation's name and time zone; the founder's name and e-mail | The system's name "The system". The installation and the defaults of settings are added by the module lifecycle when it plans the birth (D-163); the founder's role, by part 2 |
| `record_person` | Record a person | Administrators | `person` new *Person* | Name (required), e-mail | — |
| `change_person` | Change a person's details | Administrators; the person themselves | `person` existing *Person* | Name, e-mail — each optional, at least one | — |
| `correct_time_zone` | Correct the time zone | Administrators | `organisation` existing `Organisation` | The time zone, a reason | Refused once any fact has a date as its valid time (D-54) |

The actor of `found` is the founder, created in the same action — one of its two exceptions (D-41).

## Helper

| Card | Label | Gives |
|---|---|---|
| `this_organisation` | This organisation | The organisation's own entity, for rules: `single(all(Organisation))` (D-79). Not computable in an example kernel, which has none |

## Examples

**1. Nusantara is founded** — 14 Dec 2026, 09:00 WIB, by the operator's command, with Sari as founder.

| Entity | Property | Value |
|---|---|---|
| Nusantara (new `Organisation`) | `name` | "PT Nusantara Sejahtera" |
| | `time_zone` | `+07:00` |
| | `installed_application` | `uniti-base/birth@v1` |
| | `installed_set` | `sha256:…` |
| Sari (new *Person*) | `name` | "Sari Wulandari" (personal) |
| | `email` | "sari@nusantara.co.id" (personal) |
| The system (new `System`) | `name` | "The system" |

Actor: Sari. Valid from 14 Dec 2026. Then the kernel's register holds `+07:00`, and Sari receives her first invitation (part 3).

**2. Sari records Rina** — `record_person`, name "Rina Hartono", actor Sari. Accepted: Sari is an administrator (part 2). The same by Rina, who is not one: rejected.

**3. The time zone corrected** — Nusantara is in Makassar, not Jakarta: `correct_time_zone` to `+08:00` with the reason "founded with the wrong zone". Accepted on the first day. Once a rental with a date has been recorded: refused, since that date would move.

**4. An agent and an outside system** — recorded by identity when a client is first allowed, or a sender first set up (part 3): "Claude at Nusantara" (`Agent`, client `https://claude.ai/…`); "Bank Mandiri" (`OutsideSystem`, belongs to the bank's *Organization*). Both always act with an approver.

## Left to other parts

| What | Part |
|---|---|
| Roles, the administrator, who may do what, "always at least one administrator who can log in", default read rules | 2 — rights and roles |
| The invitation, passkeys, allowing a client, recording the agent, the chat task, approval at once | 3 — logins and agents |
| Correct, retract, change a setting | 5 — repairing data; restoring the previous value in stage 3 |
| The translations of the system's own texts, as labels per language (D-225) | With the catalogue of codes; English only in v1 (F-8) |
| Tasks of woken agents, outside systems' keys, held messages, notices, the security summary, erasure | Their stages |

## The reader's language (F-8)

Which language a person is shown, in order (D-225): their own language, then the organisation's language, then English. A text not written in that language falls back to English, its language marked. **v1 writes English only**; another language — Indonesian or any — is added later as labels, with no code.
