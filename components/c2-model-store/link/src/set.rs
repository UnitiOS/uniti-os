use model_store_ir::{Body, Direction, Json, ListKind, Module, Powers, TypeKind, ValueType};
use model_store_text::Finding;
use std::collections::{BTreeMap, BTreeSet};

/// The address of a piece of content: `owner/module/Name`.
pub type Address = String;

/// A module set, linked.
#[derive(Clone, Debug, Default)]
pub struct Set {
    /// SHA-256 over the canonical JSON of `{address: fingerprint of its
    /// version}` (D-369).
    pub fingerprint: String,
    /// By module address.
    pub modules: BTreeMap<String, Member>,
    pub concepts: BTreeMap<Address, Concept>,
    /// Stored properties and computed properties.
    pub properties: BTreeMap<Address, Property>,
    pub choice_lists: BTreeMap<Address, ChoiceList>,
    /// What applies to a concept, as stated in the set — not yet inherited;
    /// see [`Set::applies_to`].
    pub applies: BTreeMap<Address, BTreeMap<Address, Applies>>,
    /// The concept of each computed property, where its card names one.
    pub(crate) concept_of: BTreeMap<Address, Address>,
    /// The other way around: the concepts a property is stated to apply to.
    pub(crate) stated_of: BTreeMap<Address, Vec<Address>>,
    /// The contributions to each open computed property.
    pub contributions: BTreeMap<Address, Vec<Address>>,
    /// The kinds of action, their names resolved (D-71).
    pub action_kinds: BTreeMap<Address, crate::LinkedActionKind>,
    /// The read rules, their names resolved (D-82).
    pub read_rules: BTreeMap<Address, crate::LinkedReadRule>,
    /// What each change rule guards, its names resolved (F-56).
    pub change_rules: BTreeMap<Address, BTreeSet<Address>>,
    /// The views of its view modules (D-287), as far as this build reads them.
    pub views: BTreeMap<Address, crate::LinkedView>,
    pub helpers: BTreeMap<Address, LinkedHelper>,
    /// The level of every rule (CALC-11), 4 for bounded iteration (D-74).
    pub levels: BTreeMap<Address, u8>,
    pub findings: Vec<Finding>,
    /// What an author is told and nothing is refused for.
    pub warnings: Vec<Finding>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub version: String,
    /// The fingerprint of the version's document.
    pub fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Concept {
    pub module: String,
    pub parent: Option<Address>,
    /// *D-289:* the property that names an entity of the concept.
    pub title: Option<Address>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    pub module: String,
    pub computed: bool,
    pub value_type: Option<LinkedType>,
    pub personal: Option<bool>,
    pub named_only: bool,
    pub setting: bool,
    pub searchable: bool,
    /// How many parameters it takes: a computed property only.
    pub parameters: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedHelper {
    pub module: String,
    pub concept: Option<Address>,
    /// Its card names a concept, found or not.
    pub of_a_concept: bool,
    pub parameters: usize,
    pub result: Option<LinkedType>,
}

/// A value type whose `to` is resolved to an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedType {
    pub kind: TypeKind,
    pub to: Option<Address>,
    pub quantity: Option<Powers>,
    pub direction: Option<Direction>,
    pub many: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceList {
    pub module: String,
    pub kind: Option<ListKind>,
    pub ordered: bool,
    /// Its own choices in their order, then the choices other modules of
    /// the set add, in the order of their addresses.
    pub choices: Vec<Address>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applies {
    pub required: bool,
    /// The modules that state it.
    pub stated_by: BTreeSet<String>,
}

/// What a name names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Concept,
    /// Recorded.
    Property,
    Computed,
    Helper,
    ChoiceList,
    Choice,
    Action,
    Example,
    Other,
    /// Only wanted, never what a name is: recorded or computed.
    AnyProperty,
}

/// What a name written in a module points to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Found {
    /// Content of the kind wanted.
    One(Address, Kind),
    /// Content of another kind.
    Other(Address, Kind),
    /// Content of several modules: their kinds.
    Many(Vec<Kind>),
    None,
}

impl Kind {
    /// Whether content of this kind is what is wanted.
    fn is(self, want: Kind) -> bool {
        match want {
            Kind::AnyProperty => matches!(self, Kind::Property | Kind::Computed),
            want => self == want,
        }
    }

    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Concept => "a concept",
            Kind::Property => "a recorded property",
            Kind::Computed => "a computed property",
            Kind::AnyProperty => "a property",
            Kind::Helper => "a helper",
            Kind::ChoiceList => "a choice list",
            Kind::Choice => "a choice",
            Kind::Action => "a kind of action",
            Kind::Example => "an example",
            Kind::Other => "content",
        }
    }
}

