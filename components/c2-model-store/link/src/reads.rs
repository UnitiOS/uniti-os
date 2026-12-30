//! **Who may read what**, of a set: for every read rule, what it opens or
//! closes, and of which concepts (D-82, D-181; the module text format, "The
//! read rule", rules 1, 2, 5, and 9) — ready for the read gate to judge.

use std::collections::{BTreeMap, BTreeSet};

use model_store_ir::{Body, Module, Node};

use crate::emit::Emitter;
use crate::plan::Read;
use crate::set::{Address, Found, Kind, Linker, Set};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadRule {
    pub address: Address,
    pub closes: bool,
    /// The concept it is written for, and those below it.
    pub concepts: BTreeSet<Address>,
    /// For the entity itself: whether it is there for the reader.
    pub whole: bool,
    /// The properties it opens, or closes. Of a rule for the entity itself:
    /// those its module knows — its own, and those of the modules it uses —,
    /// but none that is opened only when named.
    pub properties: BTreeSet<Address>,
    /// Its answer may be another for another entity, or for another date
    /// asked about. Where not, it asks only of the reader, and says the same
    /// of every entity (F-91, 1). True wherever that is not certain.
    pub asks_of_each: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readable {
    /// By address.
    pub rules: Vec<ReadRule>,
    /// Every concept, with itself and those above it.
    pub above: BTreeMap<Address, Vec<Address>>,
    /// The properties of an entity of each concept: recorded, and computed
    /// with no parameter.
    pub of: BTreeMap<Address, BTreeSet<Address>>,
    /// Personal (CONCEPT-20): recorded ones, and computed ones that say so.
    pub personal: BTreeSet<Address>,
    /// Those whose card does not say whether they are: of a draft alone. A
    /// computed one is held to nothing it passes on, and what passes a
    /// recorded one on is not held to say so.
    pub unsaid: BTreeSet<Address>,
    /// Those whose text is searched (D-198).
    pub searchable: BTreeSet<Address>,
    /// What names an entity of each concept that has a title (D-289).
    pub titles: BTreeMap<Address, Address>,
}

/// `store`: the modules of the set, with what each uses.
pub fn readable(set: &Set, store: &[&Module]) -> Readable {
    // A recorded property whose card does not say is taken as personal, and
    // never opened unnamed; a computed one as not. Where that one passes a
    // personal value on, the compiler refuses a card that says it is not,
    // and a version is frozen only if it says: a draft alone may be silent.
    let personal = |p: &crate::set::Property| p.personal.unwrap_or(!p.computed);
    let mut out = Readable::default();
    for (address, p) in &set.properties {
        if personal(p) {
            out.personal.insert(address.clone());
        }
        if p.personal.is_none() {
            out.unsaid.insert(address.clone());
        }
        if p.searchable {
            out.searchable.insert(address.clone());
        }
    }
    for concept in set.concepts.keys() {
        let above = set.ancestors(concept);
        let mut of: BTreeSet<Address> = set.applies_to(concept).into_keys().collect();
        let computed = set.concept_of.iter().filter(|(_, c)| above.contains(c));
        of.extend(computed.map(|(p, _)| p.clone()));
        of.retain(|p| set.properties.get(p).is_some_and(|p| p.parameters == 0));
        out.of.insert(concept.clone(), of);
        out.above.insert(concept.clone(), above);
        if let Some(title) = set.title_of(concept) {
            out.titles.insert(concept.clone(), title);
        }
    }
    let l = Linker::of(set, store);
    for (address, r) in &set.read_rules {
        let Some(concept) = &r.concept else {
            continue;
        };
        let known = |module: &str| {
            let m = store.iter().find(|m| m.address.as_ref() == Some(&r.module));
            let uses = m.and_then(|m| m.uses.as_ref());
            module == r.module || uses.is_some_and(|u| u.contains_key(module))
        };
        let properties = match &r.properties {
            Some(named) => named.iter().cloned().collect(),
            None => {
                let opens =
                    |p: &crate::set::Property| !p.named_only && !personal(p) && known(&p.module);
                let of = set.properties.iter().filter(|(_, p)| opens(p));
                of.map(|(a, _)| a.clone()).collect()
            }
        };
        let below = set.concepts.keys().filter(|c| set.is_a(c, concept));
        out.rules.push(ReadRule {
            address: address.clone(),
            closes: r.closes,
            concepts: below.cloned().collect(),
            whole: r.properties.is_none(),
            properties,
            asks_of_each: asks_of_each(&l, set, address),
        });
    }
    out
}

/// Whether the condition of a read rule holds `this` or `question_time`, or
/// a helper it calls does, however deep.
///
/// **The `this` of a computed property is not the rule's**: it is what
/// stands before the dot where the property is read — `reader` in
/// `reader.is_member` —, which is gone through where it is written.
fn asks_of_each(l: &Linker, set: &Set, rule: &Address) -> bool {
    let mut todo = vec![rule.clone()];
    let mut seen = BTreeSet::new();
    while let Some(address) = todo.pop() {
        if !seen.insert(address.clone()) {
            continue;
        }
        let found = address.rsplit_once('/').and_then(|(module, name)| {
            let m = *l.members.get(module)?;
            Some((m, &m.cards.as_ref()?.get(name)?.body))
        });
        let Some((m, body)) = found else {
            return true;
        };
        let (formula, of_another) = match body {
            Body::ReadRule(r) => (&r.condition, false),
            Body::Helper(h) => (&h.rule.formula, false),
            Body::Computed(c) => (&c.rule.formula, true),
            Body::Contribution(c) => (&c.rule.formula, true),
            _ => return true,
        };
        let Some(formula) = formula else {
            return true;
        };
        let e = Emitter::of(l, m);
        let mut each = false;
        formula.each(&mut |n| match n {
            Node::This => each |= !of_another,
            Node::Get { name, .. } => match e.read(name) {
                Read::Rule(a) => todo.push(a),
                Read::Property(_) | Read::Part => {}
            },
            Node::Helper { name, .. } => match l.lookup(m, name, Kind::Helper) {
                Found::One(a, _) => todo.push(a),
                _ => each = true,
            },
            Node::Value(_)
            | Node::Name(_)
            | Node::T
            | Node::Contributions
            | Node::Reader
            | Node::Call { .. }
            | Node::Negate(_)
            | Node::Not(_)
            | Node::Binary { .. }
            | Node::If { .. }
            | Node::With { .. }
            | Node::Let { .. }
            | Node::Record(_)
            | Node::List(_) => {}
            // The date asked about; and what no condition holds.
            Node::QuestionTime
            | Node::ThisAction
            | Node::Subject
            | Node::SubjectKey
            | Node::Hole => each = true,
        });
        if each {
            return true;
        }
        todo.extend(
            set.contributions
                .get(&address)
                .into_iter()
                .flatten()
                .cloned(),
        );
    }
    false
}

#[cfg(test)]
mod tests {
    use model_store_ir::Module;

    const WARD: &str = r#"{"module":"u/ward","version":"v1",
        "forms":{"module":"1","concept":"1","property":"1","applies_to":"1","computed":"1",
          "helper":"1","contribution":"1","formula":"1","read_rule":"1"},
        "content":{
          "Nurse":{"form":"concept"},
          "ends":{"form":"property","personal":false,"type":{"type":"date"}},
          "on_duty":{"form":"computed","concept":"Nurse","open":true,"personal":false,"result":{"type":"yes_no"},
            "formula":{"op":"or","a":{"op":"call","name":"exists","args":[{"op":"get","name":"ends","from":{"op":"this"}}]},
              "b":{"op":"call","name":"any_match","args":[{"op":"contributions"},{"bind":["c"],"body":{"op":"name","name":"c"}}]}}},
          "also_on_duty":{"form":"contribution","to":{"concept":"Nurse","property":"on_duty"},
            "formula":{"op":"call","name":"exists","args":[{"op":"get","name":"ends","from":{"op":"this"}}]}},
          "deep":{"form":"computed","concept":"Nurse","personal":false,"result":{"type":"yes_no"},
            "formula":{"op":"get","name":"on_duty","from":{"op":"this"}}},
          "with_other":{"form":"computed","concept":"Nurse","parameters":["other"],"personal":false,"result":{"type":"yes_no"},
            "formula":{"op":"equal","a":{"op":"this"},"b":{"op":"name","name":"other"}}},
          "same":{"form":"helper","concept":"Nurse","parameters":["other"],"result":{"type":"yes_no"},
            "formula":{"op":"equal","a":{"op":"this"},"b":{"op":"name","name":"other"}}},
          "always":{"form":"helper","parameters":[],"result":{"type":"yes_no"},
            "formula":{"op":"value","value":{"yes_no":true}}},
          RULES},
        "applies_to":{"Nurse":{"ends":{}}}}"#;

    fn module(rules: &str) -> Module {
        let text = WARD.replace("RULES", rules);
        let (m, findings) = model_store_read::read_text(&text).expect("a document");
        assert!(findings.is_empty(), "{findings:?}");
        m
    }

    /// Whether the rule `seen`, with this condition and these helpers beside
    /// it, asks of each entity.
    fn asks(helpers: &str, condition: &str) -> bool {
        let m = module(&format!(
            r#"{helpers}"seen":{{"form":"read_rule","applies_to":{{"concept":"Nurse"}},"condition":{condition}}}"#
        ));
        let set = crate::link(&[("u/ward", "v1")], &[&m]);
        assert!(set.findings.is_empty(), "{:?}", set.findings);
        let found = super::readable(&set, &[&m]);
        let [rule] = &found.rules[..] else {
            panic!("{:?}", found.rules)
        };
        rule.asks_of_each
    }

    #[test]
    fn a_rule_that_asks_only_of_the_reader_is_told_apart() {
        // Of the reader, though the property and what adds to it hold `this`.
        assert!(!asks(
            "",
            r#"{"op":"get","name":"on_duty","from":{"op":"reader"}}"#
        ));
        assert!(!asks("", r#"{"op":"helper","name":"always","args":[]}"#));
        assert!(!asks("", r#"{"op":"value","value":{"yes_no":false}}"#));

        // And read through another.
        assert!(!asks(
            "",
            r#"{"op":"get","name":"deep","from":{"op":"reader"}}"#
        ));

        // Of the entity, given to a property of the reader too, and of the
        // date asked about.
        let with =
            r#"{"op":"get","name":"with_other","from":{"op":"reader"},"args":[{"op":"this"}]}"#;
        assert!(asks("", with));
        assert!(asks(
            "",
            r#"{"op":"get","name":"on_duty","from":{"op":"this"}}"#
        ));
        assert!(asks(
            "",
            r#"{"op":"equal","a":{"op":"this"},"b":{"op":"reader"}}"#
        ));
        let date = r#"{"op":"less","a":{"op":"question_time"},"b":{"op":"T"}}"#;
        assert!(asks("", date));
    }

    #[test]
    fn what_a_helper_hides_counts_as_what_the_rule_holds() {
        let on = |name: &str| {
            format!(
                r#"{{"op":"get","name":"{name}","from":{{"op":"reader"}},"args":[{{"op":"reader"}}]}}"#
            )
        };
        assert!(asks("", &on("same")));
        // Two deep.
        let through = format!(
            r#""through":{{"form":"helper","concept":"Nurse","parameters":["other"],"result":{{"type":"yes_no"}},"formula":{}}},"#,
            on("same").replace(r#"{"op":"reader"}"#, r#"{"op":"name","name":"other"}"#)
        );
        assert!(asks(&through, &on("through")));
        // The date is given to one in the rule itself.
        let date =
            r#"{"op":"get","name":"same","from":{"op":"reader"},"args":[{"op":"question_time"}]}"#;
        assert!(asks("", date));
    }

    /// No helper may hold `question_time` (`formula.5`); were one let
    /// through, its rule would ask of each.
    #[test]
    fn a_date_asked_about_hidden_in_a_helper_is_refused_and_counts() {
        let text = WARD.replace(
            "RULES",
            r#""now":{"form":"helper","parameters":[],"result":{"type":"yes_no"},
                "formula":{"op":"less","a":{"op":"question_time"},"b":{"op":"T"}}},
              "seen":{"form":"read_rule","applies_to":{"concept":"Nurse"},
                "condition":{"op":"helper","name":"now","args":[]}}"#,
        );
        let (m, findings) = model_store_read::read_text(&text).expect("a document");
        assert!(!findings.is_empty());
        let set = crate::link(&[("u/ward", "v1")], &[&m]);
        assert!(super::readable(&set, &[&m]).rules[0].asks_of_each);
    }
}
