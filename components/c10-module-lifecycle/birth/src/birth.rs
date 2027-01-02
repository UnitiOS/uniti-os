//! **The birth of an organisation** (D-41, D-88, D-163; F-6, F-7, F-10): one
//! action that installs the birth package, records the organisation, its
//! founder — a member and an administrator, with an invitation —, the
//! system, and the official shell, and the defaults of the settings.

use std::collections::BTreeMap;

use kernel::{Id, Kernel, Value, door_9, door_13};
use model_store::{ModelStore, door_36, door_40};
use reactions_and_clock::Clock;
use write_gate::door_1::{After, By, Call, Content, Given, One, Part, Sent, identifier, submit};
use write_gate::{Answer, Recorded};

use crate::sets::{Error, INSTALLED_APPLICATION, INSTALLED_SET, Sets};

/// The birth package: the first application of every organisation.
const BIRTH_PACKAGE: &str = "uniti-base/birth@v1";
const FOUND: &str = "uniti-base/permissions/found";
pub(crate) const ORGANISATION: &str = "uniti-base/system/Organisation";
/// Owned by the standard's form: an entity is of several concepts (FACT-7).
const TYPE: &str = "standard/type";

/// What the operator gives to found an organisation.
#[derive(Clone, Debug)]
pub struct Founding {
    pub name: String,
    /// An offset, `+07:00` (D-54).
    pub time_zone: String,
    pub founder_name: String,
    pub founder_email: Option<String>,
    /// The address of the installation's own shell.
    pub shell: String,
}

/// The entities of a new organisation.
#[derive(Clone, Debug, PartialEq)]
pub struct Born {
    pub organisation: Id,
    pub founder: Id,
    /// By which the founder registers a first passkey.
    pub invitation: Id,
    pub system: Id,
    pub shell: Id,
    pub recorded: Recorded,
}

/// Why none was born. Nothing is recorded then.
#[derive(Debug)]
pub enum NotBorn {
    /// Only an empty main kernel is born so; a trial, in an empty test
    /// kernel.
    NotEmpty,
    Error(Error),
    /// The write gate did not record the birth.
    Refused(Box<Answer>),
}

impl std::fmt::Display for NotBorn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotBorn::NotEmpty => f.write_str("only an empty main kernel is founded"),
            NotBorn::Error(e) => write!(f, "{e}"),
            NotBorn::Refused(answer) => write!(f, "the birth was not recorded: {answer:?}"),
        }
    }
}

impl std::error::Error for NotBorn {}

impl<E: Into<Error>> From<E> for NotBorn {
    fn from(e: E) -> NotBorn {
        NotBorn::Error(e.into())
    }
}

fn text(s: &str) -> Value {
    Value::Text {
        text: s.to_owned(),
        lang: None,
    }
}

/// Founds an organisation in a kernel just made, whose register it fills:
/// the properties of the birth package, and the time zone.
pub fn found(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
    clock: &Clock,
    founding: &Founding,
) -> Result<Born, NotBorn> {
    born(
        kernel,
        graph,
        sets,
        clock,
        founding,
        door_9::Kind::Main,
        BIRTH_PACKAGE,
    )
}

/// **A trial** (B-13): an organisation founded as in [`found`], in a test
/// kernel just made, with an application that uses what the birth package
/// uses and more — the view module a trial shows. On the local machine
/// only; a main kernel is born with the birth package alone.
pub fn trial(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
    clock: &Clock,
    founding: &Founding,
    application: &str,
) -> Result<Born, NotBorn> {
    born(
        kernel,
        graph,
        sets,
        clock,
        founding,
        door_9::Kind::Test,
        application,
    )
}

fn born(
    kernel: &mut Kernel,
    graph: &ModelStore,
    sets: &Sets<'_>,
    clock: &Clock,
    founding: &Founding,
    kind: door_9::Kind,
    application: &str,
) -> Result<Born, NotBorn> {
    let state = door_13::state(kernel);
    if state.kind != kind || state.last != 0 {
        return Err(NotBorn::NotEmpty);
    }
    let set = sets.compile(application)?;
    let mut properties = vec![door_9::Property {
        address: TYPE.to_owned(),
        many: true,
        searchable: false,
    }];
    for p in door_36::properties(graph, &set)? {
        properties.push(door_9::Property {
            address: p.address,
            many: p.many,
            searchable: p.searchable,
        });
    }
    door_9::register(kernel, &properties)?;
    door_9::correct_zone(kernel, &founding.time_zone)?;

    let unknown = |answer| NotBorn::Refused(Box::new(Answer::Fault(answer)));
    let new = || identifier().map_err(unknown);
    let (organisation, founder) = (new()?, new()?);
    let (invitation, system, shell) = (new()?, new()?, new()?);

    let mut beside = vec![
        Given::statement(&organisation, INSTALLED_APPLICATION, text(application)),
        Given::statement(&organisation, INSTALLED_SET, text(set.as_str())),
    ];
    for (setting, value) in door_40::defaults(graph, &set, ORGANISATION)? {
        let given = Given::written(&organisation, &setting, &value);
        let why = || Error::Installed(format!("the default of {setting} is no value of a fact"));
        beside.push(given.ok_or_else(why)?);
    }

    let entity = |role: &str, id: &Id, given: Vec<(&str, &str)>| {
        let part = |(name, s): (&str, &str)| (name.to_owned(), Part::Value(text(s)));
        let one = One {
            id: Some(id.clone()),
            given: given.into_iter().map(part).collect(),
            ..One::default()
        };
        (role.to_owned(), vec![one])
    };
    let mut who = vec![("founder_name", founding.founder_name.as_str())];
    who.extend(
        founding
            .founder_email
            .as_deref()
            .map(|e| ("founder_email", e)),
    );
    let what = vec![
        ("name", founding.name.as_str()),
        ("time_zone", founding.time_zone.as_str()),
    ];
    let call = Call {
        kind: FOUND.to_owned(),
        valid: None,
        entities: BTreeMap::from([
            entity("organisation", &organisation, what),
            entity("founder", &founder, who),
            entity("invitation", &invitation, Vec::new()),
            entity("system", &system, Vec::new()),
            entity("shell", &shell, vec![("shell", &founding.shell)]),
        ]),
    };
    let birth = Sent {
        actor: founder.clone(),
        task: None,
        approver: None,
        source: "founding".to_owned(),
        request_key: None,
        name: None,
        reason: None,
        confidence: None,
        authority: None,
        attachments: Vec::new(),
        content: Content::Call(call),
    };
    let by = By::Birth { set, beside };
    let mut answers = submit(kernel, graph, sets, clock, &by, &[birth], After::Stop);
    match answers.pop() {
        Some(Answer::Recorded(recorded)) => Ok(Born {
            organisation,
            founder,
            invitation,
            system,
            shell,
            recorded,
        }),
        other => Err(NotBorn::Refused(Box::new(
            other.unwrap_or(Answer::NotTried),
        ))),
    }
}
