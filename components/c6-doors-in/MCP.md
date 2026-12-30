# MCP at `/mcp`: every must, and where it is met

B-36, condition 1. **Every rule that MCP's text makes a must for a server**, in the two revisions spoken here (F-84): that of 28 July 2026 (`2026`) and that of 25 November 2025 (`2025`). Gathered from the pages of [the specification of MCP](https://modelcontextprotocol.io/specification/2026-07-28/) by every *must*, *required*, and *shall*; rules that bind clients alone are left out. **Made again at each new revision.** Each rule is told in our words; its page, in either revision, is named beside it.

**Met** names the test that shows it: of the shape — [of MCP](shape/src/mcp/tests.rs), [of the tools](shape/src/tools/tests.rs), [of a reading](shape/src/reading/tests.rs) —, of [the limits](http/src/limits.rs), or over the network — [who comes in](door/tests/served/agents.rs), [what is read](door/tests/served/readings.rs). *`/mcp` is opened by no build yet.*


## Messages

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | A message is JSON-RPC 2.0, in UTF-8 | basic/index | Met | `a_message_is_json_rpc_or_is_refused` |
| `2026`, `2025` | A request has an ID, a text or an integer, never `null`; a notification has none | basic/index | Met | `a_message_is_json_rpc_or_is_refused` |
| `2026`, `2025` | An answer carries the ID of what it answers; it is left out only where it could not be read | basic/index | Met | `an_answer_carries_the_id_it_was_asked_with` |
| `2026`, `2025` | A result has `result`; an error has `error`, with a whole `code` and a `message` | basic/index | Met | `an_answer_carries_the_id_it_was_asked_with` |
| `2026` | Every result says its `resultType` | basic/index | Met | `every_result_of_the_newest_says_that_it_is_whole` |
| `2026`, `2025` | A notification is never answered | basic/index | Met | `what_asks_for_no_answer_is_told_nothing` |
| `2026` | No code of −32000 to −32019 is newly used; of −32020 to −32099 only those defined, as defined; never −32002, −32042 | basic/index | Met | `only_codes_given_by_mcp_or_ours_are_used` |
| `2026`, `2025` | Nothing is assumed of the values of `_meta` under keys kept for MCP | basic/index | Met | `numbers_are_read_in_the_envelope_alone` |
| `2026`, `2025` | Keys of our own in `_meta` have the form it asks | basic/index | Met | `a_tool_is_listed_as_mcp_writes_it` |
| `2026` | Nothing is inferred from requests before; what is kept between calls has a name, given in the call | basic/index | Met | `nothing_of_a_request_is_kept_for_the_next` |

## Schemas

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | JSON Schema 2020-12 is supported; every schema given is valid in it; arguments are judged by it | basic/index | Met | `every_schema_is_whole_in_itself`, `what_a_tool_is_given_is_judged_by_its_schema` |
| `2026`, `2025` | A `$ref` to the network is never followed | basic/index | Not applicable | No schema is taken from a client, and none we write has a `$ref` |
| `2026`, `2025` | `inputSchema` is an object of JSON Schema, never `null` | server/tools | Met | `a_tool_is_listed_as_mcp_writes_it` |
| `2026`, `2025` | A result keeps to the `outputSchema`, where one is given | server/tools | Not applicable | None is given |

