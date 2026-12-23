//! Cards and examples (the module text format, "Cards" and "Examples";
//! checks `property.1`, `ordered_choices.1`, `example.1` – `example.3`).
//! The system's forms of stage 1 are read in [`crate::system`].

use crate::ctx::{Ctx, Parts, SHAPE};
use crate::formula::{self, Names};
use crate::system;
use crate::written;
use model_store_ir::{
    Action, Body, Bridge, Card, CardText, Computed, Constraint, Contribution, Example, ExampleKind,
    Fact, FactKind, Facts, Helper, Json, ListKind, Outcome, Property, Question, Relation, Rule,
    Status, TypeKind,
};

const COMMON: &[&str] = &[
    "form",
    "label",
    "definition",
    "includes",
    "excludes",
    "note",
    "bridges",
    "clauses",
];

/// The cards of the system's forms whose readers are built with their
/// stage; kept as written until then.
pub const NOT_YET_READ: &[&str] = &[
    "reaction",
    "outgoing_mapping",
    "incoming_mapping",
    "reading",
    "agent_workflow",
    "hold",
    "view",
    "view_extension",
    "clause",
    "navigation",
];

/// The system's kinds of example, and the form each needs stated.
const SYSTEM_EXAMPLES: &[(&str, &[&str])] = &[
    ("react", &["reaction"]),
    ("message_in", &["incoming_mapping"]),
    ("message_out", &["outgoing_mapping"]),
    ("answer", &["incoming_mapping", "outgoing_mapping"]),
    ("agent", &["agent_workflow"]),
    ("shows", &["view"]),
    ("navigates", &["navigation"]),
];

/// The parts only an example of some kinds has (`example.2`).
const SYSTEM_EXAMPLE_PARTS: &[&str] = &[
    "action",
    "call",
    "steps",
    "message",
    "send",
    "result",
    "reader",
    "read_at",
    "on_behalf_of",
    "workflow",
    "tasks",
    "attempts",
    "view",
    "with",
    "expect",
];