/// The names of a module: its cards and the choices written in its lists.
fn names(m: &Module) -> BTreeMap<String, Kind> {
    let mut out = BTreeMap::new();
    for (name, card) in m.cards.iter().flatten() {
        let kind = match &card.body {
            Body::Concept { .. } => Kind::Concept,
            Body::Property(_) => Kind::Property,
            Body::Computed(_) => Kind::Computed,
            Body::Helper(_) => Kind::Helper,
            Body::ChoiceList { choices, .. } => {
                for c in choices.iter().flatten() {
                    out.insert(c.clone(), Kind::Choice);
                }
                Kind::ChoiceList
            }
            Body::Choice { .. } => Kind::Choice,
            Body::ActionKind(_) => Kind::Action,
            Body::Example(_) => Kind::Example,
            Body::NotYetRead { form, .. } if form == "example" => Kind::Example,
            _ => Kind::Other,
        };
        out.insert(name.clone(), kind);
    }
    out
}

pub(crate) fn owner(address: &str) -> &str {
    address.split('/').next().unwrap_or("")
}

pub(crate) struct Linker<'a> {
    /// The members, by module address.
    pub(crate) members: BTreeMap<String, &'a Module>,
    pub(crate) names: BTreeMap<String, BTreeMap<String, Kind>>,
    pub(crate) findings: Vec<Finding>,
}

