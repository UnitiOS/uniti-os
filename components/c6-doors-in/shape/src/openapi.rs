//! **The doors over HTTP, as an OpenAPI document** (D-195): for one reader,
//! made from the same list of tools that MCP is told, with the same names,
//! words, and schemas, so that the two never drift apart.
//!
//! *Not yet:* the acts a person confirms on the system's own pages, whose
//! door gives a link. And an agent by a token for the organisation's address
//! (F-85, 1), with its task: it comes at `/mcp` alone.

use shared::json::Json;

use crate::envelope::schemas;
use crate::mcp::Tool;
use crate::tools::Tools;

/// The version of JSON Schema that OpenAPI 3.1 takes is the one MCP does.
const VERSION: &str = "3.1.0";

const ABOUT: &str = "What this organisation knows, as far as you may read it: this document is \
                     made for whoever asks for it, and lists nothing that is closed to them. Every \
                     value is written as text, so that no digit of a number is lost. A property is \
                     never left empty in silence: it has `values`, is `empty`, or carries a \
                     `signal` that says why. What is not there and what is closed to you are \
                     answered alike. An action is recorded only where its `outcome` says so: \
                     rejected, it is answered 200 too, with every reason.";

fn object(parts: Vec<(&str, Json)>) -> Json {
    Json::Object(parts.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn text(of: &str) -> Json {
    Json::Text(of.into())
}

fn list(of: &[&str]) -> Json {
    Json::List(of.iter().map(|s| text(s)).collect())
}

fn part(of: &str) -> Json {
    object(vec![("$ref", text(&format!("#/components/schemas/{of}")))])
}

fn array(of: Json) -> Json {
    object(vec![("type", text("array")), ("items", of)])
}

fn said(why: &str) -> Json {
    object(vec![("type", text("string")), ("description", text(why))])
}

fn truth(why: &str) -> Json {
    object(vec![("type", text("boolean")), ("description", text(why))])
}

/// An answer, or a part of one. It says what is there and never that nothing
/// more is: an answer may grow (D-234).
fn shape(parts: Vec<(&str, Json)>, required: &[&str]) -> Json {
    object(vec![
        ("type", text("object")),
        ("properties", object(parts)),
        ("required", list(required)),
    ])
}

/// What stands in an answer.
fn parts() -> Vec<(&'static str, Json)> {
    let words = || shape(vec![("text", said("For a person to read."))], &["text"]);
    let id = || {
        object(vec![
            ("type", text("string")),
            ("format", text("uuid")),
            ("description", text("The identifier of an entity.")),
        ])
    };
    let again = "Whether to try again: `as_is`, `after_change`, `person_needed`, or `never`.";
    let page = || {
        vec![
            ("entities", array(part("Entity"))),
            ("more", truth("Whether there are more than these.")),
            ("after", id()),
            ("signal", part("Signal")),
        ]
    };
    let head = |mut more: Vec<(&'static str, Json)>, required: &[&str]| {
        let mut parts = vec![("times", part("Times")), ("scope", words())];
        parts.append(&mut more);
        let required = [&["times", "scope"], required].concat();
        shape(parts, &required)
    };
    let of_one = {
        let mut parts = vec![("property", said("Its address."))];
        parts.extend(page());
        shape(parts, &["property", "entities", "more"])
    };
    let values = "Each an object of one kind, as an action is given it: `text`, `number` with its \
                  `unit`, `yes_no`, `date`, `instant`, `choice`, or `entity`; or a `signal`, for \
                  one that is closed.";
    let values = object(vec![
        ("type", text("array")),
        ("items", object(vec![("type", text("object"))])),
        ("description", text(values)),
    ]);
    vec![
        (
            "Times",
            shape(
                vec![
                    ("valid", said("What is told holds at this time.")),
                    ("known", said("As it was known at this time.")),
                    ("now", truth("Whether both are the time it was asked.")),
                ],
                &["valid", "known", "now"],
            ),
        ),
        (
            "Signal",
            shape(
                vec![
                    ("code", said("Why there is no value, in one word.")),
                    ("again", said(again)),
                    ("reason", said("Why it cannot be computed.")),
                    ("request", said("The number of this request, of a fault.")),
                    ("text", words()),
                ],
                &["code", "again", "text"],
            ),
        ),
        (
            "Property",
            object(vec![
                ("type", text("object")),
                (
                    "oneOf",
                    Json::List(vec![
                        shape(vec![("values", values)], &["values"]),
                        shape(vec![("empty", truth("There is none."))], &["empty"]),
                        shape(vec![("signal", part("Signal"))], &["signal"]),
                    ]),
                ),
            ]),
        ),
        (
            "Entity",
            shape(
                vec![
                    ("id", id()),
                    (
                        "concepts",
                        array(said("The address of a concept it is of.")),
                    ),
                    (
                        "properties",
                        object(vec![
                            ("type", text("object")),
                            ("additionalProperties", part("Property")),
                            ("description", text("By the address of each.")),
                        ]),
                    ),
                    (
                        "claims",
                        shape(
                            vec![
                                ("property", said("The property that holds the name.")),
                                ("from", said("Where it comes from.")),
                                ("signal", part("Signal")),
                                ("text", said("That the name is only what it calls itself.")),
                            ],
                            &["property", "text"],
                        ),
                    ),
                ],
                &["id", "concepts", "properties"],
            ),
        ),
        ("One", head(vec![("entity", part("Entity"))], &["entity"])),
        ("List", head(page(), &["entities", "more"])),
        (
            "Referring",
            head(
                vec![("entity", id()), ("by", array(of_one))],
                &["entity", "by"],
            ),
        ),
        ("Outcome", outcome(said(again), id())),
        (
            "Refusal",
            shape(
                vec![
                    ("outcome", said("`refused`, `closed`, or `fault`.")),
                    ("code", said("Why, in one word.")),
                    ("again", said(again)),
                    ("wait", said("After so many seconds, written as text.")),
                    ("message", words()),
                    ("request", said("The number of this request, of a fault.")),
                ],
                &["outcome", "code", "again", "message"],
            ),
        ),
    ]
}

/// The write gate's answer to a writer (D-98).
fn outcome(again: Json, id: Json) -> Json {
    let new = shape(
        vec![("entity", said("What the action calls it.")), ("id", id)],
        &["entity", "id"],
    );
    let of = "`recorded`; `rejected`, and nothing is recorded; or `first_result`, where it was \
              recorded before under this request key.";
    let any = |why: &str| {
        let one = object(vec![("type", text("object"))]);
        object(vec![
            ("type", text("array")),
            ("items", one),
            ("description", text(why)),
        ])
    };
    shape(
        vec![
            ("outcome", said(of)),
            ("action", said("The identifier of the action.")),
            ("position", said("Its place in the order, written as text.")),
            ("recorded", said("When it was recorded.")),
            ("new", array(new)),
            ("reasons", any("Every reason it was rejected.")),
            ("warnings", any("What is worth knowing beside.")),
            ("again", again),
            (
                "first",
                truth("It was rejected before, under this request key."),
            ),
        ],
        &["outcome"],
    )
}

fn answer(why: &str, of: &str) -> Json {
    let schema = object(vec![("schema", part(of))]);
    object(vec![
        ("description", text(why)),
        ("content", object(vec![("application/json", schema)])),
    ])
}

fn door(of: &Tool, answers: &str) -> Json {
    let asks = object(vec![("schema", of.input.clone())]);
    let asks = object(vec![
        ("required", Json::YesNo(true)),
        ("content", object(vec![("application/json", asks)])),
    ]);
    let mut parts = vec![
        ("operationId", text(&of.name)),
        ("summary", text(&of.title)),
        ("description", text(&of.description)),
    ];
    // Grouped by its module.
    let module = of.address.as_deref().and_then(|a| a.rsplit_once('/'));
    parts.extend(module.map(|(module, _)| ("tags", list(&[module]))));
    parts.push(("requestBody", asks));
    let why = "Refused, with the reason and whether to try again. What is not there, and what is \
               closed to you, are both 404.";
    let done = match of.acts {
        true => "What became of it.",
        false => "What is read.",
    };
    let answers = vec![
        ("200", answer(done, answers)),
        ("default", answer(why, "Refusal")),
    ];
    parts.push(("responses", object(answers)));
    object(vec![("post", object(parts))])
}

/// The document for one reader. `session`: the name of the cookie a person's
/// session is kept in.
pub fn document(tools: &Tools<'_>, build: &str, session: &str) -> String {
    let doors = tools.doors();
    let paths = doors.iter().map(|(path, tool, answers)| {
        let door = door(tool, answers);
        (path.clone(), door)
    });
    let how = "The session of a person, as their browser keeps it. A request that shows it says \
               its `Origin`.";
    let kept = object(vec![
        ("type", text("apiKey")),
        ("in", text("cookie")),
        ("name", text(session)),
        ("description", text(how)),
    ]);
    schemas(&object(vec![
        ("openapi", text(VERSION)),
        (
            "info",
            object(vec![
                ("title", text("Uniti OS")),
                ("version", text(build)),
                ("description", text(ABOUT)),
            ]),
        ),
        (
            "servers",
            Json::List(vec![object(vec![("url", text("/"))])]),
        ),
        (
            "security",
            Json::List(vec![object(vec![("session", list(&[]))])]),
        ),
        ("paths", Json::Object(paths.collect())),
        (
            "components",
            object(vec![
                ("schemas", object(parts())),
                ("securitySchemes", object(vec![("session", kept)])),
            ]),
        ),
    ]))
}
