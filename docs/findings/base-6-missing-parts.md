# Base modules, part 6 — the parts still missing from the cards

*Finding F-17, **approved** by the system's owner on 15 Dec 2026, as proposed — what the standard requires of every card before a module may be frozen, and the five parts before it did not say: whether each value is personal, what each concept includes and excludes, and the definition of two lists. 62 parts in all (D-392: approved by the system's owner before the documents were filled in). **Amended on 16 Dec 2026** ([F-22 – F-25](../findings.md)): the rights, `can_log_in`, `direct_writers`, and `handle` carry `named_only`, so that only a rule that names them opens them.*

**What the standard requires:** every property and every computed property states whether its value is personal (CONCEPT-3, CONCEPT-20, CALC-4); every concept states what it includes and what it does not (CONCEPT-1); every list of choices has a definition (VALUE-19). The graph's compiler checks them as the completeness of a module.

## Personal, or not

**Personal means:** closed unless a read rule names it (D-25), never shown to an agent in a chat with no workflow (D-180), and destroyed when a person is erased (D-55). **A mark may later change from no to yes, never from yes to no** (`form/04` §2.9).

| Values | Personal | Why |
|---|---|---|
| A person's name, e-mail, own language | **Yes** — approved already (F-7, F-8) | They say something about the person |
| **The roles**: members, administrators, who may add facts directly; every right computed from them (`is_member`, `is_administrator`, the seven `may_…`) | **No** | A reference says *which entity*, not who they are: the name stays closed behind its own mark. The standard marks a reference to a person the same way (`form/04`, its example). An agent must be able to see who may approve |
| **Logins**: an invitation's person and the passkey that used it; a passkey's holder, handle, whether revoked; `can_log_in` | **No** | References and opaque codes; the read rules already open them only to the person and to administrators (part 3). The key itself is never a fact |
| **Agents and tasks**: the agent, for whom, the workflow, until when; the agent's client; a client's identifier and kind; `is_own_application` | **No** | What an agent may do for someone is the organisation's matter, shown to the person and to administrators |
| **Proposals and approvals**: the approver, the task, what it approves, the confirmation's fingerprint, carried out, the status | **No** | The values proposed keep the mark of their own property (part 4) |
| **The organisation and its systems**: name, time zone, language, the installed application and set; whom an outside system belongs to | **No** | Nothing about a person. A person's name is a property of its own |

## What each concept includes, and does not

| Concept | Includes | Does not include |
|---|---|---|
| **This organisation** (`Organisation`) | The one organisation this kernel belongs to, a company, a school, a shop of one person | A customer, a supplier, or a branch: those are *Organization* of `uniti/party`, or a module's own concept |
| **Agent** | An AI that reads and proposes for a person, through one client | A person; a program that only sends messages in (an outside system); the organisation's own automation (the system) |
| **Client** | An application or an agent platform through which people or agents reach the organisation: the Uniti shell, Claude, a cashier application | The person or the agent who uses it; a payment provider that sends messages in (an outside system); a customer |
| **Outside system** | A system of another party that sends messages in: a payment provider, a courier, a bank | An agent; a client a person logs in with; the party it belongs to |
| **The system** (`System`) | The organisation's own automation, as the actor of what its reactions record | An agent; an outside system; the operator of the server |
| **Kernel** | The entity that carries the installations of an example kernel | The kernel of an organisation: there, *This organisation* carries them |
| **Invitation** | A link for one member to register a passkey, the first or a new one after all were lost | An invitation to a meeting; allowing a client; making a person a member |
| **Passkey** | A key on one device of a person, for logging in and confirming | A password; a key of an agent or an outside system; the name of the device |
| **Task** | One allowing of an agent by a person, for a time | A piece of work given to a person: a module that plans work has its own concept |
| **Proposal** | An action an agent or a person puts forward, waiting for, or decided by, its one approver | A business offer to a customer, such as a quotation; an action recorded without approval |
| **Approval** | One person's yes to one proposal, given on the confirmation page | A refusal; an approval in advance (stage 3); a business approval a module defines, such as a manager's sign-off on a purchase |

## The two lists

| List | Definition |
|---|---|
| **Kind of client** (`ClientKind`) | What a client is to the organisation: **an agent platform**, whose agents act for a person and need an approver; or **the organisation's own application**, in which a person acts directly |
| **Status of a proposal** (`ProposalStatus`) | Where a proposal stands: **waiting** for its approver; **done**, its action recorded; **failed to record**, approved, but the action was refused when it was checked again |

## In the documents

The three documents hold these parts, and the test of the base modules checks that each is complete, so that a part cannot be forgotten again.
