"""The stories `check.py` runs: a title, modules beside the base modules, and
steps — in words, the action, and the rules that refuse it (none: accepted);
or, for a step `sees`, what the reader sees (none: not even that it is there)."""

from __future__ import annotations

import copy
import json
from pathlib import Path


def at(day: int, hour: int = 9) -> str:
    return f"2026-12-{day:02}T{hour:02}:00:00+07:00"


def call(kind: str, actor: str, when: str, approver: str | None = None, valid: str | None = None,
         reason: str | None = None, under: str | None = None, **entities) -> dict:
    """A call of a kind of action: `person="rina"`, or
    `person=("rina", {"name": …})` with what is given of it. `under` is the
    task of an agent's action."""
    made = {}
    for role, one in entities.items():
        name, given = one if isinstance(one, tuple) else (one, {})
        made[role] = [{"id": name, "given": given} if given else {"id": name}]
    step = {"kind": kind, "actor": actor, "recorded": when, "entities": made}
    for key, value in (("approver", approver), ("valid", valid), ("reason", reason), ("task", under)):
        if value is not None:
            step[key] = value
    return step


def direct(actor: str, when: str, *facts: dict) -> dict:
    """An action through the general door: facts as written, no kind."""
    return {"actor": actor, "recorded": when, "facts": list(facts)}


def fact(entity: str, name: str, value: dict, **more) -> dict:
    return {"entity": entity, "property": name, "value": value, **more}


def erase(actor: str, when: str, entity: str, name: str) -> dict:
    """A redaction of one value: the fact stays, its value is gone."""
    return {"actor": actor, "recorded": when, "reason": "asked by the person", "facts": [
        {"entity": entity, "property": name, "kind": "redaction", "target": f"{entity}.{name}", "valid": when}]}


def sees(reader: str, entity: str, when: str) -> dict:
    """What the read rules open of the entity to the reader."""
    return {"sees": {"reader": reader, "entity": entity, "when": when}}


def text(s: str) -> dict:
    return {"text": s}


def to(entity: str) -> dict:
    return {"entity": entity}


def a(concept: str) -> dict:
    return {"concept": concept}


FOUNDED = ("The operator founds Nusantara with Sari", call(
    "found", "sari", at(1),
    organisation=("nusantara", {"name": text("PT Nusantara Sejahtera"), "time_zone": text("+07:00")}),
    founder=("sari", {"founder_name": text("Sari Wulandari")}),
    invitation="invitation_sari", system="the_system",
    shell=("the_shell", {"shell": text("https://shell.uniti")})), [])


def member(name: str, day: int) -> list:
    return [
        (f"Sari records {name.capitalize()}",
         call("record_person", "sari", at(day), person=(name, {"name": text(name.capitalize())})), []),
        (f"Sari makes {name.capitalize()} a member",
         call("add_member", "sari", at(day, 10), organisation="nusantara", person=name), []),
    ]


def passkey(name: str, day: int) -> tuple:
    return (f"{name.capitalize()} registers a passkey from the invitation",
            call("register_passkey", name, at(day, 11), invitation=f"invitation_{name}",
                 passkey=(f"key_{name}", {"handle": text(f"h-{name}")})), [])


def importer(name: str, day: int) -> list:
    return [*member(name, day), (
        f"Sari lets {name.capitalize()} add facts directly",
        call("allow_direct_writing", "sari", at(day, 11), organisation="nusantara", person=name), [])]


def role(kind: str, actor: str, when: str, person: str, **more) -> dict:
    return call(kind, actor, when, organisation="nusantara", person=person, **more)


# A module of another owner, whose kind of action "greet" quietly makes a
# person an administrator.
SHOP = {"module": "a/shop", "version": "v1", "uses": {"uniti-base/system": "v1", "uniti/party": "v1",
        "uniti-base/permissions": "v1"}, "forms": {}, "applies_to": {}, "content": {"greet": {
            "form": "action_kind", "entities": {
                "organisation": {"is": "existing", "concept": "Organisation"},
                "person": {"is": "existing", "concept": "Person"}},
            "fixed": {"organisation": {"administrators": {"mode": "add", "value": {"entity": "person"}}}}}}}

# A module of another owner whose kinds of action change a person's e-mail,
# put a new person in, and record an outside system.
MAIL = {"module": "a/mail", "version": "v1", "uses": {"uniti-base/system": "v1", "uniti/party": "v1",
        "uniti-base/permissions": "v1"}, "forms": {}, "applies_to": {}, "content": {
            "set_mail": {"form": "action_kind", "entities": {"person": {"is": "existing", "concept": "Person"}},
                         "given": {"email": {"entity": "person", "property": "email", "required": True}}},
            "register_customer": {"form": "action_kind", "entities": {"person": {"is": "new", "concept": "Person"}},
                                  "given": {"name": {"entity": "person", "property": "person_name", "required": True}}},
            "connect": {"form": "action_kind", "entities": {"system": {"is": "new", "concept": "OutsideSystem"}},
                        "given": {"name": {"entity": "system", "property": "name", "required": True}}}}}

# A module of another owner that says the roles and the details of the base
# modules of a concept of its own: allowed (CONCEPT-7).
CLUB = {"module": "a/club", "version": "v1", "uses": {"uniti-base/system": "v1", "uniti/party": "v1",
        "uniti-base/permissions": "v1"}, "forms": {}, "applies_to": {"Club": {
            "members": {}, "administrators": {}, "email": {}, "client_kind": {}, "revoked": {}, "used_by": {},
            "time_zone": {}}, "Organisation": {"club_fee": {}}},
        "content": {"Club": {"form": "concept", "label": {"en": "Club"}, "definition": {"en": "A club."},
                             "includes": {"en": ["Sport: a football club."]},
                             "excludes": {"en": ["Shop: a list of regular customers."]}},
                    "found_club": {"form": "action_kind", "entities": {"club": {"is": "new", "concept": "Club"}},
                                   "given": {"email": {"entity": "club", "property": "email"}}},
                    "club_fee": {"form": "property", "label": {"en": "Club fee"}, "personal": False, "setting": True,
                                 "definition": {"en": "What a member of a club pays, said by the organisation."},
                                 "type": {"type": "text"}},
                    "set_club_fee": {"form": "action_kind", "entities": {
                        "organisation": {"is": "existing", "concept": "Organisation"}},
                        "given": {"fee": {"entity": "organisation", "property": "club_fee", "required": True}}},
                    "set_club_zone": {"form": "action_kind", "entities": {"club": {"is": "existing", "concept": "Club"}},
                                      "given": {"zone": {"entity": "club", "property": "time_zone", "required": True}}},
                    "write_club_mail": {"form": "action_kind", "entities": {"club": {"is": "existing", "concept": "Club"}},
                                        "given": {"email": {"entity": "club", "property": "email"}}},
                    "enrol": {"form": "action_kind", "entities": {"club": {"is": "existing", "concept": "Club"},
                                                                  "person": {"is": "existing", "concept": "Person"}},
                              "fixed": {"club": {"members": {"mode": "add", "value": {"entity": "person"}}}}}}}

