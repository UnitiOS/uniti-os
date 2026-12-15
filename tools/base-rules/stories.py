"""The stories `check.py` runs: a title, modules beside the base modules, and
steps — in words, the action, and the rules that refuse it (none: accepted)."""

from __future__ import annotations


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

ALONE: list[dict] = []
WITH_THE_SHOP = [SHOP]

ROLES = "who_changes_the_organisation"
OWN = "own_acts_only_"

CLAUDE = call("allow_client", "sari", at(4), client=("claude_app", {
    "client_name": text("Claude"), "identifier": text("https://claude.example")}),
    agent=("claude", {"agent_name": text("Claude at Nusantara")}),
    task=("chat", {"lives_until": {"instant": "2026-12-04T17:00:00+07:00"}}))
CLAUDE["entities"]["client"][0]["new"] = CLAUDE["entities"]["agent"][0]["new"] = True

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
         [ROLES, OWN + "organisation", "one_administrator"]),
        ("Dewi changes the time zone", direct("dewi", at(4), {
            "entity": "nusantara", "property": "time_zone", "value": text("+08:00"),
            "kind": "replacement", "target": "nusantara.time_zone"}), [ROLES, OWN + "organisation"]),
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
         [OWN + "client", "client_kind_by_administrators"]),
        ("Dewi founds a second organisation", direct(
            "dewi", at(4), fact("evil", "type", a("Organisation")), fact("evil", "name", text("Evil")),
            fact("evil", "time_zone", text("+07:00")), fact("evil", "administrators", to("dewi")),
            fact("evil", "members", to("dewi"))),
         [ROLES, OWN + "organisation", "one_organisation", "one_administrator"]),
        ("Dewi ends the organisation itself", direct("dewi", at(4), {
            "entity": "nusantara", "property": "type", "kind": "ending", "target": "nusantara.type"}), ["one_organisation"]),
        ("Dewi ends the organisation, the system, and founds her own in one action", direct(
            "dewi", at(4), {"entity": "nusantara", "property": "type", "kind": "ending", "target": "nusantara.type"},
            {"entity": "the_system", "property": "type", "kind": "ending", "target": "the_system.type"},
            fact("evil", "type", a("Organisation")), fact("evil", "name", text("Evil")),
            fact("evil", "time_zone", text("+07:00")), fact("evil", "administrators", to("dewi")),
            fact("evil", "members", to("dewi"))),
         [ROLES, OWN + "organisation", "one_administrator"]),
    ]),
    # What the rules cannot refuse, and a fence of the write gate must (F-18):
    # these two are accepted here.
    ("NOT CLOSED BY THE RULES: the organisation's type ended, then founded again", ALONE, [
        FOUNDED, passkey("sari", 1), *importer("dewi", 2),
        ("Dewi ends the types of the organisation and the system from 2030", direct(
            "dewi", at(4), *[{"entity": e, "property": "type", "kind": "ending", "target": f"{e}.type",
                              "valid": "2030-01-01"} for e in ("nusantara", "the_system")]), []),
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
         ["founded_once", "one_organisation", ROLES, OWN + "organisation",
          "client_kind_by_administrators"]),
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
]
