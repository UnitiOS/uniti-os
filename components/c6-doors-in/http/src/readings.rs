//! **What reads, behind the doors** (D-198): one place for every door that
//! reads, whoever comes by it. The schema and each answer are the read
//! gate's (C12, doors 1 and 2); here they are asked for, and handed on.

use std::collections::BTreeMap;
use std::time::Instant;

use doors_in_shape::reading::{self as shape, Asks, Head, Reads};
use doors_in_shape::tools::{Acts, Does, FIND, MY_TASK, Names, PROPOSE, READ, SEARCH, Tools, What};
use doors_in_shape::{Code, Refusal, openapi};
use kernel::{AsOf, Id};
use model_store::door_22::{self, Schema};
use model_store::door_23;
use read_gate::door_1::{self as release, Asked, OnBehalf, Page};
use read_gate::{Error, door_2};
use shared::json::Json;
use write_gate::door_4::may_not;

use crate::acting::never;
use crate::session::Reply;
use crate::{Answered, BEAT, BEAT_OF_SEARCH, Behind, LANGUAGE, beat, fault, refused};

/// What the log says where a list is given whole.
const CANNOT_TELL: &str = "the doors: the write gate cannot tell what may not be done";

/// How many a search finds at most (F-60).
const FOUND: usize = 25;

/// Who reads, for whom, and when: once for the whole request (D-355).
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    pub is: &'a Id,
    pub on_behalf: OnBehalf<'a>,
    pub now: i64,
    /// The task they work under, its end, and whom it is for.
    pub task: Option<(&'a Id, i64, &'a Id)>,
}

impl<'a> Reader<'a> {
    /// A person, for themselves.
    pub fn person(who: &'a Id, now: i64) -> Reader<'a> {
        Reader {
            is: who,
            on_behalf: OnBehalf::Themselves,
            now,
            task: None,
        }
    }

    pub fn asks(&self) -> Asked<'a> {
        Asked {
            reader: self.is,
            on_behalf: self.on_behalf,
            now: Some(self.now),
            t: None,
            r: None,
        }
    }
}

/// One door: as a tool of MCP by its name, or, of those that read, over HTTP
/// by its path.
#[derive(Clone, Debug)]
pub(crate) enum Door {
    Concept(String, What),
    Search,
    MyTask,
    /// Of MCP alone, whose list may be too long.
    Find,
    Joint,
    /// A kind of action, proposed; and the joint way to propose one.
    Act(String),
    Propose,
}

/// What there is to read, for one reader.
pub(crate) struct Offered {
    /// The time of reading, written.
    at: String,
    whole: Schema,
    open: Schema,
    acts: Acts,
    names: Names,
    task: bool,
    /// What could not be asked for it, for the operator's log.
    pub failed: Option<&'static str>,
}

impl Offered {
    pub fn tools(&self) -> Tools<'_> {
        Tools {
            names: &self.names,
            open: &self.open,
            acts: &self.acts,
            task: self.task,
            language: LANGUAGE,
        }
    }

    /// The tool of this name. `None`: not there, or closed; which of the two
    /// is told to nobody.
    pub fn called(&self, name: &str) -> Option<Door> {
        Some(match name {
            SEARCH => Door::Search,
            FIND => Door::Find,
            READ => Door::Joint,
            MY_TASK if self.task => Door::MyTask,
            PROPOSE if self.task => Door::Propose,
            name => {
                let (address, does) = self.tools().called(name)?;
                match does {
                    Does::Reads(what) => Door::Concept(address.to_owned(), what),
                    Does::Acts => Door::Act(address.to_owned()),
                }
            }
        })
    }

    /// Whether one of these is of the concept, or of one below it.
    fn is_a(&self, concepts: &[String], concept: &str) -> bool {
        let mut of = concepts.iter().filter_map(|c| self.whole.concepts.get(c));
        of.any(|c| c.above.iter().any(|a| a == concept))
    }

    fn title(&self, concept: &str) -> Vec<String> {
        let of = self.open.concepts.get(concept);
        of.and_then(|c| c.title.clone()).into_iter().collect()
    }

    /// What names each entity that may hold this property.
    fn titles_with(&self, property: &str) -> Vec<String> {
        let of = self.open.concepts.values();
        let of = of.filter(|c| c.properties.contains_key(property));
        let mut titles: Vec<String> = of.filter_map(|c| c.title.clone()).collect();
        titles.sort();
        titles.dedup();
        titles
    }

    /// How many cells an entity of this concept has, where these are named.
    fn cells(&self, concept: &str, named: Option<&[String]>) -> usize {
        let of = self.open.concepts.iter();
        let of = of.filter(|(a, _)| self.is_a(std::slice::from_ref(*a), concept));
        let most = || of.map(|(_, c)| c.properties.len()).max().unwrap_or(0);
        named.map_or_else(most, <[String]>::len)
    }

    /// The properties by which one of these may be referred to.
    fn referring(&self, concepts: &[String]) -> Vec<&str> {
        let of = concepts.iter().filter_map(|c| self.open.concepts.get(c));
        let mut all: Vec<&str> = of.flat_map(|c| &c.referring).map(String::as_str).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
}

