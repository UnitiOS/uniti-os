# The visual prototype of the shell

A prototype to be **judged by looking** (stage 1, step 1h): how the shell looks and answers a person's hand. **It is not the product's code** and nothing of it is used by `uniti`; the sample is invented, held in the page, and gone when the page is loaded again.

**To open it:** open `index.html` in a browser, from the folder; nothing to install, nothing fetched from the network. The dark bar at the top belongs to the prototype: computer or phone, light or dark, density, size of text, the organisation's colour.

## What it shows

One shop that rents camera equipment, on 16 December 2026. The parts of the specification (v1.0.6) it gives a look to:

| Part | Where to see it |
|---|---|
| The nine page patterns ([C13 B2](../../specification/spec/3-components/c13-presentation/02-form-of-a-view.md#page-patterns-and-their-regions)) | List: *Rentals*. Detail: *Rental R-0214*. Form: *Record a rental*. Board: *Rentals by status*. Calendar: *Pick-ups and returns*. Timeline: *Items over time*. Composed page: *Shop today*. Flow of steps: *New staff member*. Document: *Invoice INV-0231* |
| The locked signals, each opening its explanation ([C13 F](../../specification/spec/3-components/c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals)) | *All signals*, and in place on the pages |
| A number that explains itself, the two times, a proposal told apart from a fact ([C13 J](../../specification/spec/3-components/c13-presentation/10-design-system.md#the-design-system), point 7) | The total of R-0214; *Now* in the frame, then 3 December; *To handle* |
| An input for each type of value ([C13 J](../../specification/spec/3-components/c13-presentation/10-design-system.md#the-design-system), point 2) | *All inputs*; finding "which Budi?" in *Record a rental* |
| Refusals that mark the field; several approvals with one confirmation ([C13 H](../../specification/spec/3-components/c13-presentation/08-meeting-the-gates.md#meeting-the-gates)) | *Record a rental*, sent as it is; *Rentals by status*, R-0212 moved to *Settled*; *To handle* |
| The organisation's colour, giving way where it cannot be read ([C13 F](../../specification/spec/3-components/c13-presentation/06-preferences-and-signals.md#preferences-and-locked-signals), point 8) | *Organisation's colour* in the dark bar: yellow in light mode |

## What it does not show

- The map of relations, the graph of modules, the editor of drafts, the comparison of versions, the viewer of files, and "then and now" side by side: for the stages that build them.
- The past of every page: only *Rentals*, *Rental R-0214*, *Rentals by status*, and *Items over time* have one; the others say so.
- Every explanation: only the total of R-0214 has its full one. Some buttons only say what they would open, and the calendar shows the week only.

## Its language of signs

| Sign | Means |
|---|---|
| A dotted line under a number | Computed: open it to see how |
| Dashed and purple | A proposal: not yet a fact |
| Blue | Another time than now |
| Hatched | There, but not shown: closed, or redacted |
| Amber | Look before you rely on it |
| Red | Refused, or late |

No meaning rests on colour alone: each sign has its own words, and an icon or a pattern.

## The typefaces

Barlow for headings and Geist for text, as on the front page. Their files are not in the repository: they come from outside, and wait for the system's owner to choose the typefaces and then for the review of every addition from outside. Put in `fonts/`, they are used; without them the page shows the system's own.