pub fn card(c: &mut Ctx, x: &Json) -> Option<Card> {
    let Some(form) = x.get("form").and_then(Json::as_text) else {
        c.shape("a card names its form");
        return None;
    };
    if form == "example" {
        return example(c, x);
    }
    if NOT_YET_READ.contains(&form) {
        return Some(not_yet_read(form, x));
    }
    let own: &[&str] = match form {
        "concept" => &["parent", "title"],
        "property" => &[
            "type",
            "personal",
            "named_only",
            "setting",
            "default",
            "searchable",
            "formatted",
        ],
        "choice_list" => &["kind", "choices", "ordered"],
        "choice" => &["list"],
        "computed" => &[
            "concept",
            "parameters",
            "result",
            "open",
            "personal",
            "named_only",
            "formula",
        ],
        "helper" => &["concept", "parameters", "result", "formula"],
        "constraint" => &["concept", "message", "formula"],
        "contribution" => &["to", "formula"],
        "action_kind" => system::ACTION_KIND,
        "read_rule" => system::READ_RULE,
        "change_rule" => system::CHANGE_RULE,
        other => {
            c.at("form", |c| {
                c.shape(format!("{other:?} is not a form of a card"))
            });
            return None;
        }
    };
    let allowed: Vec<&str> = COMMON.iter().chain(own).copied().collect();
    let p = c.object(x, &allowed, &[])?;
    let text = card_text(c, &p);
    let clauses = p.read(c, "clauses", |c, v| c.texts(v));
    if clauses.is_some() {
        c.used.insert("clauses");
    }
    let concept_name = |c: &mut Ctx, key: &str| {
        p.read(c, key, |c, v| {
            let t = c.text(v)?;
            if !written::name(&t) {
                c.bad("formula.1", format!("not written as a name: {t:?}"));
            }
            Some(t)
        })
    };
    let rule = |c: &mut Ctx| Rule {
        personal: p.read(c, "personal", |c, v| c.yes_no(v)),
        formula: p.read(c, "formula", |c, v| Some(formula::node(c, v))),
    };
    let parameters = |c: &mut Ctx| {
        p.read(c, "parameters", |c, v| {
            c.list(v, |c, m| {
                let t = c.text(m)?;
                if !written::local(&t) {
                    c.bad("formula.1", format!("not written as a local name: {t:?}"));
                }
                Some(t)
            })
        })
    };
    let body = match form {
        "concept" => {
            let title = p.text(c, "title");
            if title.is_some() {
                c.used.insert("title");
            }
            Body::Concept {
                parent: concept_name(c, "parent"),
                title,
            }
        }
        "property" => {
            let value_type = p.read(c, "type", |c, v| formula::value_type(c, v, false));
            let property = Property {
                personal: p.read(c, "personal", |c, v| c.yes_no(v)),
                named_only: p.flag(c, "named_only"),
                setting: p.flag(c, "setting"),
                default: p.read(c, "default", |c, v| formula::value(c, v, Names::Choice)),
                searchable: p.flag(c, "searchable"),
                formatted: p.flag(c, "formatted"),
                value_type,
            };
            if property.formatted {
                c.used.insert("formatted");
            }
            if property.setting || property.default.is_some() {
                c.used.insert("setting");
            }
            let text_type = property
                .value_type
                .as_ref()
                .is_some_and(|t| t.kind == TypeKind::Text);
            if property.searchable && !text_type {
                c.bad("property.1", "`searchable` only on a property of type text");
            }
            Body::Property(property)
        }
        "choice_list" => {
            let kind = p.read(c, "kind", |c, v| {
                c.one_of(
                    v,
                    &[
                        ("open", ListKind::Open),
                        ("closed", ListKind::Closed),
                        ("code", ListKind::Code),
                    ],
                )
            });
            let ordered = p.flag(c, "ordered");
            if ordered {
                c.used.insert("ordered_choices");
                if !matches!(kind, None | Some(ListKind::Closed)) {
                    c.bad("ordered_choices.1", "only a closed list is ordered");
                }
            }
            Body::ChoiceList {
                kind,
                choices: p.read(c, "choices", |c, v| c.texts(v)),
                ordered,
            }
        }
        "choice" => Body::Choice {
            list: concept_name(c, "list"),
        },
        "computed" => Body::Computed(Computed {
            concept: concept_name(c, "concept"),
            parameters: parameters(c),
            result: p.read(c, "result", |c, v| formula::value_type(c, v, false)),
            open: p.read(c, "open", |c, v| c.yes_no(v)),
            named_only: p.flag(c, "named_only"),
            rule: rule(c),
        }),
        "helper" => Body::Helper(Helper {
            concept: concept_name(c, "concept"),
            parameters: parameters(c),
            result: p.read(c, "result", |c, v| formula::value_type(c, v, true)),
            rule: rule(c),
        }),
        "constraint" => Body::Constraint(Constraint {
            concept: concept_name(c, "concept"),
            message: p.read(c, "message", |c, v| c.by_language(v)),
            rule: {
                c.constraint = true;
                let rule = rule(c);
                c.constraint = false;
                rule
            },
        }),
        "action_kind" => system::action_kind(c, &p),
        "read_rule" => system::read_rule(c, &p),
        "change_rule" => system::change_rule(c, &p),
        _ => Body::Contribution(Contribution {
            to: p.read(c, "to", |c, v| {
                let q = c.object(v, &["concept", "property"], &["concept", "property"])?;
                let concept = q.text(c, "concept")?;
                let property = q.text(c, "property")?;
                if !written::name(&concept) || !written::name(&property) {
                    c.bad(
                        "formula.1",
                        "the concept and property it adds to, written as names",
                    );
                }
                Some((concept, property))
            }),
            rule: rule(c),
        }),
    };
    Some(Card {
        text,
        clauses,
        body,
    })
}

fn not_yet_read(form: &str, x: &Json) -> Card {
    let parts = x
        .as_object()
        .unwrap_or_default()
        .iter()
        .filter(|(k, _)| k != "form")
        .cloned()
        .collect();
    Card {
        text: CardText::default(),
        clauses: None,
        body: Body::NotYetRead {
            form: form.to_string(),
            parts,
        },
    }
}

fn card_text(c: &mut Ctx, p: &Parts) -> CardText {
    CardText {
        label: p.read(c, "label", |c, v| c.by_language(v)),
        definition: p.read(c, "definition", |c, v| c.by_language(v)),
        includes: p.read(c, "includes", |c, v| c.many_by_language(v)),
        excludes: p.read(c, "excludes", |c, v| c.many_by_language(v)),
        note: p.read(c, "note", |c, v| c.many_by_language(v)),
        bridges: p.read(c, "bridges", |c, v| {
            c.list(v, |c, b| {
                let q = c.object(b, &["relation", "target"], &["relation", "target"])?;
                let relation = q.read(c, "relation", |c, v| {
                    c.one_of(
                        v,
                        &[
                            ("same_as", Relation::SameAs),
                            ("broader", Relation::Broader),
                            ("narrower", Relation::Narrower),
                            ("similar", Relation::Similar),
                        ],
                    )
                })?;
                let target = q.text(c, "target")?;
                if !(written::card_address(&target) || written::iri(&target)) {
                    c.bad(
                        "RELATION-8",
                        format!("the target of a bridge is a card's address or an IRI: {target:?}"),
                    );
                }
                Some(Bridge { relation, target })
            })
        }),
    }
}

