# Sample pages of the base modules

**To look at and decide on, not to build on.** One file, `index.html`, opened in a browser; it asks nothing of any network. Made for slice 5b of stage 1 ([B-11](../../docs/decisions.md)): what stands on the base modules' own pages, and in which order. The look is the shell's as it is, its style copied from [`components/c14-web-shell`](../../components/c14-web-shell/src/shell.css). The company and its people are invented; the system does not run behind it, and only the refusals the example needs are played.

**The pages:** people; one person; recording and changing a person; members and roles, given and ended; this organisation, its language and time zone; clients; the agents allowed; the proposals that wait. Identity's own pages (login, allowing a client, confirming) are not among them: a line stands in their place.

The strip at the top belongs to the example. *Read as* changes the reader; *Show* marks what each part still needs, by the numbers below; the two others show the choices asked of the system's owner.

## What the pages need

From the forms at `v1.0.6` ([the form of a view](../../specification/spec/3-components/c13-presentation/02-form-of-a-view.md), [its writing](../../specification/spec/3-components/c2-model-store/12-module-text-format.md#the-view)) and the page description ([F-35](../../docs/findings.md)).

**a. A view can say it; this build does not draw it.** It reads views of the pattern *list* alone, with properties as columns.

| | |
|---|---|
| a1 | Views of the patterns *detail* and *form*: every page here but the lists |
| a2 | An action on each row (`row_actions`); the page description has no place for it |
| a3 | A part shown only when something holds (`when`): for administrators only, or where the act fits |
| a4 | A value reached through another (`path`): the agent of a proposal's task |
| a5 | Fields to read beside a form (`side`) |
| a6 | A computed value as a column: is a member, is an administrator, can log in |
| a7 | `help` of a view and of a field; the page description has no place for it |
| a8 | The menu for each role (`navigation`), a card of the application |
| a9 | A link from one view to another |

**b. It needs a card more in the base modules**, whose content the system's owner approves.

| | |
|---|---|
| b1, b2, b3 | Three named readings, a form not built either: members with their roles, by name; tasks that have not ended; proposals that wait |
| b4 | Changing the organisation's name: no kind of action does. "Correct a value" would say the old name was never true |
| b5 | Stopping an agent before its time ends |
| b6 | Saying no to a proposal: it waits for ever |
| b7 | Taking an e-mail away: "change a person" can only put another in its place |

**c. No form can say it.** The pages show these only when *Show* asks for them, or do as the system does today.

| | | Drawn as |
|---|---|---|
| c1 | An action above a list that is on none of its rows: the pattern *list* has columns, row actions, and actions on many rows. The page description has `actions` there | Drawn, marked |
| c2 | The order of a list of a concept. Only a named reading has one | Drawn by name, marked |
| c3 | "What refers to it" in a detail: named in words, with no writing for which, nor for its columns | Drawn, marked |
| c4 | An action beside one field, and which setting it changes: an item names a kind of action, not the property | Drawn as the generated base does, marked |
| c5 | The second entity of an action: `on` names one, and "this organisation" is no source of a value | The organisation is asked for, as today |
| c6 | An entry of the menu, or a link, that opens one entity | A list of one row |
| c7 | That a view of a detail stands in place of the generated page, wherever a name leads. An extension of the generated base would keep its address; whether it can say all that is drawn here is not tried | Drawn as if it did, marked |
| c8 | What a proposal proposes: it is no property ([F-61](../../docs/findings.md)) | Only when asked for |
| c9 | Since when a value holds, and when a thing was recorded | Only when asked for |
| c10 | The day from which an act holds, in a form. Without it no role can be planned ahead, nor a planned one withdrawn | Only when asked for |
| c11 | A code by its name, chosen from a list: "en", "+07:00" are texts | The code, with a line of help |

## Decided while drawing

Each can be refused.

- A person is changed in empty fields, with today's values beside them. Filled in beforehand, every value would be recorded again, changed or not, and one emptied would stay as it was, in silence.
- A list whose things have no name of their own begins with a value that can be opened, as the time an agent is allowed until: otherwise the shell adds a column of identifiers.
- A client shows whether it is an own application, never its kind: the kind of one not marked is "None", though it means an agent platform.
- The rights stand last on a person's page, after what is asked for more often.

## Seen in the shell while drawing

The example mends the first two in its own style; the shell is not changed.

- In a narrow table a name is broken inside a word, "Sant-oso".
- Words hidden from the eye in a table that scrolls would widen the whole page on a phone, once rows have actions.
- **On a phone the actions of a row stand out of sight**, to the right, until the table is moved. The same actions stand on the page the row opens.
- "Can log in" says yes of one who is only invited, as its card defines it.