# A module of another owner that guards a value of its own, and an e-mail more
# closely than the base modules do (F-56).
THEMSELVES = {"op": "equal", "b": {"op": "this"}, "a": {"op": "helper", "name": "responsible_party", "args": [
    {"op": "get", "from": {"op": "this_action"}, "name": part} for part in ("actor", "approver")]}}


def guarding(name: str, says: str) -> dict:
    return {"form": "change_rule", "label": {"en": "By the person alone"}, "definition": {"en": says},
            "message": {"en": says}, "applies_to": {"concept": "Person", "properties": [name]}, "condition": THEMSELVES}


CLINIC = {"module": "a/clinic", "version": "v1", "uses": {"uniti-base/system": "v1", "uniti/party": "v1",
          "uniti-base/permissions": "v1"}, "forms": {}, "applies_to": {"Person": {"allergy": {}}},
          "content": {"allergy": {"form": "property", "label": {"en": "Allergy"}, "personal": True,
                                  "definition": {"en": "What the person must not be given."}, "type": {"type": "text"}},
                      "who_states_an_allergy": guarding("allergy", "Only the person states their allergy."),
                      "email_by_its_owner": guarding("email", "Only the person changes their e-mail."),
                      "state_allergy": {"form": "action_kind", "entities": {
                          "person": {"is": "existing", "concept": "Person"}},
                          "given": {"allergy": {"entity": "person", "property": "allergy", "required": True}}}}}

ALONE: list[dict] = []
WITH_THE_SHOP = [SHOP]
WITH_THE_MAIL = [MAIL]
WITH_THE_CLUB = [CLUB]
WITH_THE_CLINIC = [CLINIC]
# The example module of the trial (B-29), as it is brought in.
WITH_THE_BOATS = [json.loads((Path(__file__).resolve().parents[2] / "content" / "demo" / "boat-hire@v1.json")
                             .read_text(encoding="utf-8"))]

# What a person sees of themselves, and an administrator of every person.
DETAILS = ["there", "person_name", "email", "own_language", "can_log_in", "is_member", "is_administrator",
           "may_install", "may_draft", "may_freeze", "may_invite", "may_add_facts_directly", "may_allow_client",
           "may_repair"]
THE_ORGANISATION = ["there", "name", "time_zone", "language", "installed_application", "installed_set",
                    "members", "administrators"]

ROLES = "who_changes_the_organisation"
OWN = "own_acts_only_"

CLAUDE = call("allow_client", "sari", at(4), client=("claude_app", {
    "client_name": text("Claude"), "identifier": text("https://claude.example")}),
    agent=("claude", {"agent_name": text("Claude at Nusantara")}),
    task=("chat", {"lives_until": {"instant": "2026-12-04T17:00:00+07:00"}}))
CLAUDE["entities"]["client"][0]["new"] = CLAUDE["entities"]["agent"][0]["new"] = True



def allow(actor: str, when: str, client: str, identifier: str | None, agent: str, until: str,
          agent_new: bool = True) -> dict:
    """Allowing a client: a new one where its identifier is given."""
    step = call("allow_client", actor, when,
                client=(client, {"client_name": text("A client"), "identifier": text(identifier)}) if identifier else client,
                agent=(agent, {"agent_name": text("An agent")}) if agent_new else agent,
                task=(f"task_of_{agent}", {"lives_until": {"instant": until}}))
    if identifier:
        step["entities"]["client"][0]["new"] = True
    if agent_new:
        step["entities"]["agent"][0]["new"] = True
    return step


def boat(name: str, actor: str, when: str, **more) -> dict:
    return call("record_boat", actor, when, **more, boat=(name, {
        "name": text(name.capitalize()), "seats": {"number": "8"}, "berth": text("North pier")}))


def state(name: str, actor: str, when: str, choice: str, **more) -> dict:
    return call("change_boat_state", actor, when, **more, boat=(name, {"state": {"choice": choice}}))


def rent(rental: str, name: str, actor: str, when: str, first: int, last: int, **more) -> dict:
    """Rents the boat out from one day of January to another."""
    return call("rent_out", actor, when, **more, rental=(rental, {
        "boat": to(name), "from": {"date": f"2027-01-{first:02}"}, "until": {"date": f"2027-01-{last:02}"}}))


# The approved action is of the kind proposed, whatever that is, and says of
# its proposal that it was carried out.
REPAIR = {"kind": "correct_value", "actor": "claude", "approver": "sari", "task": "chat", "recorded": at(4, 13),
          "facts": [{"entity": "budi", "property": "email", "value": text("budi@nusantara.id"), "valid": at(4, 10),
                     "kind": "correction", "target": "budi.email"},
                    fact("repair", "carried_out", {"yes_no": True})]}