fn example(c: &mut Ctx, x: &Json) -> Option<Card> {
    let kind = x.get("kind").and_then(Json::as_text);
    if let Some((_, forms)) = SYSTEM_EXAMPLES.iter().find(|(k, _)| Some(*k) == kind) {
        c.used.extend(forms.iter().copied());
        return Some(not_yet_read("example", x));
    }
    let mut allowed = vec![
        "form",
        "kind",
        "title",
        "explanation",
        "domain",
        "zone",
        "status",
        "reason",
        "replaced_by",
        "facts",
        "questions",
    ];
    allowed.extend(system::example_parts(kind));
    match kind {
        Some("call") => c.used.insert("action_kind"),
        Some("sees") => c.used.insert("read_rule"),
        _ => false,
    };
    let sees = kind == Some("sees");
    if let Json::Object(parts) = x {
        for (k, _) in parts {
            if !allowed.contains(&k.as_str()) && SYSTEM_EXAMPLE_PARTS.contains(&k.as_str()) {
                c.bad(
                    "example.2",
                    format!("an example of this kind holds no {k:?}"),
                );
                allowed.push(SYSTEM_EXAMPLE_PARTS.iter().find(|p| **p == k.as_str())?);
            }
        }
    }
    let p = c.object(x, &allowed, &[])?;
    let kind = p.read(c, "kind", |c, v| {
        c.one_of(
            v,
            &[
                ("compute", ExampleKind::Compute),
                ("accept", ExampleKind::Accept),
                ("reject", ExampleKind::Reject),
                ("call", ExampleKind::Call),
                ("sees", ExampleKind::Sees),
            ],
        )
    });
    let e = Example {
        kind,
        title: p.text(c, "title"),
        explanation: p.text(c, "explanation"),
        domain: p.text(c, "domain"),
        zone: p.read(c, "zone", |c, v| {
            c.text_as(v, SHAPE, written::offset, "an offset, `+07:00`")
        }),
        status: p.read(c, "status", |c, v| {
            c.one_of(
                v,
                &[("active", Status::Active), ("replaced", Status::Replaced)],
            )
        }),
        reason: p.text(c, "reason"),
        replaced_by: p.text(c, "replaced_by"),
        facts: p.read(c, "facts", |c, v| {
            let q = c.object(v, &["as_in", "recorded", "rows"], &[])?;
            Some(Facts {
                as_in: q.text(c, "as_in"),
                recorded: q.read(c, "recorded", time),
                rows: q.read(c, "rows", facts),
            })
        }),
        action: p.read(c, "action", action),
        questions: p.read(c, "questions", |c, v| {
            c.list(v, |c, q| question(c, q, sees))
        }),
        call: p.read(c, "call", system::call),
        reader: p.text(c, "reader"),
        read_at: p.read(c, "read_at", time),
        on_behalf_of: p.text(c, "on_behalf_of"),
        workflow: p.text(c, "workflow"),
    };
    // example.1: a label names one fact of its example.
    let mut seen = std::collections::BTreeSet::new();
    let rows = e.facts.as_ref().and_then(|f| f.rows.as_ref());
    let acted = e.action.as_ref().and_then(|a| a.facts.as_ref());
    for f in rows.into_iter().chain(acted).flatten() {
        if !seen.insert(f.label.clone()) {
            c.bad(
                "example.1",
                format!("a label is written twice in one example: {:?}", f.label),
            );
        }
    }
    // example.3: `cites` only in an example `compute`.
    let cites = e.questions.iter().flatten().any(|q| q.cites.is_some());
    if cites {
        c.used.insert("clauses");
    }
    if cites && e.kind.is_some_and(|k| k != ExampleKind::Compute) {
        c.bad("example.3", "`cites` only in an example `compute`");
    }
    Some(Card {
        text: CardText::default(),
        clauses: None,
        body: Body::Example(Box::new(e)),
    })
}

fn time(c: &mut Ctx, v: &Json) -> Option<String> {
    c.text_as(v, SHAPE, written::time, "a date or an instant, ISO 8601")
}

