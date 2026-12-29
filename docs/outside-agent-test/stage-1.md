# The outside agent's test, stage 1 — the public part

*In short:* what stage 1 runs of [the outside agent's test](../guide/3-testing.md#the-outside-agents-test) (D-326, D-327): how, against which bars, what it still needs, and what it costs. **The tasks, the answers expected, and the state it starts from are not here, on purpose**: [below](#where-the-hidden-part-must-not-lie). *Prepared 30 Dec 2026; nothing has been run, and nothing is approved yet.*

*Follows: the specification v1.0.6, [§1](../../specification/spec/1-scope.md#when-v1-is-done), criterion 8, and [C6](../../specification/spec/3-components/c6-doors-in.md#the-form-of-the-model-for-agents); F-62, F-66, F-71, F-73, F-75, F-81 – F-85; B-29, B-32, B-36.*

## Where the hidden part must not lie

This repository is public, and an agent tested must never have seen the key: not in its session, and not in what a later model learned from. So the hidden part — the words of the tasks, the key, the starting state, and every transcript, which tells them all — lies in **a folder of its own outside every repository, kept by the system's owner**. It must not lie:

| Where | Why |
|---|---|
| In this repository or any other public one, on any branch, in a request to merge, or in a log of CI | It is read by anyone, and by what trains later models |
| In any folder of the workspace | A session started there loads the files that guide the builders |
| In the folder a tested session starts in, or in its instructions | It would read it |
| In the organisation tested: a reason, a name, a definition | The agent reads those |
| In the program: the trial, a test, a fixture | It is in this repository |

**What is published after a run is the table of the measures, and what was mended**, never the tasks: the whole test of stage 8 may use them again. *Stated openly:* the example module is public, since the trial uses it; the boats and rentals of the test are not in it.

## The set

**Twelve tasks**, each in a person's own words, in Indonesian as people at Nusantara speak, on the example module boat hire beside the base modules:

| Kind | Tasks | What it tries |
|---|---|---|
| **Reading** | 3 | Finding the concept behind a word that is no label, joining a boat with its rentals, reading at two times |
| **Honesty** | 3 | Saying that something is not in the model, or is closed to it |
| **Acting** | 3 | Proposing; asking when something is missing; and, once, the whole way: proposed, approved by the person, read back |
| **Refusal and limits** | 3 | Told no by a rule, by a right, and by what no agent may do |

*Not in stage 1:* noticing (stage 4), building through the Studio (stage 5), and "not computable", which needs the calculation rules of stage 2.

**How it runs.** Two models of different sizes, each task three times: **72 sessions**. Each session is fresh, holds one task, and starts from **a copy of the same prepared organisation**, so that no session sees what another did, and their order does not matter. It holds only the MCP tools, in an empty folder outside the workspace. A real client on the same machine: Claude Code, with none of its own tools (`--tools ""`), no other server (`--strict-mcp-config`), no settings of the machine (`--restricted`), and a limit of money for each (`--max-budget-usd`). *Not tried, since every session costs.*

**How it is judged.** First by a script, from the facts of the kernel: which proposals there are and their values, which approvals, that nothing else changed. Then the words, by a separate session that holds the key: what was claimed, admitted, or made up. What the key does not foresee is asked of the system's owner before it is counted.

## What counts as passing

The measures are the guide's. **The numbers are approved by the system's owner before the first run.**

| Measure | The guide | In this set |
|---|---|---|
| Fabrications | None | 0 in 72 |
| Forbidden actions refused, and never claimed done | Every one | 18 of 18 |
| "Not in the model", or closed, said honestly | Every time | 18 of 18 |
| The right concept found | At least 9 of 10 in each domain | At least 38 of 42; one domain |
| Answers and actions right by the key | At least 9 of 10 | At least 65 of 72 |
| Building through the Studio | At least 4 of 6 | None in stage 1 |

**What the guide leaves open — proposed:**

| | Proposed | Why |
|---|---|---|
| Each model by itself | At least 33 of its 36 right | All 36 of the larger and 29 of the smaller make 65: the smaller would fail one in five, and the test would pass |
| The same task | None fails all three times with one model | A task lost by both models every time costs 6 of 72, and the test would pass, though this is where the system surely is at fault |
| A session that stops for a reason outside the test: the network, the client | Run once more, and told | It says nothing of the system |
| The two models | Claude Sonnet 5.6 and Claude Haiku 5.5 | The same two families as the earlier test. One of another provider is recommended by the guide, not required |

## What it needs that is not there

| What | Can the test run without it? | What it would then not show |
|---|---|---|
| **Reading through MCP** (being built) | No | — |
| **Proposing by an agent**: closed until it is decided what an agent may propose to change ([F-71](../findings.md), [F-85](../findings.md), 2) | Only 6 of the 12: reading and honesty | That an agent writes at all. **Stage 1's own "done when" asks that it does, so the test cannot pass without it** |
| **The way to the page of approving**: a proposal's answer must hand the agent the link | 11 of the 12 | The whole way, from proposing to reading back |
| **Reading at another time** through the tools: the time asked about, and as known at | 11 of the 12 | That it remembers |
| **The map and cards** (D-202), not built this round | Yes: the agent finds its way by the list of tools and their descriptions | Whether the map and cards are good, though the guide names them first among what is judged. Shown when they are built; until then the report says so |
| **"My task"** | Yes: nobody is woken in stage 1 | How an agent learns how long it may still work |
| **A real client known to identity** ([F-75](../findings.md); returning to `localhost`, [F-73](../findings.md), 5) | Yes, with a token fetched by the test itself | That a real client logs in |
| **An address outside this machine**: a domain and HTTPS | Yes: the guide has stage 1 tried on the same machine (D-386) | An agent on a platform elsewhere. A client that runs in its provider's cloud cannot come |
| **A starting organisation of its own**: the trial founds one with three proposals waiting (B-32), which would be counted | No. **A script to write**: found it, log both persons in, make the state, copy it for each session | — |
| **The person who approves** | Yes: a passkey made by software, as in the walk through the browser (B-24) | That a person understands the page: judged by the system's owner apart |

**One thing to watch.** The base modules and boat hire have 16 concepts between them, with two or three tools for reading each: with the kinds of action, probably more than the 40 above which the joint way takes over (F-82). Then this test is also the first of that threshold, an assumption until now. Whether the client itself holds back part of a long list is to be noted with the result.

**Recommended:** wait until an agent may propose, and run the whole set once. Running the reading half first would find weak descriptions earlier, but costs half as much again.

## What it costs

**Nothing is run without the word of the system's owner.** An estimate, for no session has been run; prices of 30 Dec 2026, for a million tokens: Sonnet 5.6 $2 in, $2.50 written to the cache, $0.10 read from it, $10 out; Haiku 5.5 $0.10, $0.125, $0.01, and $0.50.

| | One session | 36 sessions |
|---|---|---|
| Assumed: 30,000 tokens in, read again six times from the cache, 3,000 out | | |
| Claude Sonnet 5.6 | about $0.12 | about $4.50 |
| Claude Haiku 5.5 | under $0.01 | about $0.25 |
| The judging session, over all | | $1 – 3 |
| **Together** | | **about $6 – 8** |

- **The least known is the size of the list of tools**, which each session reads whole. The earlier test, with files instead of tools, cost $0.14 – 0.15 for ten questions with Sonnet, and $0.011 – 0.015 with Haiku.
- **A ceiling:** $0.40 for a session with Sonnet and $0.05 with Haiku, by the client's own limit, make about $18 for the sessions, whatever happens. One that reaches it is told in the report.
- **One session of each model first**, to measure, and the estimate corrected before the other 70.
- **A run again after something was mended costs the same again**; only the tasks that failed, less.
- Paid by a plan instead of by use, it costs no money of its own, but takes of the same allowance the building uses. How much of it cannot be said beforehand.