impl<'a> Linker<'a> {
    /// Over a set already linked, to look its names up again.
    pub(crate) fn of(set: &Set, store: &[&'a Module]) -> Linker<'a> {
        let member = |m: &Module| {
            let address = m.address.as_ref()?;
            let version = &set.modules.get(address)?.version;
            (m.version.as_ref() == Some(version)).then(|| address.clone())
        };
        let members: BTreeMap<String, &Module> = store
            .iter()
            .filter_map(|m| Some((member(m)?, *m)))
            .collect();
        Linker {
            names: members.iter().map(|(a, m)| (a.clone(), names(m))).collect(),
            members,
            findings: Vec::new(),
        }
    }
}

impl Linker<'_> {
    pub(crate) fn bad(&mut self, m: &Module, path: &str, check: &'static str, message: String) {
        let f = self.finding(m, path, check, message);
        self.findings.push(f);
    }

    pub(crate) fn finding(
        &self,
        m: &Module,
        path: &str,
        check: &'static str,
        message: String,
    ) -> Finding {
        let at = format!(
            "{}@{}",
            m.address.as_deref().unwrap_or("?"),
            m.version.as_deref().unwrap_or("?")
        );
        Finding {
            check,
            path: if path.is_empty() {
                at
            } else {
                format!("{at}: {path}")
            },
            message,
        }
    }

    /// The modules a name written in `m` may point to: `m` itself and the
    /// modules it uses, if they are members.
    fn visible(&self, m: &Module) -> Vec<String> {
        let own = m.address.clone().into_iter();
        let used = m.uses.iter().flatten().map(|(a, _)| a.clone());
        own.chain(used)
            .filter(|a| self.members.contains_key(a))
            .collect()
    }

    /// What a name written in `m` points to (appendix A §2.5).
    pub(crate) fn lookup(&self, m: &Module, writing: &str, want: Kind) -> Found {
        let mut found: Vec<(Address, Kind)> = Vec::new();
        for v in self.visible(m) {
            let name = match writing.rsplit_once('/') {
                Some((module, name)) if module == v => name,
                Some(_) => continue,
                None => writing,
            };
            if let Some(k) = self.names[&v].get(name) {
                found.push((format!("{v}/{name}"), *k));
            }
        }
        match found.as_slice() {
            [] => Found::None,
            [(a, k)] if k.is(want) => Found::One(a.clone(), *k),
            [(a, k)] => Found::Other(a.clone(), *k),
            many => Found::Many(many.iter().map(|(_, k)| *k).collect()),
        }
    }

    /// Whether a module visible from `m` has content of this kind and name.
    pub(crate) fn sees(&self, m: &Module, name: &str, kind: Kind) -> bool {
        let visible = self.visible(m);
        visible
            .iter()
            .any(|v| self.names[v].get(name).is_some_and(|k| k.is(kind)))
    }

    /// A name written in `m`, resolved to the address of content of the
    /// kind wanted.
    pub(crate) fn resolve(
        &mut self,
        m: &Module,
        path: &str,
        writing: &str,
        want: Kind,
    ) -> Option<Address> {
        self.resolve_as(m, path, writing, want, "CALC-17")
    }

    /// As [`Self::resolve`], a name not found reported under `check`; a name
    /// found twice is always NOTATION-9.
    pub(crate) fn resolve_as(
        &mut self,
        m: &Module,
        path: &str,
        writing: &str,
        want: Kind,
        check: &'static str,
    ) -> Option<Address> {
        let (check, message) = match self.lookup(m, writing, want) {
            Found::One(a, _) => return Some(a),
            Found::Other(_, k) => (
                check,
                format!("{writing} is {}, not {}", k.word(), want.word()),
            ),
            Found::Many(_) => (
                "NOTATION-9",
                format!("{writing} is in more than one module: write its full address"),
            ),
            Found::None => (
                check,
                format!("{writing} is in neither this module nor one it uses"),
            ),
        };
        self.bad(m, path, check, message);
        None
    }

    pub(crate) fn value_type(&mut self, m: &Module, path: &str, t: &ValueType) -> LinkedType {
        let want = match t.kind {
            TypeKind::Reference => Some(Kind::Concept),
            TypeKind::Choice => Some(Kind::ChoiceList),
            _ => None,
        };
        let to = match (&t.to, want) {
            (Some(to), Some(want)) => self.resolve(m, &format!("{path}.to"), to, want),
            _ => None,
        };
        LinkedType {
            kind: t.kind,
            to,
            quantity: t.quantity.clone(),
            direction: t.direction,
            many: t.many,
        }
    }
}

/// Links the module set of `roots` — each a module's address and version —
/// from the versions in `store`: the roots and everything they use.
pub fn link(roots: &[(&str, &str)], store: &[&Module]) -> Set {
    let by_version: BTreeMap<(String, String), &Module> = store
        .iter()
        .filter_map(|m| Some(((m.address.clone()?, m.version.clone()?), *m)))
        .collect();
    let mut l = Linker {
        members: BTreeMap::new(),
        names: BTreeMap::new(),
        findings: Vec::new(),
    };
    // The members: the roots and, down the whole chain, what they use.
    let mut todo: Vec<(String, String, Option<&Module>)> = roots
        .iter()
        .map(|(a, v)| (a.to_string(), v.to_string(), None))
        .collect();
    while let Some((address, version, by)) = todo.pop() {
        let Some(m) = by_version.get(&(address.clone(), version.clone())).copied() else {
            let message = format!("{address}@{version} is used, and is not in the store");
            match by {
                Some(by) => l.bad(by, "uses", "CHANGE-14", message),
                None => l.findings.push(Finding {
                    check: "CHANGE-14",
                    path: format!("{address}@{version}"),
                    message,
                }),
            }
            continue;
        };
        if let Some(other) = l.members.get(&address) {
            if other.version.as_deref() != Some(version.as_str()) {
                let message = format!(
                    "two versions of {address} in one module set: {} and {version}",
                    other.version.as_deref().unwrap_or("?")
                );
                l.bad(m, "", "CHANGE-16", message);
            }
            continue;
        }
        l.members.insert(address, m);
        for (a, v) in m.uses.iter().flatten() {
            todo.push((a.clone(), v.clone(), Some(m)));
        }
    }
    l.names = l
        .members
        .iter()
        .map(|(a, m)| (a.clone(), names(m)))
        .collect();

    let mut set = Set::default();
    let members: Vec<&Module> = l.members.values().copied().collect();
    for m in &members {
        let module = m.address.clone().unwrap_or_default();
        set.modules.insert(
            module.clone(),
            Member {
                version: m.version.clone().unwrap_or_default(),
                // The document's own; one not well formed, written back, is
                // another document.
                fingerprint: m
                    .fingerprint
                    .clone()
                    .unwrap_or_else(|| m.document_fingerprint()),
            },
        );
        for (name, card) in m.cards.iter().flatten() {
            let address = format!("{module}/{name}");
            let path = format!("content.{name}");
            match &card.body {
                Body::Concept { parent, .. } => {
                    let parent = parent
                        .as_ref()
                        .and_then(|p| l.resolve(m, &format!("{path}.parent"), p, Kind::Concept));
                    set.concepts.insert(
                        address,
                        Concept {
                            module: module.clone(),
                            parent,
                            title: None,
                        },
                    );
                }
                Body::Property(p) => {
                    let value_type = p
                        .value_type
                        .as_ref()
                        .map(|t| l.value_type(m, &format!("{path}.type"), t));
                    set.properties.insert(
                        address,
                        Property {
                            module: module.clone(),
                            computed: false,
                            value_type,
                            personal: p.personal,
                            named_only: p.named_only,
                            setting: p.setting,
                            searchable: p.searchable,
                            parameters: 0,
                        },
                    );
                }
                Body::Computed(c) => {
                    let value_type = c
                        .result
                        .as_ref()
                        .map(|t| l.value_type(m, &format!("{path}.result"), t));
                    if let Some(concept) = &c.concept
                        && let Some(concept) =
                            l.resolve(m, &format!("{path}.concept"), concept, Kind::Concept)
                    {
                        set.concept_of.insert(address.clone(), concept.clone());
                        set.applies
                            .entry(concept)
                            .or_default()
                            .entry(address.clone())
                            .or_default()
                            .stated_by
                            .insert(module.clone());
                    }
                    set.properties.insert(
                        address,
                        Property {
                            module: module.clone(),
                            computed: true,
                            value_type,
                            personal: c.rule.personal,
                            named_only: c.named_only,
                            setting: false,
                            searchable: false,
                            parameters: c.parameters.as_ref().map_or(0, Vec::len),
                        },
                    );
                }
                Body::ChoiceList {
                    kind,
                    choices,
                    ordered,
                } => {
                    let own = choices
                        .iter()
                        .flatten()
                        .map(|c| format!("{module}/{c}"))
                        .collect();
                    set.choice_lists.insert(
                        address,
                        ChoiceList {
                            module: module.clone(),
                            kind: *kind,
                            ordered: *ordered,
                            choices: own,
                        },
                    );
                }
                _ => {}
            }
        }
    }
    // What needs every card of the set: added choices, contributions,
    // applies to, titles, helpers', constraints' concepts, bridges.
    let mut added: Vec<(Address, Address, &Module)> = Vec::new();
    let mut marks: Vec<Mark<'_>> = Vec::new();
    for m in &members {
        let module = m.address.clone().unwrap_or_default();
        for (name, card) in m.cards.iter().flatten() {
            let address = format!("{module}/{name}");
            let path = format!("content.{name}");
            match &card.body {
                Body::Choice { list: Some(list) } => {
                    if let Some(list) =
                        l.resolve(m, &format!("{path}.list"), list, Kind::ChoiceList)
                    {
                        added.push((list, address, m));
                    }
                }
                Body::Contribution(c) => {
                    if let Some((concept, property)) = &c.to {
                        contribution(&mut l, &mut set, m, &path, address, (concept, property));
                    }
                }
                Body::Helper(h) => {
                    let concept = h
                        .concept
                        .as_ref()
                        .and_then(|c| l.resolve(m, &format!("{path}.concept"), c, Kind::Concept));
                    let result = h
                        .result
                        .as_ref()
                        .map(|t| l.value_type(m, &format!("{path}.result"), t));
                    set.helpers.insert(
                        address,
                        LinkedHelper {
                            module: module.clone(),
                            concept,
                            of_a_concept: h.concept.is_some(),
                            parameters: h.parameters.as_ref().map_or(0, Vec::len),
                            result,
                        },
                    );
                }
                Body::Constraint(c) => {
                    if let Some(concept) = &c.concept {
                        l.resolve(m, &format!("{path}.concept"), concept, Kind::Concept);
                    }
                }
                _ => {}
            }
            for (n, b) in card.text.bridges.iter().flatten().enumerate() {
                bridge(&mut l, m, &format!("{path}.bridges.{n}"), name, &b.target);
            }
        }
        for (concept, props) in m.applies_to.iter().flatten() {
            let path = format!("applies_to.{concept}");
            let Some(concept_address) = l.resolve(m, &path, concept, Kind::Concept) else {
                continue;
            };
            for (prop, a) in props {
                // A computed property applies to the concept of its card, and
                // to no other (CALC-4).
                let Some(prop_address) =
                    l.resolve(m, &format!("{path}.{prop}"), prop, Kind::Property)
                else {
                    continue;
                };
                if a.required && owner(&concept_address) != owner(&module) {
                    l.bad(
                        m,
                        &format!("{path}.{prop}"),
                        "CONCEPT-8",
                        format!(
                            "{prop} is made required for {concept_address}, whose owner is another"
                        ),
                    );
                }
                if a.title {
                    let at = format!("{path}.{prop}.title");
                    marks.push((m, at, concept_address.clone(), prop_address.clone()));
                }
                let entry = set
                    .applies
                    .entry(concept_address.clone())
                    .or_default()
                    .entry(prop_address)
                    .or_default();
                entry.required |= a.required;
                entry.stated_by.insert(module.clone());
            }
        }
    }
    // Choices added to the lists of others (VALUE-13).
    added.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    for (list, choice, m) in added {
        let Some(target) = set.choice_lists.get_mut(&list) else {
            continue;
        };
        let own = Some(target.module.as_str()) == m.address.as_deref();
        if !own && target.kind != Some(ListKind::Open) {
            let path = format!("content.{}", choice.rsplit('/').next().unwrap_or(""));
            l.bad(
                m,
                &path,
                "VALUE-13",
                format!("{list} is not open: no other party adds a choice to it"),
            );
            continue;
        }
        target.choices.push(choice);
    }
    // Titles (title.1), once what applies is known.
    for m in &members {
        let module = m.address.clone().unwrap_or_default();
        for (name, card) in m.cards.iter().flatten() {
            let Body::Concept {
                title: Some(title), ..
            } = &card.body
            else {
                continue;
            };
            let path = format!("content.{name}.title");
            let concept = format!("{module}/{name}");
            let found = l.resolve(m, &path, title, Kind::AnyProperty);
            let fits = found.as_ref().is_some_and(|p| {
                let stated = set
                    .applies
                    .get(&concept)
                    .and_then(|a| a.get(p))
                    .is_some_and(|a| a.stated_by.contains(&module));
                stated && may_name(&set, p)
            });
            if !fits {
                l.bad(
                    m,
                    &path,
                    "title.1",
                    format!("{title} is not a property of one value — text, number, date, or instant — this module applies to {name}"),
                );
            } else if let Some(c) = set.concepts.get_mut(&concept) {
                c.title = found;
            }
        }
    }
    foreign_titles(&mut l, &mut set, &marks);
    for (concept, props) in &set.applies {
        for p in props.keys() {
            let concepts = set.stated_of.entry(p.clone()).or_default();
            concepts.push(concept.clone());
        }
    }
    // The system's forms of stage 1, once effective lists and what applies
    // are known.
    crate::system::link(&mut l, &mut set, &members);
    crate::views::link(&mut l, &mut set, &members);
    crate::examples::check(&mut l, &members);
    (set.warnings, set.levels) = with_room(|| crate::rules::check(&mut l, &set, &members));
    parents(&mut l, &set);
    set.fingerprint = set_fingerprint(&set.modules);
    set.findings = l.findings;
    set
}

/// The stack a formula nested as deep as a document may be is checked with:
/// many times what it takes, whatever the thread that asks has.
const ROOM: usize = 32 << 20;

fn with_room<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        let thread = std::thread::Builder::new()
            .name("compiler".into())
            .stack_size(ROOM)
            .spawn_scoped(s, f)
            .expect("a thread for the compiler");
        thread
            .join()
            .unwrap_or_else(|why| std::panic::resume_unwind(why))
    })
}

