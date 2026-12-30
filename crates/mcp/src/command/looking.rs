//! Looking at the part: as a text that names everything, and as pictures with
//! the same names written on them. Neither changes anything.

use larissa_part::PartDocument;
use larissa_sketch::{Element, Sketch};
use larissa_solid::Body;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Carried;

mod listed;

use crate::body_names;
use crate::describing;
use crate::names;
use crate::not_shown::NotShown;
use crate::pictures::{Asked, Named, Pictures, Shown, Taken, Thing, View};
use crate::refusal::Refusal;
use crate::report::Report;
use crate::workplace::Workplace;

/// Tells the whole part in one short text, a line for each thing, and changes nothing: the best way to start on a part, or to look at it again after a change. In order: its steps, with those undone, broken or not built; its variables; its sketches, how each lies and what holds its dimensions; the matter, its volume and size; its faces, each with its kind, a place on it, its normal, its area and the step that made it; its edges, each with its two ends, its length and the faces it lies between. Millimetres and degrees. Every name in it is one the commands take, and those of the faces and edges are of the part as it stands now, or just after the step held, the later ones being marked `later`. Of a part of hundreds of faces it says how many are left out. For more: describe_sketch gives the points, lines and rules of a sketch, describe_body the corners.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadPart {}

impl Carried for ReadPart {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|read| Ok(Report::answering(Value::String(describing::told(read)))))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum NamedKind {
    Faces,
    Edges,
    Corners,
    /// Those of the one sketch given.
    Dimensions,
}

/// Shows the part in pictures, with the names the commands take written on them, and changes nothing. A name is written only where the thing is seen in that view, a line leading to it when it does not stand on it. Answers `views`, one for each picture: which `view` it is, the names `written` on it, those `hidden` there, behind the matter or seen end on, those `left_off` for want of room, which `only` or fewer `names` bring out, and those `not_drawn`, which this picture could not show. Past 150 names of a kind in a view the rest is counted in `more`, by list then by kind. A sketch made into matter is drawn only when it is given; `sketches_not_drawn` names the others. The pictures come after, each announced by its view. To make sure of a name before using it, give it in `only`: it is lit, and alone.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LookAtPart {
    /// Whence to look, a picture for each. Left out, all four.
    views: Option<Vec<View>>,
    /// Which kinds of names to write; an empty list writes none. Left out, the faces and the edges, or the dimensions when a sketch is given.
    names: Option<Vec<NamedKind>>,
    /// Writes just these names and lights what they are of: ["edge 7", "face 2"]. "dimension 1" goes with sketch. Not with names.
    only: Option<Vec<String>>,
    /// The number of the sketch whose dimensions are meant. It is drawn whole over the matter, with no name when `names` is empty.
    sketch: Option<u32>,
}

impl Carried for LookAtPart {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look_with(|read, pictures| self.shown(&read.here, pictures))
    }
}

impl LookAtPart {
    fn shown(self, part: &PartDocument, pictures: &mut dyn Pictures) -> Result<Report, Refusal> {
        let views = once_each(self.views.clone().unwrap_or(View::ALL.to_vec()));
        if views.is_empty() {
            return Err(NotShown::NoView.into());
        }
        let sketch = self
            .sketch
            .map(|number| names::sketch(part, number))
            .transpose()?;
        let names = self.named(part, sketch)?;
        if !shows_something(part) {
            return Err(NotShown::NothingToSee.into());
        }
        let in_matter = part.sketches_in_matter();
        let is_later = |rank: usize| {
            let step = part.step_of_sketch(rank);
            step.is_some_and(|step| part.comes_later(step))
        };
        let (not_drawn, sketches): (Vec<usize>, Vec<usize>) = names::standing_sketches(part)
            .filter(|rank| Some(*rank) != sketch && !is_later(*rank))
            .partition(|rank| in_matter.contains(rank));
        let asked = Asked {
            part,
            views,
            names,
            sketch,
            sketches,
            lit: self.only.is_some(),
        };
        let taken = pictures.take(&asked).map_err(NotShown::from)?;
        let mut answer = json!({ "views": taken.iter().map(listed::told).collect::<Vec<_>>() });
        if !not_drawn.is_empty() {
            let named = not_drawn
                .into_iter()
                .flat_map(|rank| names::of_sketch(part, rank));
            answer["sketches_not_drawn"] = named.collect();
        }
        let mut report = Report::answering(answer);
        report.pictures = taken
            .into_iter()
            .map(|Taken { view, png, .. }| Shown { view, png })
            .collect();
        Ok(report)
    }

