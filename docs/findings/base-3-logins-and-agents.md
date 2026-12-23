# Base modules, part 3 — logins and agents

*Finding F-10, **approved** by the system's owner on 14 Dec 2026 — the kinds of action of identity's acts that stage 1 needs, the client, the chat task, and what they open and refuse (D-392: approved by the system's owner before its code). **Amended on 15 Dec 2026** ([F-14](../findings.md)): an invitation, a passkey, a client, an agent, and a task are recorded only through the acts below, never by a fact added directly or a kind of action of another module. **Amended on 16 Dec 2026** ([F-22 – F-25](../findings.md)): one agent per client is a rule; a task's 30 days are kept by the rule; who sees a passkey's handle.*

**What the specification fixes** ([C7](../../specification/spec/3-components/c7-identity.md); [C2 base modules](../../specification/spec/3-components/c2-model-store/11-base-modules.md#base-modules-the-application-and-the-birth-package); [§2 terms](../../specification/spec/2-architecture.md#the-systems-own-terms), "Task"):

- **Every act that grants or ends access is a kind of action of the configuration layer**, recorded through the write gate and judged by content; identity carries it out only once it is recorded (D-178, D-344). Identity reads only the facts of its own kinds.
- **An invitation** is a link used once, bound to a person, valid 72 hours (D-176, D-391). **Registering and revoking a passkey** are recorded, the person as actor, so that content knows who can log in and an administrator sees that an invitation was used (D-343). The name a device shows is not kept by identity.
- **The kind of a client** is set by an administrator; a client not yet known is an agent platform; **the official shell is a person's own application from birth** (D-173, D-279).
- **One agent entity per client per organisation**, recorded when the client is first allowed; its name from the client's document (D-175, D-343).
- **A chat task is one allowing:** on the page "allow this client" the person chooses the workflow, if any, and how long the task lives — 8 hours by default, at most 30 days (D-175, D-391). Every action of the agent names its task; the token lives as long as the task.
- Who may invite and who may allow a client are content in Permissions; allowing: every person, for themselves (D-175, D-176).

## Cards added to System (`uniti-base/system`)

### Concepts

| Card | Label | What it is |
|---|---|---|
| `Client` | Client | An application or agent platform that reaches the organisation — "Claude", "the Uniti shell", a cashier application. Known by its identifier |
| `Invitation` | Invitation | A link made for one person, used once, to register their first passkey — or a new one, when all are lost |
| `Passkey` | Passkey | A key on one of a person's devices, with which they log in and confirm. The device's own name is never kept |
| `Task` | Task | What an agent works under. In stage 1, a chat task: one allowing by a person, for a time |

### Properties

| Card | Label | On | Type | Notes |
|---|---|---|---|---|
| `identifier` | Identifier | `Client` | Text | The address of its document, or the one an administrator gave it (D-343) |
| `client_kind` | Kind of client | `Client` | Choice: *agent platform*, *own application* | An agent platform until an administrator marks it otherwise (D-173) |
| `name` | Name | `Client` | Text | From the client's document |
| `client` | Client | `Agent` | Reference to `Client` | **Changes part 1**, where it was a text: the agent of one client |
| `invited` | Invited | `Invitation` | Reference to *Person* | Who may use it |
| `used_by` | Used by | `Invitation` | Reference to `Passkey` | Set when a passkey is registered from it: used once |
| `holder` | Holder | `Passkey` | Reference to *Person* | Whose key it is |
| `handle` | Handle | `Passkey` | Text | Opaque, from identity — the way to find the key again, nothing more. Opened by no read rule (F-24) |
| `revoked` | Revoked | `Passkey` | Yes/no | Revoked keys never log in again |
| `agent` | Agent | `Task` | Reference to `Agent` | Who works under it |
| `for_person` | For | `Task` | Reference to *Person* | On whose behalf; the agent's rights are that person's |
| `workflow` | Workflow | `Task` | Text, the address of an agent workflow | Optional; none in a chat with no workflow |
| `lives_until` | Lives until | `Task` | Instant | At most 30 days after it starts; 8 hours by default |

### Kinds of action

| Card | Label | Actor | Entities | The caller gives | A confirmation of will |
|---|---|---|---|---|---|
| `invite` | Invite a person | One who may invite | `invitation` new | The person — a member | Yes |
| `register_passkey` | Register a passkey | The person themselves | `passkey` new; `invitation` existing, optional | The handle; the invitation, for a first key | — (the passkey itself) |
| `revoke_passkey` | Revoke a passkey | The holder, or an administrator | `passkey` existing | — | Yes |
| `allow_client` | Allow a client | The person, for themselves | `client` existing or new; `agent` existing or new; `task` new | The client's identifier and name; the workflow; how long | On the page "allow this client", with a passkey |
| `mark_client_kind` | Mark a client's kind | Administrators | `client` existing | The kind | Yes |

**Founding** (part 1) also records **the official shell** as a `Client` of the kind *own application*.

## Cards added to Permissions (`uniti-base/permissions`)

| Card | Kind | Rule |
|---|---|---|
| `may_allow_client` | Right, open | Every member, for themselves (D-175) |
| `invite_only_members` | Constraint | An invitation is only for a member. "Only a member can be invited." |
| `invitation_used_once` | Constraint | An invitation is used by one passkey, by the person invited. "This invitation was used already, or is not for you." Its life of 72 hours is kept by identity, which refuses a link past it |
| `passkey_by_its_holder` | Constraint | A passkey is registered by its holder; revoked by its holder or an administrator. "Only the holder or an administrator may do this." |
| `allow_for_oneself` | Constraint | A person allows a client only for themselves, and a task lives at most 30 days. "A task can only be for yourself, for at most 30 days." |
| `agent_of_one_client` | Constraint, in System | An agent stays with its client, and a client has one agent (D-175; F-25). "A client has one agent, and an agent one client." |
| `client_known_once` | Constraint, in System | No two clients have the same identifier (F-25). "This client is recorded already." |
| `client_kind_by_administrators` | Change rule (F-56) | Only an administrator marks a client's kind, of a client already recorded. "Only an administrator may do this." |
| `own_acts_only_…` | Constraint, per concept | An invitation changes only by inviting, registering a passkey, or founding; a passkey only by registering and revoking; a client only by allowing it, marking its kind, or founding; an agent and a task only by allowing a client (F-12, F-14). Otherwise one who may import could record a passkey of their own for Sari, and log in as her. "This changes only through its own act." |
| `own_logins` | Read rule | A person's own invitations, passkeys, and tasks — to that person |
| `administrators_see_logins` | Read rule | Every invitation — used or not —, every passkey's holder and whether revoked, every task — to administrators |
| `members_see_clients` | Read rule | Clients and their kind — to members |

**"An administrator who can log in"** (part 2) now reads: a member and administrator, holding a passkey not revoked or an invitation not yet used — and whose login was not ended (stage 3). The founder counts from birth, through the first invitation. **Amended on 24 Dec 2026** (F-55, 8): the rule that keeps one administrator asks for a passkey; "can log in" itself still counts an invitation, also one past its 72 hours.

## Examples

1. **Sari's first login.** At founding the operator hands Sari her invitation. She opens it on her phone and registers a passkey: `register_passkey`, actor Sari, using the invitation. The invitation is used; a second try with the same link is refused.
2. **Rina is invited.** Sari invites Rina, a member, and confirms with her passkey. Inviting Pak Joko, not a member: refused. Sari sees, the next day, that Rina's invitation was used.
3. **A lost phone.** Rina logs in with her laptop's passkey and revokes the phone's. A thief with the phone cannot log in.
4. **Sari connects Claude.** On the page "allow this client" Sari chooses no workflow and 8 hours, and touches her passkey. Recorded in one action: the client "Claude" (an agent platform), the agent "Claude at Nusantara", and a task for Sari until 17:00. At noon Claude connects again: the same task. At 17:00 it ends; Claude cannot read or act until Sari allows it again.
5. **Two people, one agent.** Rina allows Claude too: the same client and agent, a new task for Rina. "What did Claude do for Rina" is the actions naming her task.
6. **A cashier application.** A developer's cashier app connects; it starts as an agent platform. Sari marks it *own application*.

## Left to other parts and stages

| What | Where |
|---|---|
| **An agent's writing approved at once** by its person — the proposal and its approval | Part 4 — approval at once |
| Correct, retract, change a setting | Part 5 — repairing data |
| Ending a login, the handover list, "take over", keys for outside systems and workflows, secrets, operators' logins, relocation, erasure, recovery | Their stages (3, 5, and 8) |
| Tasks of agents woken by reactions, with a subject; advance approvals | Stage 3 |