/// A list, in the form it is lent in.
fn lent(of: &[String]) -> Vec<&str> {
    of.iter().map(String::as_str).collect()
}

/// The kinds that stand in no list of this reader's: those of nobody's, and
/// what the write gate says of them, whose reasons go no further. Where it
/// cannot tell, nothing more is left out, for the list is no guard (F-96);
/// and the operator's log says so, but not of whom.
fn unlisted<Why, E>(
    refused: &Result<BTreeMap<String, Why>, E>,
) -> (Vec<&str>, Option<&'static str>) {
    let failed = refused.is_err().then_some(CANNOT_TELL);
    let refused = refused.iter().flat_map(BTreeMap::keys);
    let of_nobody = never().into_iter();
    (
        of_nobody.chain(refused.map(String::as_str)).collect(),
        failed,
    )
}

fn not_there() -> Answered {
    (shape::not_there(), None)
}

/// Why nothing is read at all: never told as "not there", but for what is
/// not for an agent. An agent whose task no longer stands is told what the
/// door would tell it.
fn unanswered(why: &Error, request: u64) -> Answered {
    match why {
        Error::TaskLife => {
            let why = "this is not recognised, or no longer";
            refused(Code::NotRecognised, why, request)
        }
        Error::Agent => not_there(),
        _ => fault("reading: the read gate", request),
    }
}