    fn named(&self, part: &PartDocument, sketch: Option<usize>) -> Result<Vec<Named>, Refusal> {
        if sketch.is_some() && !self.goes_with_a_sketch() {
            return Err(NotShown::SketchForNothing.into());
        }
        match (&self.only, &self.names) {
            (Some(_), Some(_)) => Err(NotShown::OnlyOrNames.into()),
            (Some(only), None) if only.is_empty() => Err(NotShown::NothingPicked.into()),
            (Some(only), None) => once_each(only.clone())
                .into_iter()
                .map(|name| the_one_called(part, sketch, name))
                .collect(),
            (None, Some(kinds)) => of_kinds(part, sketch, &once_each(kinds.clone())),
            (None, None) if sketch.is_some() => of_kinds(part, sketch, &[NamedKind::Dimensions]),
            (None, None) => of_kinds(part, None, &[NamedKind::Faces, NamedKind::Edges]),
        }
    }

    /// Whether what is to be written leaves a sketch something to mean: its
    /// dimensions, or itself alone where no name is asked.
    fn goes_with_a_sketch(&self) -> bool {
        let is_a_dimension = |name: &String| {
            names::kind_and_number(name).is_some_and(|(kind, _)| kind == "dimension")
        };
        let only = self.only.as_deref().unwrap_or_default();
        let kinds = self.names.as_deref().unwrap_or_default();
        (only.is_empty() || only.iter().any(is_a_dimension))
            && (kinds.is_empty() || kinds.contains(&NamedKind::Dimensions))
    }
}

/// A list with each of its items once, where it comes first.
fn once_each<T: PartialEq>(list: Vec<T>) -> Vec<T> {
    let mut kept = Vec::with_capacity(list.len());
    for item in list {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    kept
}

/// A point alone is not drawn on a picture.
fn shows_something(part: &PartDocument) -> bool {
    let is_drawn =
        |sketch: &Sketch| names::drawn(sketch).any(|element| !matches!(element, Element::Point(_)));
    part.bodies().iter().any(|body| !body.is_empty()) || part.sketches().iter().any(is_drawn)
}

fn the_one_called(
    part: &PartDocument,
    sketch: Option<usize>,
    name: String,
) -> Result<Named, Refusal> {
    let thing = match names::kind_and_number(&name) {
        Some(("dimension", _)) => {
            let sketch = sketch.ok_or(NotShown::NoSketchSaid)?;
            let target = names::dimension(&part.sketches()[sketch], &name)?;
            Thing::Dimension { sketch, target }
        }
        Some(("face" | "edge" | "corner", _)) => body_names::thing(part.bodies(), &name)?,
        _ => return Err(NotShown::NotWritten(name).into()),
    };
    Ok(Named { name, thing })
}

/// The names of those kinds, one kind after the other, each in the order of its
/// numbers.
fn of_kinds(
    part: &PartDocument,
    sketch: Option<usize>,
    kinds: &[NamedKind],
) -> Result<Vec<Named>, Refusal> {
    let bodies = part.bodies();
    let mut named = Vec::new();
    for kind in kinds {
        match kind {
            NamedKind::Faces => named.extend(numbered(
                body_names::of_face,
                each(bodies, Body::faces, |body, face| Thing::Face { body, face }),
            )),
            NamedKind::Edges => named.extend(numbered(
                body_names::of_edge,
                each(bodies, Body::edge_names, |body, edge| Thing::Edge {
                    body,
                    edge,
                }),
            )),
            NamedKind::Corners => named.extend(numbered(
                body_names::of_corner,
                each(bodies, body_names::corners, |body, corner| Thing::Corner {
                    body,
                    corner: corner.name,
                }),
            )),
            NamedKind::Dimensions => {
                let sketch = sketch.ok_or(NotShown::NoSketchSaid)?;
                let dimensions = part.sketches()[sketch].dimensions().iter();
                named.extend(numbered(
                    names::of_dimension,
                    dimensions.map(|laid| Thing::Dimension {
                        sketch,
                        target: laid.target,
                    }),
                ));
            }
        }
    }
    Ok(named)
}

/// What each body lists, as things of that body: the names run on from one body
/// to the next.
fn each<'a, T>(
    bodies: &'a [Body],
    listed: impl Fn(&Body) -> Vec<T> + 'a,
    thing: impl Fn(usize, T) -> Thing + Copy + 'a,
) -> impl Iterator<Item = Thing> + 'a
where
    T: 'a,
{
    bodies
        .iter()
        .enumerate()
        .flat_map(move |(body, of)| listed(of).into_iter().map(move |found| thing(body, found)))
}

fn numbered(
    called: fn(usize) -> String,
    things: impl Iterator<Item = Thing>,
) -> impl Iterator<Item = Named> {
    things.enumerate().map(move |(rank, thing)| Named {
        name: called(rank),
        thing,
    })
}