/// Whether a property may name an entity: one value, of a type that reads as
/// a name (`title.1`).
fn may_name(set: &Set, property: &str) -> bool {
    let of = set.properties.get(property);
    of.and_then(|p| p.value_type.as_ref()).is_some_and(|t| {
        !t.many
            && matches!(
                t.kind,
                TypeKind::Text | TypeKind::Number | TypeKind::Date | TypeKind::Instant
            )
    })
}

/// A title marked in `applies_to`: by whom, where, the concept, the property.
type Mark<'a> = (&'a Module, String, Address, Address);

/// `title.2` (F-49): a module that applies a property to a concept of another
/// module marks it as its title, where no card names one — neither the
/// concept's own nor a parent's; two modules never mark two for one concept.
/// Of a mark on a parent and one on its child, the nearest names the child.
fn foreign_titles(l: &mut Linker, set: &mut Set, marks: &[Mark<'_>]) {
    let mut marked: BTreeMap<&Address, &Address> = BTreeMap::new();
    for (m, at, concept, property) in marks {
        let own = concept.rsplit_once('/').map(|x| x.0) == m.address.as_deref();
        let named = set.concepts.get(concept).and_then(|c| c.title.as_ref());
        let why = if own {
            format!("{concept} is of this module: its own card names its title")
        } else if let Some(named) = named {
            format!("the card of {concept} names its title already: {named}")
        } else if !may_name(set, property) {
            format!("{property} has not one value — text, number, date, or instant")
        } else if let Some(other) = marked.insert(concept, property).filter(|o| *o != property) {
            format!("another module marks {other} as the title of {concept}")
        } else {
            continue;
        };
        l.bad(m, at, "title.2", why);
    }
    for (m, at, concept, _) in marks {
        let mut seen = BTreeSet::new();
        let mut up = set.concepts.get(concept).and_then(|c| c.parent.as_ref());
        // A loop of parents is told apart (CONCEPT-10).
        while let Some(parent) = up.filter(|p| seen.insert(*p)) {
            let of = set.concepts.get(parent);
            if let Some(title) = of.and_then(|c| c.title.as_ref()) {
                let why = format!("{concept} is named as {parent} already, by {title}");
                l.bad(m, at, "title.2", why);
                break;
            }
            up = of.and_then(|c| c.parent.as_ref());
        }
    }
    for (concept, property) in marked {
        if let Some(c) = set.concepts.get_mut(concept) {
            c.title = Some(property.clone());
        }
    }
}

/// Parents: no loop (CONCEPT-10).
fn parents(l: &mut Linker, set: &Set) {
    let concepts: Vec<(&Address, &Concept)> = set.concepts.iter().collect();
    let place = |a: &Address| concepts.binary_search_by_key(&a, |(a, _)| a).ok();
    let up: Vec<Vec<usize>> = concepts
        .iter()
        .map(|(_, c)| c.parent.iter().filter_map(place).collect())
        .collect();
    let of = crate::loops::loops(&up);
    for (n, (address, concept)) in concepts.iter().enumerate() {
        let Some(&parent) = up[n].first() else {
            continue;
        };
        if of[parent] != of[n] {
            continue;
        }
        let name = address.rsplit('/').next().unwrap_or("");
        l.bad(
            l.members[&concept.module],
            &format!("content.{name}.parent"),
            "CONCEPT-10",
            format!(
                "the chain of parents comes back to {address}, through {}",
                concepts[parent].0
            ),
        );
    }
}

/// A contribution gathered for the open computed property it names — of the
/// concept it names, the property's own (CALC-32).
fn contribution(
    l: &mut Linker,
    set: &mut Set,
    m: &Module,
    path: &str,
    address: Address,
    (concept, property): (&str, &str),
) {
    let at = format!("{path}.to.concept");
    let concept = l.resolve(m, &at, concept, Kind::Concept);
    let to = format!("{path}.to.property");
    let Some(property) = l.resolve(m, &to, property, Kind::AnyProperty) else {
        return;
    };
    let (of, short) = property.rsplit_once('/').unwrap_or_default();
    let card = l.members.get(of).and_then(|m| m.cards.as_ref()?.get(short));
    if !card.is_some_and(|c| matches!(&c.body, Body::Computed(c) if c.open == Some(true))) {
        let why =
            format!("{property} is not an open computed property: nothing is contributed to it");
        return l.bad(m, &to, "CALC-32", why);
    }
    if let Some(concept) = concept {
        let own = set.concept_of.get(&property);
        if own.is_some_and(|own| *own != concept) {
            let why = format!("{property} is not a computed property of {concept}");
            return l.bad(m, &at, "CALC-32", why);
        }
    }
    set.contributions.entry(property).or_default().push(address);
}

/// A bridge to content of a module in the set: it exists, and is of the
/// same kind (RELATION-12). A bridge outside the set, or to an IRI, cannot
/// be checked here.
fn bridge(l: &mut Linker, m: &Module, path: &str, name: &str, target: &str) {
    let Some((module, other)) = target.rsplit_once('/') else {
        return;
    };
    let Some(names) = l.names.get(module) else {
        return;
    };
    let own = l.names[m.address.as_deref().unwrap_or("")]
        .get(name)
        .copied();
    match names.get(other).copied() {
        None => l.bad(m, path, "RELATION-12", format!("{target} does not exist")),
        Some(k) if Some(k) != own => l.bad(
            m,
            path,
            "RELATION-12",
            format!(
                "{target} is {}: a bridge connects content of the same kind",
                k.word()
            ),
        ),
        Some(_) => {}
    }
}

/// D-369: SHA-256 over the canonical JSON of `{address: fingerprint}`.
pub fn set_fingerprint(modules: &BTreeMap<String, Member>) -> String {
    let map = Json::Object(
        modules
            .iter()
            .map(|(a, m)| (a.clone(), Json::Text(m.fingerprint.clone())))
            .collect(),
    );
    model_store_text::fingerprint(&map)
}

impl Set {
    /// What of this set is not in `next` as it is here, and recorded facts
    /// may rest on: an address gone (CHANGE-6), or one that means something
    /// else (CHANGE-7) — a concept below another, a property of another type
    /// or no longer recorded, or no longer personal.
    pub fn lost_in(&self, next: &Set) -> Vec<Address> {
        let concepts = self.concepts.iter().filter(|(a, c)| {
            let there = next.concepts.get(*a);
            there.is_none_or(|n| n.parent != c.parent)
        });
        let properties = self.properties.iter().filter(|(a, p)| {
            let there = next.properties.get(*a);
            there.is_none_or(|n| {
                let opened = p.personal != Some(false) && n.personal == Some(false);
                n.computed != p.computed || n.value_type != p.value_type || opened
            })
        });
        let lists = self.choice_lists.iter().filter(|(a, l)| {
            let there = next.choice_lists.get(*a);
            there.is_none_or(|n| l.choices.iter().any(|c| !n.choices.contains(c)))
        });
        let kinds = self.action_kinds.keys();
        let kinds = kinds.filter(|a| !next.action_kinds.contains_key(*a));
        let all = concepts.map(|(a, _)| a).chain(properties.map(|(a, _)| a));
        let all = all.chain(lists.map(|(a, _)| a)).chain(kinds);
        all.cloned().collect()
    }

    /// The property that names an entity of a concept: its own card's, or its
    /// nearest parent's (D-289); never round a loop of parents.
    pub fn title_of(&self, concept: &str) -> Option<Address> {
        let mut at = self.concepts.get(concept);
        for _ in 0..=self.concepts.len() {
            let c = at?;
            if c.title.is_some() {
                return c.title.clone();
            }
            at = c.parent.as_ref().and_then(|p| self.concepts.get(p));
        }
        None
    }

    /// The concept and all its parents, nearest first (CONCEPT-12).
    pub fn ancestors(&self, concept: &str) -> Vec<Address> {
        let mut out = vec![concept.to_string()];
        let mut at = self.concepts.get(concept).and_then(|c| c.parent.clone());
        while let Some(p) = at {
            if out.contains(&p) {
                break;
            }
            at = self.concepts.get(&p).and_then(|c| c.parent.clone());
            out.push(p);
        }
        out
    }

    /// Whether `a` is `b` or a descendant of it.
    pub fn is_a(&self, a: &str, b: &str) -> bool {
        let mut at = a;
        // A chain that loops is refused, and ends here.
        for _ in 0..=self.concepts.len() {
            if at == b {
                return true;
            }
            match self.concepts.get(at).and_then(|c| c.parent.as_ref()) {
                Some(parent) => at = parent,
                None => return false,
            }
        }
        false
    }

    /// Whether a property applies to a concept, stated there or above it
    /// (CONCEPT-11) — with `below`, also if stated of a concept below it,
    /// which an entity of the concept may be of.
    pub fn may_have(&self, concept: &str, property: &str, below: bool) -> bool {
        let mut of = self.stated_of.get(property).into_iter().flatten();
        of.any(|of| self.is_a(concept, of) || (below && self.is_a(of, concept)))
    }

    /// What applies to a concept, its parents' included, and whether it is
    /// required (CONCEPT-11).
    pub fn applies_to(&self, concept: &str) -> BTreeMap<Address, bool> {
        let mut out = BTreeMap::new();
        for c in self.ancestors(concept) {
            for (p, a) in self.applies.get(&c).into_iter().flatten() {
                *out.entry(p.clone()).or_insert(false) |= a.required;
            }
        }
        out
    }

    /// The computed properties of a concept, its parents' included.
    pub fn computed_of(&self, concept: &str) -> Vec<Address> {
        let of = self.concept_of.iter();
        let of = of.filter(|(_, c)| self.is_a(concept, c));
        of.map(|(p, _)| p.clone()).collect()
    }
}