## Version and what each side can

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026` | A request without the version or the capabilities of its client in `_meta` is refused, −32602, with 400 | basic/index | Met | `each_request_says_its_version_and_what_its_client_can` |
| `2026` | No capability is relied on that the client did not declare (−32021) | basic/index | Not applicable | None is needed: nothing is ever asked of a client |
| `2026` | A version not spoken is refused, −32022, with 400 and those that are | basic/versioning | Met | `a_version_not_spoken_is_told_with_those_that_are` |
| `2026` | `server/discover` is answered | server/discover | Met | `what_is_spoken_here_is_told_in_both_revisions` |
| `2026` | An extension that one side alone has is done without | basic/versioning | Not applicable | None is offered; what a client declares is not read |
| `2025` | `initialize` is answered with the version, the capabilities, and who answers; the same version if it is spoken, otherwise one that is | basic/lifecycle | Met | `what_is_spoken_here_is_told_in_both_revisions` |
| `2025` | Afterwards only that version, and only what was agreed, is used | basic/lifecycle | Met | `a_version_not_spoken_is_told_with_those_that_are` |
| `2025` | A version not spoken in the header is refused with 400 | basic/transports | Met | `a_version_not_spoken_is_told_with_those_that_are` |
| `2025` | `ping` is answered at once, with an empty result | basic/utilities/ping | Met | `what_is_spoken_here_is_told_in_both_revisions` |

## Over HTTP

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | One address, asked by `POST` | basic/transports | Met | `mcp_is_one_address_asked_by_post_alone` |
| `2026`, `2025` | The `Origin` is judged at every request; a wrong one is refused with 403 | basic/transports | Met | `mcp_is_one_address_asked_by_post_alone` |
| `2026`, `2025` | What asks for no answer is accepted with 202 and no body, or refused with an error of HTTP | basic/transports | Met | `what_asks_for_no_answer_is_told_nothing` |
| `2026`, `2025` | A request is answered by one JSON document, or by a stream | basic/transports | Met | `mcp_is_spoken_in_both_revisions` |
| `2025` | A `GET` opens a stream, or is answered 405 | basic/transports | Met | `mcp_is_one_address_asked_by_post_alone` |
| `2026` | A method not known is 404 with −32601 | basic/transports/streamable-http | Met | `a_method_not_known_is_404_in_the_newest_alone` |
| `2026` | The version is in the header too, and the same as in the body; otherwise 400 with −32020, also where it is missing | basic/transports/streamable-http | Met | `header_and_body_say_the_same`, `a_version_not_spoken_is_told_with_those_that_are` |
| `2026` | So is the method, and the name of the tool, which is decoded first where it is encoded | basic/transports/streamable-http | Met | `header_and_body_say_the_same` |
| `2026` | A header that holds signs not allowed is refused, 400 with −32020 | basic/transports/streamable-http | Met | `header_and_body_say_the_same` |
| `2026`, `2025` | The names of headers are read whatever their letters, large or small | basic/transports | Met | `mcp_is_spoken_in_both_revisions` |
| `2026` | `Mcp-Param-…` is judged against the body | basic/transports/streamable-http | Not applicable | No parameter is marked to be repeated in a header; such a header is ignored |
| `2026` | A stream closed by the client ends the request; streams carry what belongs to their request alone | basic/transports/streamable-http | Not applicable | No stream. A client that leaves is told nothing; what was begun is finished |
| `2025` | Sessions, the numbers of events, and going on with a stream | basic/transports | Not applicable | No session and no stream; `Mcp-Session-Id` and `Last-Event-ID` are ignored |
| `2026`, `2025` | Speaking over standard input and output | basic/transports/stdio | Not applicable | The doors are on the network alone |

## Tools and lists

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | The capability `tools` is declared | server/tools | Met | `what_is_spoken_here_is_told_in_both_revisions` |
| `2026`, `2025` | `tools/list` is answered, by who asks and never by the connection | server/tools | Met | `a_tool_closed_meanwhile_is_refused_at_once`, `nothing_of_a_request_is_kept_for_the_next` |
| `2026` | `server/discover` and `tools/list` say how long they hold, zero or more, and for whom | server/utilities/caching | Met | `every_list_says_that_it_is_private` |
| `2026` | Every page of a list says the same of for whom | server/utilities/caching | Not applicable | A list is one page |
| `2026` | Who may see is judged by us, never left to `cacheScope` | server/utilities/caching | Met | `a_tool_closed_meanwhile_is_refused_at_once` |
| `2026`, `2025` | Inputs are judged | server/tools | Met | `what_a_tool_is_given_is_judged_by_its_schema`, `what_is_asked_is_read_strictly` |
| `2026`, `2025` | Access is judged | server/tools | Met | `an_agent_comes_in_with_its_own_token_and_nothing_else`, `what_is_closed_to_an_agent_is_as_what_is_not_there`, `a_tool_closed_meanwhile_is_refused_at_once` |
| `2026`, `2025` | Calls are limited | server/tools | Met | `the_agents_of_a_person_are_counted_together_and_apart_from_them`, `agents_meet_the_limits_in_words_they_read` |
| `2026`, `2025` | Outputs are made safe | server/tools | Met | `what_a_tool_answers_stays_inside_its_answer` |
| `2026`, `2025` | A cursor is opaque to the client; one that is wrong is an error (a should) | server/utilities/pagination | Met | `a_message_is_json_rpc_or_is_refused` |

## Who comes

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | The metadata of the protected resource is published (RFC 9728), with who gives the tokens, and a 401 says where it is | basic/authorization | Met | `an_agent_is_told_where_to_log_in` |
| `2026`, `2025` | A token is judged at every request, before anything is done | basic/authorization | Met | `an_agent_comes_in_with_its_own_token_and_nothing_else` |
| `2026`, `2025` | Only a token given for this address is taken; one ended, or not valid, is 401 | basic/authorization | Met | `an_agent_comes_in_with_its_own_token_and_nothing_else` |
| `2026`, `2025` | 401 for one not known, 403 for what a scope does not hold, 400 for a request not well formed | basic/authorization | Met | `an_agent_comes_in_with_its_own_token_and_nothing_else`. One scope is given, so 403 is never needed |
| `2026`, `2025` | A token is never read from the address asked | basic/authorization | Met | `an_agent_comes_in_with_its_own_token_and_nothing_else` |
| `2026`, `2025` | Tokens are stored securely | basic/authorization | Met | `what_an_agent_holds_is_not_in_the_file`. Its fingerprint alone is kept |
| `2026`, `2025` | A token is passed on to nobody | basic/authorization | Not applicable | Nothing is asked of another server for an agent |
| `2026` | A broader scope holds the narrower | basic/authorization | Not applicable | There is one scope |
| `2026`, `2025` | What binds the server that gives the tokens: OAuth 2.1, PKCE, addresses to return to compared exactly, metadata of clients, `iss` | basic/authorization | **Not yet** | C7 answers for it, with its own tests (F-73, F-74, F-79); weighed line by line with the whole conformance of slice 4 |
| `2026`, `2025` | Its addresses are HTTPS | basic/authorization | **Departs** | A trial is on this machine alone, over plain HTTP (F-73, 7). An organisation's address is HTTPS |

## What is not offered

| Revision | The rule | Its page | State | Shown by, or why |
|---|---|---|---|---|
| `2026`, `2025` | Announcing that a list has changed; acknowledging one who listens | basic/patterns/subscriptions | Not applicable | Not offered until a module can be installed after the birth (F-84, 4; stage 5): to be weighed again then |
| `2026` | Asking something of the client in the midst of a request | basic/patterns/mrtr | Not applicable | Never done; what a client sends as if it were an answer, `requestState` too, is not read |
| `2026`, `2025` | Telling of progress | basic/patterns/progress | Not applicable | None is told: an answer is whole or is not there |
| `2026` | A client that leaves over HTTP cancels what it asked | basic/patterns/cancellation | Met | `what_is_asked_by_one_who_left_is_not_begun`. What has begun runs to its end: it reads, records nothing, and is told to nobody |
| `2025` | Cancelling by a notice | basic/utilities/cancellation | Not applicable | A notice of it is accepted, and does nothing: what was begun is finished |
| `2025` | Tasks | basic/utilities/tasks | Met | `what_is_not_offered_is_ignored_where_it_may_be`. The capability is not declared, so a call that asks for one is answered as any other |
| `2026`, `2025` | Messages of a log to the client | server/utilities/logging | Not applicable | None are sent |
| `2026`, `2025` | Resources, prompts, completion | server/resources, server/prompts, server/utilities/completion | Not applicable | Not declared: their methods are not known here |