fn facts(c: &mut Ctx, v: &Json) -> Option<Vec<Fact>> {
    c.list(v, |c, f| {
        let q = c.object(
            f,
            &[
                "label", "entity", "property", "value", "valid", "recorded", "kind", "target",
            ],
            &["label", "entity", "property"],
        )?;
        let label = q.read(c, "label", |c, v| {
            c.text_as(v, SHAPE, written::small, "a label")
        });
        let fact = Fact {
            label: label.unwrap_or_default(),
            entity: q.text(c, "entity").unwrap_or_default(),
            property: q.text(c, "property").unwrap_or_default(),
            value: q.read(c, "value", |c, v| formula::value(c, v, Names::Example)),
            valid: q.read(c, "valid", time),
            recorded: q.read(c, "recorded", time),
            kind: q.read(c, "kind", |c, v| {
                c.one_of(
                    v,
                    &[
                        ("replacement", FactKind::Replacement),
                        ("ending", FactKind::Ending),
                        ("correction", FactKind::Correction),
                        ("retraction", FactKind::Retraction),
                        ("redaction", FactKind::Redaction),
                    ],
                )
            }),
            target: q.text(c, "target"),
        };
        Some(fact)
    })
}

fn action(c: &mut Ctx, v: &Json) -> Option<Action> {
    let q = c.object(
        v,
        &[
            "recorded",
            "actor",
            "approver",
            "action_kind",
            "reason",
            "task",
            "on_behalf_of",
            "facts",
            "result",
        ],
        &[],
    )?;
    let a = Action {
        recorded: q.read(c, "recorded", time),
        actor: q.text(c, "actor"),
        approver: q.text(c, "approver"),
        action_kind: q.text(c, "action_kind"),
        reason: q.text(c, "reason"),
        task: q.text(c, "task"),
        on_behalf_of: q.text(c, "on_behalf_of"),
        facts: q.read(c, "facts", facts),
        result: q.read(c, "result", |c, v| {
            outcome(c, v, &["accepted", "rejected_by"])
        }),
    };
    if a.action_kind.is_some() {
        c.used.insert("action_kind");
    }
    if a.task.is_some() || a.on_behalf_of.is_some() {
        c.used.insert("action_parts");
    }
    Some(a)
}

fn question(c: &mut Ctx, v: &Json, sees: bool) -> Option<Question> {
    if sees {
        for part in ["args", "cites"] {
            if v.get(part).is_some() {
                c.at(part, |c| {
                    c.bad(
                        "example.2",
                        format!("a question of an example `sees` takes no {part:?}"),
                    )
                });
            }
        }
    }
    let q = c.object(
        v,
        &["entity", "property", "args", "T", "R", "result", "cites"],
        &[],
    )?;
    if sees {
        return Some(Question {
            entity: q.text(c, "entity"),
            property: q.text(c, "property"),
            args: None,
            t: q.read(c, "T", time),
            r: q.read(c, "R", time),
            result: q.read(c, "result", |c, v| {
                system::outcome(c, v, &["visible", "closed", "closed_by"])
            }),
            cites: None,
        });
    }
    Some(Question {
        entity: q.text(c, "entity"),
        property: q.text(c, "property"),
        args: q.read(c, "args", |c, v| {
            c.list(v, |c, m| Some(formula::node(c, m)))
        }),
        t: q.read(c, "T", time),
        r: q.read(c, "R", time),
        result: q.read(c, "result", |c, v| {
            outcome(c, v, &["value", "empty", "not_computable"])
        }),
        cites: q.read(c, "cites", |c, v| c.texts(v)),
    })
}

/// The result of a question, or of an action: one of `kinds` (`form/08`
/// §2.4).
fn outcome(c: &mut Ctx, v: &Json, kinds: &[&str]) -> Option<Outcome> {
    const KINDS: &[&str] = &[
        "value",
        "empty",
        "not_computable",
        "accepted",
        "rejected_by",
    ];
    let written: Vec<&str> = v
        .as_object()
        .unwrap_or_default()
        .iter()
        .map(|(k, _)| k.as_str())
        .filter(|k| KINDS.contains(k))
        .collect();
    let [kind] = written.as_slice() else {
        c.shape(format!("a result is one of: {}", kinds.join(", ")));
        return None;
    };
    if !kinds.contains(kind) {
        c.bad(
            "example.2",
            format!("a result {kind:?} is not one of: {}", kinds.join(", ")),
        );
    }
    let allowed: &[&str] = if *kind == "rejected_by" {
        &["rejected_by", "entity", "at"]
    } else {
        &[kind]
    };
    let allowed: Vec<&str> = allowed.to_vec();
    let q = c.object(v, &allowed, &[])?;
    Some(match *kind {
        "value" => Outcome::Value(q.read(c, "value", |c, v| Some(formula::node(c, v)))?),
        "empty" => {
            q.flag(c, "empty");
            Outcome::Empty
        }
        "not_computable" => Outcome::NotComputable(q.text(c, "not_computable")?),
        "accepted" => {
            q.flag(c, "accepted");
            Outcome::Accepted
        }
        _ => Outcome::RejectedBy {
            constraint: q.text(c, "rejected_by")?,
            entity: q.text(c, "entity"),
            at: q.read(c, "at", time),
        },
    })
}