impl Behind<'_> {
    /// The schema of the doors for this reader, of the set installed now.
    ///
    /// # Errors
    /// What they are told instead.
    pub fn offered(&self, by: &Reader<'_>, request: u64) -> Result<Offered, Answered> {
        self.all_offered(by, by.task.is_some(), request)
    }

    /// `acts`: with the kinds of action, which a door that reads is not asked
    /// for.
    fn all_offered(&self, by: &Reader<'_>, acts: bool, request: u64) -> Result<Offered, Answered> {
        let o = &self.opened;
        let (at, from) = ((&o.kernel, o.graph), (&o.sets, &o.clock));
        let not = |why: Error| unanswered(&why, request);
        let model = release::model(at, from, &by.asks(), &[]).map_err(not)?;
        let (Some(set), Some(time)) = (model.set, model.at) else {
            return Err(fault("reading: nothing is installed", request));
        };
        let whole = door_22::schema(o.graph, &set);
        let whole = whole.map_err(|_| fault("reading: the graph", request))?;
        let open = door_2::schema(at, from, &by.asks(), &whole).map_err(not)?;
        let mut failed = None;
        let acts = match acts {
            false => Acts::default(),
            true => {
                let kinds = door_23::kinds(o.graph, &set);
                let kinds = kinds.map_err(|_| fault("the doors: the graph", request))?;
                // What is personal is open to the person an agent works for.
                let person = by.task.map(|(_, _, person)| {
                    let asks = Reader::person(person, by.now).asks();
                    door_2::schema(at, from, &asks, &whole)
                });
                let person = person.transpose().map_err(not)?;
                let task = by.task.map(|(task, _, _)| task);
                // What they surely may not do is not offered (F-96). Asked
                // anew each time, for it follows what is recorded, and only of
                // a login that stands, as was asked above.
                let refused = may_not(&o.kernel, o.graph, &o.sets, &o.clock, (by.is, task));
                let (unlisted, cannot_tell) = unlisted(&refused);
                failed = cannot_tell;
                Acts::of(kinds, (&open, person.as_ref()), &unlisted)
            }
        };
        Ok(Offered {
            at: time,
            names: Names::of(&open, &acts),
            acts,
            whole,
            open,
            task: by.task.is_some(),
            failed,
        })
    }

    /// What is read at one door, whoever comes and by which protocol (B-36).
    pub fn reading(
        &mut self,
        by: &Reader<'_>,
        (offered, door): (&Offered, &Door),
        given: Result<&Json, &Refusal>,
        request: u64,
    ) -> Answered {
        let wrong = |r: &Refusal| (doors_in_shape::refused(r, request), None);
        let given = match given {
            Ok(given) => given,
            Err(r) => return wrong(r),
        };
        let tools = offered.tools();
        let mut of = |concept: &str, what, given: &Json| match tools.open(concept, what) {
            true => self.read(by, offered, (concept, what), given, request),
            false => Ok(not_there()),
        };
        let done = match door {
            Door::Concept(concept, what) => of(concept, *what, given),
            Door::Joint => {
                shape::joint(given).and_then(|(concept, what, with)| of(&concept, what, &with))
            }
            Door::Find => shape::finds(given).map(|f| ((200, tools.found(&f)), None)),
            Door::Search => self.search(by, offered, given, request),
            Door::MyTask => self.my_task(by, offered, given, request),
            // Asked where an agent comes in, and by no reader.
            Door::Act(_) | Door::Propose => Ok(not_there()),
        };
        done.unwrap_or_else(|r| wrong(&r))
    }

    /// The same over HTTP.
    pub fn reads(&mut self, by: &Reader<'_>, door: &Door, body: &[u8], request: u64) -> Reply {
        let given = doors_in_shape::given(body);
        // Once it is read, as a page.
        let began = Instant::now();
        let answered = match self.offered(by, request) {
            Ok(offered) => self.reading(by, (&offered, door), given.as_ref(), request),
            Err(why) => why,
        };
        let of = match door {
            Door::Search => BEAT_OF_SEARCH,
            _ => BEAT,
        };
        let held = Some(began + beat(of, began.elapsed()));
        Reply {
            held,
            ..answered.into()
        }
    }

    /// The doors that read, as this reader may ask them, in one document.
    pub fn described(
        &mut self,
        by: &Reader<'_>,
        (build, session): (&str, &str),
        request: u64,
    ) -> Reply {
        let began = Instant::now();
        let mut written = None;
        let answered = match self.all_offered(by, true, request) {
            Ok(offered) => {
                written = Some(openapi::document(&offered.tools(), build, session));
                ((200, Json::Object(Vec::new())), offered.failed)
            }
            Err(why) => why,
        };
        let held = Some(began + beat(BEAT, began.elapsed()));
        Reply {
            held,
            written,
            ..answered.into()
        }
    }

    /// One reading of a concept that is open to the reader.
    fn read(
        &mut self,
        by: &Reader<'_>,
        offered: &Offered,
        (concept, what): (&str, What),
        given: &Json,
        request: u64,
    ) -> Result<Answered, Refusal> {
        let Reads {
            asks,
            properties,
            at: points,
        } = shape::reads(what, given)?;
        let known = points.known.as_ref();
        if known.is_some_and(|(_, k)| *k > by.now) {
            return Err(shape::in_future());
        }
        let head = Head {
            valid: points.valid.as_ref().map_or(&offered.at, |t| t.as_str()),
            known: known.map_or(&offered.at, |(k, _)| k),
            now: points.valid.is_none() && known.is_none(),
            request,
        };
        let asked = Asked {
            t: points.valid.as_ref(),
            r: known.map(|(_, k)| AsOf::Instant(*k)),
            ..by.asks()
        };
        let o = &mut self.opened;
        let (at, from) = ((&o.kernel, o.graph), (&o.sets, &o.clock));
        let releases = &mut o.releases;
        let named = properties.as_deref().map(lent);
        let told = match asks {
            Asks::Read { entity } => {
                let found = release::one(at, from, releases, &asked, &entity, named.as_deref());
                found.map(|found| {
                    let of = found.of.as_ref();
                    let of = of.filter(|e| offered.is_a(&e.concepts, concept));
                    of.map(|e| head.one(e, found.scope))
                })
            }
            Asks::List { part } => {
                let page = Page {
                    after: part.after.as_ref(),
                    most: part.page(offered.cells(concept, properties.as_deref()))?,
                };
                let of = (concept, named.as_deref());
                let found = release::list(at, from, releases, &asked, of, page);
                found.map(|found| Some(head.list(&found, true)))
            }
            Asks::Referring {
                entity,
                by: one,
                part,
            } => {
                let is = release::one(at, from, releases, &asked, &entity, Some(&[]));
                let is = match is.map(|found| found.of) {
                    Ok(Some(e)) if offered.is_a(&e.concepts, concept) => e.concepts,
                    Ok(_) => return Ok(not_there()),
                    Err(why) => return Ok(unanswered(&why, request)),
                };
                let mut by = offered.referring(&is);
                if let Some(one) = &one {
                    by.retain(|p| p == one);
                    if by.is_empty() {
                        return Ok(not_there());
                    }
                }
                let of_each = |p: &&str| match &properties {
                    Some(named) => named.clone(),
                    None => offered.titles_with(p),
                };
                let of_each: Vec<Vec<String>> = by.iter().map(of_each).collect();
                let of_each: Vec<Vec<&str>> = of_each.iter().map(|p| lent(p)).collect();
                let asks = by.iter().zip(&of_each).map(|(p, of)| (*p, &of[..]));
                let asks: Vec<(&str, &[&str])> = asks.collect();
                let cells = of_each.iter().map(|of| of.len().max(1)).sum();
                let page = Page {
                    after: part.after.as_ref(),
                    most: part.page(cells)?,
                };
                let of = (&entity, &asks[..]);
                let found = release::referring(at, from, releases, &asked, of, page);
                found.map(|found| {
                    let of: Vec<_> = by.into_iter().zip(found).collect();
                    Some(head.referring(&entity, &of))
                })
            }
        };
        Ok(match told {
            Ok(Some(told)) => ((200, told), None),
            Ok(None) => not_there(),
            Err(why) => unanswered(&why, request),
        })
    }

    /// The task of the login, and no other, whatever is sent (F-72).
    fn my_task(
        &mut self,
        by: &Reader<'_>,
        offered: &Offered,
        given: &Json,
        request: u64,
    ) -> Result<Answered, Refusal> {
        shape::nothing(given)?;
        let Some((task, until, _)) = by.task else {
            return Ok(not_there());
        };
        let o = &mut self.opened;
        let (at, from) = ((&o.kernel, o.graph), (&o.sets, &o.clock));
        let found = release::one(at, from, &mut o.releases, &by.asks(), task, None);
        let head = Head {
            valid: &offered.at,
            known: &offered.at,
            now: true,
            request,
        };
        Ok(match found {
            Ok(found) => {
                let told = head.my_task(found.of.as_ref(), (until, by.now));
                ((200, told), None)
            }
            Err(why) => unanswered(&why, request),
        })
    }

    /// As things are now alone (F-60, 1).
    fn search(
        &mut self,
        by: &Reader<'_>,
        offered: &Offered,
        given: &Json,
        request: u64,
    ) -> Result<Answered, Refusal> {
        let asks = shape::searches(given)?;
        if !offered.tools().open(&asks.concept, What::List) {
            return Ok(not_there());
        }
        let named = asks.properties;
        let named = named.unwrap_or_else(|| offered.title(&asks.concept));
        let o = &mut self.opened;
        let (at, from) = ((&o.kernel, o.graph), (&o.sets, &o.clock));
        let of = (asks.concept.as_str(), &lent(&named)[..]);
        let what = (asks.text.as_str(), FOUND);
        let found = release::search(at, from, &mut o.releases, &by.asks(), of, what);
        let head = Head {
            valid: &offered.at,
            known: &offered.at,
            now: true,
            request,
        };
        Ok(match found {
            Ok(found) => ((200, head.list(&found, false)), None),
            Err(why) => unanswered(&why, request),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_the_gate_cannot_tell_nothing_more_is_left_out() {
        let kind = "demo/boat-hire/record_boat";
        let refused = Ok::<_, ()>(BTreeMap::from([(kind.to_owned(), "why")]));
        let of_nobody = never();
        let without = [&of_nobody[..], &[kind]].concat();
        assert_eq!(unlisted(&refused), (without, None));
        let fault = Err::<BTreeMap<_, ()>, _>("a fault");
        assert_eq!(unlisted(&fault), (of_nobody, Some(CANNOT_TELL)));
    }
}