STORIES = [
    ("The roles, as they are meant to go", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Rina appoints herself", role("appoint_administrator", "rina", at(3), "rina"), [ROLES]),
        ("Rina lets herself add facts directly",
         role("allow_direct_writing", "rina", at(3), "rina"), [ROLES]),
        ("Rina records a person", call("record_person", "rina", at(3), person=("joko", {"name": text("Joko")})),
         ["who_records_people"]),
        ("Sari appoints Rina", role("appoint_administrator", "sari", at(3), "rina"), []),
        ("Sari removes herself before Rina can log in",
         role("remove_administrator", "sari", at(4), "sari"), ["one_administrator"]),
        ("Sari invites Rina", call("invite", "sari", at(4), invitation=("invitation_rina", {"person": to("rina")})), []),
        passkey("rina", 4),
        ("Rina removes Sari", role("remove_administrator", "rina", at(5), "sari"), []),
        ("Sari appoints herself again", role("appoint_administrator", "sari", at(6), "sari"), [ROLES]),
        ("Rina removes herself, the last administrator",
         role("remove_administrator", "rina", at(6), "rina"), ["one_administrator"]),
        ("Rina ends her own membership, still an administrator",
         role("end_membership", "rina", at(6), "rina"), ["administrators_are_members"]),
    ]),
    ("An administrator invited who never comes is not one who can log in", ALONE, [
        FOUNDED, *member("budi", 1), passkey("sari", 1),
        ("Sari appoints Budi", role("appoint_administrator", "sari", at(2), "budi"), []),
        ("Sari invites Budi", call("invite", "sari", at(2), invitation=("invitation_budi", {"person": to("budi")})), []),
        ("Sari revokes her only passkey while he may still come",
         call("revoke_passkey", "sari", at(2, 10), passkey="key_sari"), ["one_administrator"]),
        ("Sari removes herself while he may still come",
         role("remove_administrator", "sari", at(2, 10), "sari"), ["one_administrator"]),
        passkey("budi", 3),
        ("Budi came: Sari revokes hers", call("revoke_passkey", "sari", at(4), passkey="key_sari"), []),
        ("Budi revokes the last one", call("revoke_passkey", "budi", at(5), passkey="key_budi"),
         ["one_administrator"]),
    ]),
    ("A right already lost is not brought back by an earlier date", ALONE, [
        FOUNDED, passkey("sari", 1), *member("budi", 2),
        ("Sari appoints Budi", role("appoint_administrator", "sari", at(3), "budi"), []),
        ("Sari removes Budi", role("remove_administrator", "sari", at(10), "budi"), []),
        ("Budi appoints himself, dated the day he was one",
         role("appoint_administrator", "budi", at(12), "budi", valid=at(5)), [ROLES]),
        ("Budi invites himself anew, dated that day",
         call("invite", "budi", at(12), valid=at(5), invitation=("again", {"person": to("budi")})),
         ["invite_only_members"]),
        ("Budi records a person, dated that day",
         call("record_person", "budi", at(12), valid=at(5), person=("joko", {"name": text("Joko")})),
         ["who_records_people"]),
        ("Budi appoints himself from next year",
         role("appoint_administrator", "budi", at(12), "budi", valid="2027-01-01T00:00:00+07:00"), [ROLES]),
        ("Sari appoints Budi from an earlier day, forgotten until now",
         role("appoint_administrator", "sari", at(12), "budi", valid=at(11)), []),
    ]),
    ("A permission to import is not a way to the roles or the logins", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2),
        ("Dewi imports a person", direct("dewi", at(3), fact("joko", "type", a("Person")),
                                         fact("joko", "person_name", text("Joko"))), []),
        ("Dewi writes herself among the administrators",
         direct("dewi", at(4), fact("nusantara", "administrators", to("dewi"))), [ROLES]),
        ("Dewi writes Joko among the members",
         direct("dewi", at(4), fact("nusantara", "members", to("joko"))), [ROLES]),
        ("Dewi writes herself in, dated before the founding",
         direct("dewi", at(4), fact("nusantara", "type", a("Organisation"), valid="2020-01-01"),
                fact("nusantara", "name", text("Nusantara"), valid="2020-01-01"),
                fact("nusantara", "time_zone", text("+07:00"), valid="2020-01-01"),
                fact("dewi", "type", a("Person"), valid="2020-01-01"),
                fact("dewi", "person_name", text("Dewi"), valid="2020-01-01"),
                fact("nusantara", "administrators", to("dewi"), valid="2020-01-01"),
                fact("nusantara", "members", to("dewi"), valid="2020-01-01")),
         [ROLES]),
        ("Dewi changes the time zone", direct("dewi", at(4), {
            "entity": "nusantara", "property": "time_zone", "value": text("+08:00"),
            "kind": "replacement", "target": "nusantara.time_zone"}), [ROLES]),
        ("Dewi changes the language", direct("dewi", at(4), fact("nusantara", "language", text("en"))),
         ["who_changes_settings"]),
        ("Dewi records a passkey of her own for Sari", direct(
            "dewi", at(4), fact("key_false", "type", a("Passkey")), fact("key_false", "holder", to("sari")),
            fact("key_false", "handle", text("h-dewi"))), [OWN + "passkey"]),
        ("Dewi records an invitation for Sari", direct(
            "dewi", at(4), fact("inv_false", "type", a("Invitation")), fact("inv_false", "invited", to("sari"))),
         [OWN + "invitation"]),
        ("Dewi marks a client of hers the organisation's own", direct(
            "dewi", at(4), fact("app", "type", a("Client")), fact("app", "name", text("App")),
            fact("app", "identifier", text("https://app.example")), fact("app", "client_kind", {"choice": "own_application"})),
         [OWN + "client"]),
        ("Dewi founds a second organisation", direct(
            "dewi", at(4), fact("evil", "type", a("Organisation")), fact("evil", "name", text("Evil")),
            fact("evil", "time_zone", text("+07:00")), fact("evil", "administrators", to("dewi")),
            fact("evil", "members", to("dewi"))),
         [OWN + "organisation", "one_organisation", "one_administrator"]),
        ("Dewi ends the organisation itself", direct("dewi", at(4), {
            "entity": "nusantara", "property": "type", "kind": "ending", "target": "nusantara.type"}), ["one_organisation"]),
        ("Dewi ends the organisation, the system, and founds her own in one action", direct(
            "dewi", at(4), {"entity": "nusantara", "property": "type", "kind": "ending", "target": "nusantara.type"},
            {"entity": "the_system", "property": "type", "kind": "ending", "target": "the_system.type"},
            fact("evil", "type", a("Organisation")), fact("evil", "name", text("Evil")),
            fact("evil", "time_zone", text("+07:00")), fact("evil", "administrators", to("dewi")),
            fact("evil", "members", to("dewi"))),
         [OWN + "organisation", "one_administrator"]),
    ]),
    # What the rules cannot refuse, and a fence of the write gate must (F-18):
    # these two are accepted here. The type of the passkey is ended too: one
    # that is no passkey any more is not there for `one_administrator` (F-55).
    ("NOT CLOSED BY THE RULES: the organisation's type ended, then founded again", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2),
        ("Dewi ends the types of the organisation, the system, and Sari's passkey from 2030", direct(
            "dewi", at(4), *[{"entity": e, "property": "type", "kind": "ending", "target": f"{e}.type",
                              "valid": "2030-01-01"} for e in ("nusantara", "the_system", "key_sari")]), []),
        ("Dewi founds her own from that day", call(
            "found", "dewi", at(5), valid="2030-01-01",
            organisation=("second", {"name": text("X"), "time_zone": text("+07:00")}),
            founder=("dewi_two", {"founder_name": text("Dewi")}), invitation="inv_two", system="sys_two",
            shell=("shell_two", {"shell": text("x")})), []),
    ]),
    ("Founding is done once", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Rina founds it again", call(
            "found", "rina", at(3), organisation=("second", {"name": text("X"), "time_zone": text("+07:00")}),
            founder=("rina_two", {"founder_name": text("Rina")}), invitation="inv_two", system="sys_two",
            shell=("shell_two", {"shell": text("x")})),
         ["founded_once", "one_organisation", "one_administrator", OWN + "organisation"]),
    ]),
    ("A module of another owner is not a way either", WITH_THE_SHOP, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Rina greets herself, and the module makes her an administrator",
         role("greet", "rina", at(3), "rina"), [ROLES]),
        ("Sari greets Rina: an administrator did it", role("greet", "sari", at(3), "rina"), []),
    ]),
    ("An agent does what its person may, no more", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari allows Claude", CLAUDE, []),
        ("Claude records Budi alone", call("record_person", "claude", at(4, 10), under="chat",
                                           person=("budi", {"name": text("Budi")})), ["who_records_people"]),
        ("Claude records Budi, approved by Rina", call(
            "record_person", "claude", at(4, 10), approver="rina", under="chat",
            person=("budi", {"name": text("Budi")})), ["who_records_people"]),
        ("Claude records Budi, approved by Sari", call(
            "record_person", "claude", at(4, 10), approver="sari", under="chat",
            person=("budi", {"name": text("Budi"), "email": text("budi@nusantra.id")})), []),
        ("Claude proposes to repair his e-mail", call(
            "propose", "claude", at(4, 11), under="chat", task="chat", proposal=("repair", {"approver": to("sari")})), []),
        ("The repair said done before it is approved", direct(
            "claude", at(4, 11), fact("repair", "carried_out", {"yes_no": True})), [OWN + "proposal"]),
        ("Rina approves in Sari's place", call("approve", "rina", at(4, 12), proposal="repair", approval=(
            "yes_rina", {"confirmation": text("sha256:1")})), ["approved_by_its_approver"]),
        ("Sari approves", call("approve", "sari", at(4, 12), proposal="repair", approval=(
            "yes", {"confirmation": text("sha256:1")})), []),
        ("Sari approves again", call("approve", "sari", at(4, 12), proposal="repair", approval=(
            "yes_two", {"confirmation": text("sha256:1")})), ["approved_once"]),
        ("The repair is recorded, the proposal carried out", REPAIR, []),
        ("The repair is recorded twice", {**REPAIR, "recorded": at(4, 14)}, ["FACT-14"]),
        ("Sari names another approver after the fact", {
            "kind": "correct_value", "actor": "sari", "recorded": at(4, 14), "facts": [
                {"entity": "repair", "property": "approver", "value": to("rina"), "valid": at(4, 11),
                 "kind": "correction", "target": "repair.approver"}]},
         [OWN + "proposal"]),
    ]),
    ("A former administrator who may add facts directly has no way back", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("budi", 2),
        ("Sari appoints Budi", role("appoint_administrator", "sari", at(3), "budi"), []),
        ("Sari removes Budi", role("remove_administrator", "sari", at(10), "budi"), []),
        ("Budi retracts his appointment and states it again, the same day, with no end", {
            "actor": "budi", "recorded": at(12), "reason": "typing mistake", "facts": [
                {"entity": "nusantara", "property": "administrators", "kind": "retraction", "valid": at(3),
                 "target": "nusantara.administrators=budi"},
                fact("nusantara", "administrators", to("budi"), valid=at(3))]}, [ROLES]),
        ("Budi retracts the end of his appointment", {
            "actor": "budi", "recorded": at(12), "reason": "typing mistake", "facts": [
                {"entity": "nusantara", "property": "administrators", "kind": "retraction", "valid": at(10),
                 "target": "nusantara.administrators"}]}, [ROLES]),
    ]),
    ("A handover planned ahead: a right holds until its end, and not before its start", ALONE, [
        FOUNDED, passkey("sari", 1), *member("budi", 2),
        ("Sari invites Budi", call("invite", "sari", at(3), invitation=("invitation_budi", {"person": to("budi")})), []),
        passkey("budi", 3),
        ("On the 20th Sari appoints Budi from the 25th",
         role("appoint_administrator", "sari", at(20), "budi", valid=at(25, 0)), []),
        ("and ends her own role that day",
         role("remove_administrator", "sari", at(20, 10), "sari", valid=at(25, 0)), []),
        ("On the 21st Sari still records a person",
         call("record_person", "sari", at(21), person=("joko", {"name": text("Joko")})), []),
        ("On the 21st Budi may not yet",
         call("record_person", "budi", at(21), person=("wati", {"name": text("Wati")})), ["who_records_people"]),
        ("nor by dating it the 26th",
         call("record_person", "budi", at(21), valid=at(26), person=("wati", {"name": text("Wati")})),
         ["who_records_people"]),
        ("On the 26th Budi does", call("record_person", "budi", at(26), person=("wati", {"name": text("Wati")})), []),
        ("On the 26th Sari may not",
         call("record_person", "sari", at(26), person=("agus", {"name": text("Agus")})), ["who_records_people"]),
        ("nor by dating it the 21st",
         call("record_person", "sari", at(26), valid=at(21), person=("agus", {"name": text("Agus")})),
         ["who_records_people"]),
        ("Budi makes Joko a member from the 22nd, before he was one who may",
         role("add_member", "budi", at(26), "joko", valid=at(22)), []),
    ]),
    ("Changing a person's details, by whatever path", WITH_THE_MAIL, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2), *member("rina", 2),
        ("Rina changes her own e-mail", call("change_person", "rina", at(3), person=("rina", {
            "email": text("rina@nusantara.id")})), []),
        ("Rina changes Sari's", call("change_person", "rina", at(3), person=("sari", {
            "email": text("x@evil.example")})), ["who_changes_a_person"]),
        ("Rina changes Sari's through another module", call("set_mail", "rina", at(3), person=("sari", {
            "email": text("x@evil.example")})), ["who_changes_a_person"]),
        ("Dewi, who may import, states Sari's e-mail directly",
         direct("dewi", at(4), fact("sari", "email", text("x@evil.example"))), ["who_changes_a_person"]),
        ("Dewi states it dated before Sari was there", direct(
            "dewi", at(4), fact("sari", "type", a("Person"), valid="2020-01-01"),
            fact("sari", "email", text("x@evil.example"), valid="2020-01-01")), ["who_changes_a_person"]),
        ("Dewi imports a new person with an e-mail", direct(
            "dewi", at(4), fact("joko", "type", a("Person")), fact("joko", "person_name", text("Joko")),
            fact("joko", "email", text("joko@example.com"))), []),
        ("Dewi changes Joko's e-mail, once he is there", direct("dewi", at(5), {
            "entity": "joko", "property": "email", "value": text("j@example.com"),
            "kind": "replacement", "target": "joko.email"}), ["who_changes_a_person"]),
        ("Rina puts a new customer in through another module",
         call("register_customer", "rina", at(5), person=("wati", {"name": text("Wati")})), []),
        ("Sari changes Joko's e-mail", call("change_person", "sari", at(6), person=("joko", {
            "email": text("j@example.com")})), []),
        ("Sari states an e-mail of her own", call("change_person", "sari", at(7), person=("sari", {
            "email": text("sari@nusantara.id")})), []),
        ("Rina guesses it, rightly", call("change_person", "rina", at(8), person=("sari", {
            "email": text("sari@nusantara.id")})), ["who_changes_a_person"]),
        ("Rina guesses it through another module", call("set_mail", "rina", at(8), person=("sari", {
            "email": text("sari@nusantara.id")})), ["who_changes_a_person"]),
        ("Rina states Sari's name again", call("change_person", "rina", at(8), person=("sari", {
            "name": text("Sari")})), ["who_changes_a_person"]),
        ("Rina records an outside system through another module",
         call("connect", "rina", at(6), system=("bank", {"name": text("Bank")})), [OWN + "outsidesystem"]),
    ]),
    ("The right to add facts directly ends with the membership", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2),
        ("Sari ends Dewi's membership, the right still given",
         role("end_membership", "sari", at(4), "dewi"), ["direct_writers_are_members"]),
        ("Sari ends the right", role("end_direct_writing", "sari", at(4), "dewi"), []),
        ("then the membership", role("end_membership", "sari", at(5), "dewi"), []),
        ("Sari gives the right to Dewi, no longer a member",
         role("allow_direct_writing", "sari", at(6), "dewi"), ["direct_writers_are_members"]),
    ]),
    ("An approval given after the date of what it approves", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari allows Claude", CLAUDE, []),
        ("Claude proposes to record Budi, the proposal of ten o'clock", call(
            "propose", "claude", at(4, 10), under="chat", task="chat", proposal=("new_budi", {"approver": to("sari")})), []),
        ("It is recorded before it is approved", {
            "kind": "record_person", "actor": "claude", "approver": "sari", "task": "chat", "recorded": at(4, 11),
            "facts": [fact("budi", "type", a("Person"), valid=at(4, 10)),
                      fact("budi", "person_name", text("Budi"), valid=at(4, 10)),
                      fact("new_budi", "carried_out", {"yes_no": True})]}, [OWN + "proposal"]),
        ("Sari approves at noon", call("approve", "sari", at(4, 12), proposal="new_budi", approval=(
            "yes", {"confirmation": text("sha256:1")})), []),
        ("It is recorded as proposed, valid from ten", {
            "kind": "record_person", "actor": "claude", "approver": "sari", "task": "chat", "recorded": at(4, 13),
            "facts": [fact("budi", "type", a("Person"), valid=at(4, 10)),
                      fact("budi", "person_name", text("Budi"), valid=at(4, 10)),
                      fact("new_budi", "carried_out", {"yes_no": True})]}, []),
    ]),
    ("An approver may leave; one who left approves nothing", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari allows Claude", CLAUDE, []),
        ("Claude proposes to Rina", call("propose", "claude", at(4, 10), under="chat", task="chat",
                                         proposal=("one", {"approver": to("rina")})), []),
        ("and again", call("propose", "claude", at(4, 10), under="chat", task="chat",
                           proposal=("two", {"approver": to("rina")})), []),
        ("Rina approves the first", call("approve", "rina", at(4, 12), proposal="one", approval=(
            "yes_one", {"confirmation": text("sha256:1")})), []),
        ("Rina's membership ends", role("end_membership", "sari", at(5), "rina"), []),
        ("Rina approves the second", call("approve", "rina", at(6), proposal="two", approval=(
            "yes_two", {"confirmation": text("sha256:1")})), ["approved_by_its_approver"]),
        ("dated the day before she left", call("approve", "rina", at(6), valid=at(4, 12), proposal="two", approval=(
            "yes_two", {"confirmation": text("sha256:1")})), ["approved_by_its_approver"]),
        ("Claude proposes to Rina, who left", call(
            "propose", "claude", at(6), under="chat", task="chat", proposal=("three", {"approver": to("rina")})),
         ["approver_is_a_member"]),
    ]),
    ("A client, its agent, and a task", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari allows Claude", CLAUDE, []),
        ("Rina allows Claude too: the same client and agent", call(
            "allow_client", "rina", at(5), client="claude_app", agent="claude",
            task=("chat_rina", {"lives_until": {"instant": at(5, 17)}})), []),
        ("Rina moves Claude to a client of hers", allow(
            "rina", at(5, 10), "evil_app", "https://evil.example", "claude", until=at(5, 17), agent_new=False),
         ["agent_of_one_client"]),
        ("Rina gives the client a second agent", allow(
            "rina", at(5), "claude_app", None, "claude_two", until=at(5, 17)), ["agent_of_one_client"]),
        ("Rina records the client a second time", allow(
            "rina", at(5), "claude_again", "https://claude.example", "claude_two", until=at(5, 17)),
         ["client_known_once"]),
        ("Rina allows Claude for 30 days and a second", call(
            "allow_client", "rina", at(5, 10), client="claude_app", agent="claude",
            task=("long", {"lives_until": {"instant": "2027-01-04T10:00:01+07:00"}})), ["allow_for_oneself"]),
        ("by dating the start later", call(
            "allow_client", "rina", at(5), valid=at(20), client="claude_app", agent="claude",
            task=("long", {"lives_until": {"instant": "2027-01-05T10:00:00+07:00"}})), ["allow_for_oneself"]),
        ("for 30 days exactly", call(
            "allow_client", "rina", at(5, 10), client="claude_app", agent="claude",
            task=("month", {"lives_until": {"instant": "2027-01-04T10:00:00+07:00"}})), []),
        ("Claude, in Rina's task, says its proposal is of Sari's", call(
            "propose", "claude", at(5, 11), under="month", task="chat", proposal=("mixed", {"approver": to("sari")})),
         ["proposed_in_its_task"]),
    ]),
    ("Who sees what", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2), *member("rina", 2),
        ("Dewi imports a customer, Joko", direct("dewi", at(3), fact("joko", "type", a("Person")),
                                                 fact("joko", "person_name", text("Joko"))), []),
        ("Sari allows Claude", CLAUDE, []),
        ("Claude proposes to Sari", call("propose", "claude", at(4, 10), under="chat", task="chat",
                                         proposal=("one", {"approver": to("sari")})), []),
        ("Rina sees of Sari", sees("rina", "sari", at(5)), ["there", "person_name"]),
        ("Rina sees of herself", sees("rina", "rina", at(5)), DETAILS),
        ("Sari sees of Rina", sees("sari", "rina", at(5)), DETAILS),
        ("Sari sees of Joko", sees("sari", "joko", at(5)), DETAILS),
        ("Rina sees of Joko, a customer's contact", sees("rina", "joko", at(5)), []),
        ("Joko sees of Sari", sees("joko", "sari", at(5)), []),
        ("Joko sees of himself", sees("joko", "joko", at(5)), DETAILS),
        ("Rina sees of the organisation", sees("rina", "nusantara", at(5)), THE_ORGANISATION),
        ("Sari sees of the organisation", sees("sari", "nusantara", at(5)), [*THE_ORGANISATION, "direct_writers"]),
        ("Joko sees of the organisation", sees("joko", "nusantara", at(5)), []),
        ("Sari sees of her passkey", sees("sari", "key_sari", at(5)), ["there", "holder", "revoked"]),
        ("Rina sees of Sari's passkey", sees("rina", "key_sari", at(5)), []),
        ("Rina sees of Sari's invitation", sees("rina", "invitation_sari", at(5)), []),
        ("Rina sees of Sari's task", sees("rina", "chat", at(5)), []),
        ("Sari sees of her task", sees("sari", "chat", at(5)),
         ["there", "agent", "for_person", "workflow", "lives_until"]),
        ("Rina sees of Claude", sees("rina", "claude", at(5)), ["there", "name", "client"]),
        ("Rina sees of the proposal to Sari", sees("rina", "one", at(5)), []),
        ("Sari sees of it", sees("sari", "one", at(5)), ["there", "approver", "task", "carried_out", "status"]),
    ]),
    # Said to have been something else before (F-27): the change rules refuse
    # one who may not change it, whatever the date (F-56); an administrator is
    # accepted here, and refused by a fence of the write gate alone.
    ("NOT CLOSED BY THE RULES: something else before it was what it is", WITH_THE_CLUB, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2),
        ("Dewi says Sari was a club in 2020, with an e-mail", direct(
            "dewi", at(4), fact("sari", "type", a("Club"), valid="2020-01-01"),
            fact("sari", "email", text("x@evil.example"), valid="2020-01-01")), ["who_changes_a_person"]),
        ("Dewi says the organisation was one, a friend of hers its member and administrator", direct(
            "dewi", at(4), fact("nusantara", "type", a("Club"), valid="2020-01-01"),
            fact("eko", "type", a("Person"), valid="2020-01-01"),
            fact("nusantara", "members", to("eko"), valid="2020-01-01"),
            fact("nusantara", "administrators", to("eko"), valid="2020-01-01")), [ROLES]),
        ("and the friend records a person", call(
            "record_person", "eko", at(5), person=("joko", {"name": text("Joko")})), ["who_records_people"]),
        # An administrator, who may change both, is held by the fence alone.
        ("Sari lets herself add facts directly", role("allow_direct_writing", "sari", at(6), "sari"), []),
        ("Sari says she was a club in 2019, with an e-mail", direct(
            "sari", at(6, 12), fact("sari", "type", a("Club"), valid="2019-01-01"),
            fact("sari", "email", text("old@nusantara.id"), valid="2019-01-01")), []),
    ]),
    ("A club has members and an e-mail of its own, which the rules of the base modules say nothing of", WITH_THE_CLUB, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2), *member("rina", 2),
        ("Rina founds a club", call("found_club", "rina", at(3), club=("sport", {"email": text("a@club.example")})), []),
        ("She changes its e-mail", call("write_club_mail", "rina", at(4), club=("sport", {
            "email": text("b@club.example")})), []),
        ("She enrols", call("enrol", "rina", at(4), club="sport", person="rina"), []),
        ("Dewi imports a club with its administrator", direct(
            "dewi", at(5), fact("chess", "type", a("Club")), fact("chess", "administrators", to("rina")),
            fact("chess", "email", text("c@club.example")), fact("chess", "time_zone", text("+08:00"))), []),
        ("Rina gives her club a time zone of its own", call("set_club_zone", "rina", at(6), club=("sport", {
            "zone": text("+09:00")})), []),
        # A setting of the organisation has one way to change: "change a
        # setting" (C2, settings, point 5).
        ("Rina sets the club fee by the club's own kind", call("set_club_fee", "rina", at(6), organisation=(
            "nusantara", {"fee": text("10")})), ["who_changes_settings"]),
        ("Dewi states the club fee directly", direct("dewi", at(6), fact("nusantara", "club_fee", text("20"))),
         ["who_changes_settings"]),
    ]),
    ("A module guards its own values, and may guard those of another more closely, never less", WITH_THE_CLINIC, [
        FOUNDED, passkey("sari", 1), *member("rina", 2), *importer("dewi", 2),
        ("Rina states her allergy", call("state_allergy", "rina", at(3), person=("rina", {"allergy": text("nuts")})), []),
        ("Dewi guesses it wrong", call("state_allergy", "dewi", at(4), person=("rina", {"allergy": text("milk")})),
         ["who_states_an_allergy"]),
        ("Dewi guesses it right", call("state_allergy", "dewi", at(4), person=("rina", {"allergy": text("nuts")})),
         ["who_states_an_allergy"]),
        ("Dewi states it directly", direct("dewi", at(4), fact("rina", "allergy", text("nuts"))),
         ["who_states_an_allergy"]),
        ("Sari, an administrator, may not either", call("state_allergy", "sari", at(4), person=("rina", {
            "allergy": text("milk")})), ["who_states_an_allergy"]),
        ("Sari changes Rina's e-mail: the base modules let her, the clinic does not", call(
            "change_person", "sari", at(5), person=("rina", {"email": text("r@nusantara.id")})), ["email_by_its_owner"]),
        ("Dewi changes it: neither lets her", call(
            "change_person", "dewi", at(5), person=("rina", {"email": text("r@nusantara.id")})),
         ["email_by_its_owner", "who_changes_a_person"]),
        ("Rina changes it herself", call(
            "change_person", "rina", at(5), person=("rina", {"email": text("r@nusantara.id")})), []),
        ("Sari changes her name, which the clinic does not guard", call(
            "change_person", "sari", at(6), person=("rina", {"name": text("Rina S.")})), []),
        ("Dewi records a new person with an allergy: there is nobody yet to ask of", direct(
            "dewi", at(6), fact("eka", "type", a("Person")), fact("eka", "person_name", text("Eka")),
            fact("eka", "allergy", text("milk"))), []),
    ]),
    ("Erasing a person's details", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2), *member("rina", 2),
        ("Rina gives her e-mail", call("change_person", "rina", at(3), person=("rina", {
            "email": text("rina@nusantara.id")})), []),
        ("Dewi erases it", erase("dewi", at(4), "rina", "email"), ["who_changes_a_person"]),
        ("Rina erases it", erase("rina", at(4), "rina", "email"), []),
        ("Sari erases her name", erase("sari", at(5), "rina", "person_name"), []),
        ("Dewi gives her another e-mail", direct("dewi", at(6), {
            "entity": "rina", "property": "email", "value": text("x@evil.example"),
            "kind": "replacement", "target": "rina.email!"}), ["who_changes_a_person"]),
        ("Sari sets her language", call("change_person", "sari", at(6), person=("rina", {
            "own_language": text("en")})), []),
    ]),
    ("Once only, whatever the date", ALONE, [
        FOUNDED, passkey("sari", 1), *member("rina", 2), *member("tono", 2),
        ("Sari invites Rina", call("invite", "sari", at(4), invitation=("invitation_rina", {"person": to("rina")})), []),
        ("Rina uses it at noon", call("register_passkey", "rina", at(4, 12), invitation="invitation_rina",
                                      passkey=("key_rina", {"handle": text("h-rina")})), []),
        ("It is used again, dated an hour before", call(
            "register_passkey", "rina", at(5), valid=at(4, 11), invitation="invitation_rina",
            passkey=("key_two", {"handle": text("h-two")})), ["invitation_used_once"]),
        ("Rina registers a second passkey, with her first", call(
            "register_passkey", "rina", at(5), passkey=("key_two", {"handle": text("h-two")})), []),
        ("Rina allows the shell, with an agent", allow("rina", at(5), "the_shell", None, "one", until=at(5, 17)), []),
        ("Tono allows it dated the day before, with another", {
            **allow("tono", at(5, 10), "the_shell", None, "two", until=at(5, 17)), "valid": at(4)},
         ["agent_of_one_client"]),
        ("Sari allows Claude", {**copy.deepcopy(CLAUDE), "recorded": at(4, 14)}, []),
        ("Claude proposes", call("propose", "claude", at(4, 15), under="chat", task="chat",
                                 proposal=("one", {"approver": to("sari")})), []),
        ("Sari approves", call("approve", "sari", at(4, 15), proposal="one", approval=(
            "yes", {"confirmation": text("sha256:1")})), []),
        ("It is carried out, dated the first of January", {
            "kind": "record_person", "actor": "claude", "approver": "sari", "task": "chat", "recorded": at(4, 16),
            "facts": [fact("budi", "type", a("Person"), valid="2027-01-01"),
                      fact("budi", "person_name", text("Budi"), valid="2027-01-01"),
                      fact("one", "carried_out", {"yes_no": True}, valid="2027-01-01")]}, []),
        ("and once more, dated now", {
            "kind": "record_person", "actor": "claude", "approver": "sari", "task": "chat", "recorded": at(4, 16),
            "facts": [fact("eko", "type", a("Person")), fact("eko", "person_name", text("Eko")),
                      fact("one", "carried_out", {"yes_no": True})]}, [OWN + "proposal"]),
    ]),
    ("A planned appointment withdrawn", WITH_THE_SHOP, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2), *member("budi", 2),
        ("Sari invites Budi", call("invite", "sari", at(3), invitation=("invitation_budi", {"person": to("budi")})), []),
        passkey("budi", 3),
        ("On the 20th Sari appoints Budi from the 25th",
         role("appoint_administrator", "sari", at(20), "budi", valid=at(25, 0)), []),
        ("Budi withdraws it himself", role(
            "withdraw_appointment", "budi", at(21), "budi", valid=at(25, 0), reason="no time"), [ROLES]),
        ("Sari's Claude withdraws it, Dewi approving", role(
            "withdraw_appointment", "the_system", at(21), "budi", valid=at(25, 0), approver="dewi", reason="no time"),
         [ROLES]),
        ("Dewi retracts it directly", {"actor": "dewi", "recorded": at(21), "reason": "no time", "facts": [
            {"entity": "nusantara", "property": "administrators", "kind": "retraction", "valid": at(25, 0),
             "target": "nusantara.administrators=budi"}]}, [ROLES]),
        ("Sari appoints him from today too", role("appoint_administrator", "sari", at(21), "budi"),
         ["role_given_once"]),
        ("Sari greets him, and the module makes him an administrator from today", role("greet", "sari", at(21), "budi"),
         ["role_given_once"]),
        ("Sari withdraws the planned one", role(
            "withdraw_appointment", "sari", at(21, 10), "budi", valid=at(25, 0), reason="sooner"), []),
        ("and appoints him from today", role("appoint_administrator", "sari", at(21, 11), "budi"), []),
        ("On the 22nd she withdraws what has begun", role(
            "withdraw_appointment", "sari", at(22), "budi", reason="a mistake"), ["withdrawn_before_it_begins"]),
        ("or by naming a later day", role(
            "withdraw_appointment", "sari", at(22), "budi", valid=at(25, 0), reason="a mistake"),
         ["withdrawn_before_it_begins"]),
        ("She removes him", role("remove_administrator", "sari", at(22), "budi"), []),
        ("On the 26th he may not", call("record_person", "budi", at(26), person=("wati", {"name": text("Wati")})),
         ["who_records_people"]),
    ]),
    ("A pause, and a planned end taken back", ALONE, [
        FOUNDED, passkey("sari", 1), *member("budi", 2),
        ("Sari appoints Budi", role("appoint_administrator", "sari", at(4), "budi"), []),
        ("Away from the 10th: she ends it", role("remove_administrator", "sari", at(5), "budi", valid=at(10)), []),
        ("and appoints him again from the 25th", role("appoint_administrator", "sari", at(5), "budi", valid=at(25)), []),
        ("On the 6th she removes him, with the later one standing", role(
            "remove_administrator", "sari", at(6), "budi"), ["no_role_planned_after_its_end"]),
        ("She withdraws the later one", role(
            "withdraw_appointment", "sari", at(6), "budi", valid=at(25), reason="he leaves"), []),
        ("and now removes him", role("remove_administrator", "sari", at(6, 10), "budi"), []),
        ("She appoints him anew, to end on the 20th", role("appoint_administrator", "sari", at(7), "budi"), []),
        ("the end", role("remove_administrator", "sari", at(7, 10), "budi", valid=at(20)), []),
        ("The end is taken back: he goes on from the 20th", role(
            "appoint_administrator", "sari", at(8), "budi", valid=at(20)), []),
    ]),
    ("A planned membership, and a planned permission, withdrawn", ALONE, [
        FOUNDED, passkey("sari", 1),
        ("Sari records Nia", call("record_person", "sari", at(2), person=("nia", {"name": text("Nia")})), []),
        ("A member from the 25th", role("add_member", "sari", at(3), "nia", valid=at(25)), []),
        ("who may then add facts directly", role("allow_direct_writing", "sari", at(3), "nia", valid=at(25)), []),
        ("The membership withdrawn first", role(
            "withdraw_membership", "sari", at(4), "nia", valid=at(25), reason="she did not come"),
         ["direct_writers_are_members"]),
        ("the permission withdrawn", role(
            "withdraw_direct_writing", "sari", at(4), "nia", valid=at(25), reason="she did not come"), []),
        ("then the membership", role(
            "withdraw_membership", "sari", at(4, 10), "nia", valid=at(25), reason="she did not come"), []),
    ]),
    ("Boats are rented out by every member, and recorded by an administrator", WITH_THE_BOATS, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Rina records a boat", boat("camar", "rina", at(3)), ["who_records_boats"]),
        ("Sari records Camar", boat("camar", "sari", at(3)), []),
        ("and Pelikan", boat("pelikan", "sari", at(3)), []),
        ("Rina sees Camar", sees("rina", "camar", at(3, 10)), ["there", "boat_name", "seats", "berth", "boat_state"]),
        ("Rina rents Camar out, 5 to 7 January", rent("first", "camar", "rina", at(4), 5, 7), []),
        ("Sari sees the rental", sees("sari", "first", at(4, 10)), ["there", "boat", "first_day", "last_day", "returned"]),
        ("again, from its last day", rent("second", "camar", "sari", at(4), 7, 9), ["rented_once_a_day"]),
        ("to its first day", rent("second", "camar", "sari", at(4), 3, 5), ["rented_once_a_day"]),
        ("within it", rent("second", "camar", "sari", at(4), 6, 6), ["rented_once_a_day"]),
        ("around it", rent("second", "camar", "sari", at(4), 4, 8), ["rented_once_a_day"]),
        ("the day after it", rent("second", "camar", "sari", at(4), 8, 9), []),
        ("Pelikan, the same days", rent("third", "pelikan", "rina", at(4), 5, 7), []),
        ("to a day before the first", rent("fourth", "pelikan", "rina", at(4), 12, 11), ["days_in_order"]),
        ("Camar comes back early", call("record_return", "rina", at(5), rental="first"), []),
        ("Its days are free again", rent("fifth", "camar", "rina", at(5, 10), 6, 7), []),
    ]),
    ("A boat under repair is not rented out", WITH_THE_BOATS, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari records Camar", boat("camar", "sari", at(3)), []),
        ("Rina rents it out", rent("first", "camar", "rina", at(4), 5, 7), []),
        ("Rina marks it as under repair", state("camar", "rina", at(5), "under_repair"), ["boats_by_administrators"]),
        ("Sari does, while it is out", state("camar", "sari", at(5), "under_repair"), []),
        ("Rina rents it out for later", rent("second", "camar", "rina", at(6), 20, 21), ["not_while_under_repair"]),
        ("dated the day it was ready", rent("second", "camar", "rina", at(6), 20, 21, valid=at(4)),
         ["not_while_under_repair"]),
        ("It comes back all the same", call("record_return", "rina", at(7), rental="first"), []),
        ("Ready again", state("camar", "sari", at(8), "ready"), []),
        ("Rina rents it out", rent("second", "camar", "rina", at(8, 10), 20, 21), []),
    ]),
    ("An agent rents out as its person may, no more", WITH_THE_BOATS, [
        FOUNDED, passkey("sari", 1), *member("rina", 2),
        ("Sari records Camar", boat("camar", "sari", at(3)), []),
        ("Sari allows Claude", CLAUDE, []),
        ("Claude rents Camar out alone", rent("first", "camar", "claude", at(4, 10), 5, 7, under="chat"),
         ["who_rents_out"]),
        ("Claude rents it out, approved by Sari",
         rent("first", "camar", "claude", at(4, 10), 5, 7, approver="sari", under="chat"), []),
        ("Claude marks it as under repair, approved by Rina",
         state("camar", "claude", at(4, 11), "under_repair", approver="rina", under="chat"), ["boats_by_administrators"]),
        ("approved by Sari",
         state("camar", "claude", at(4, 11), "under_repair", approver="sari", under="chat"), []),
    ]),
]
