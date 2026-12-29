//! A point taken somewhere else, as a drag of it does.

use larissa_part::dragging::{PointDrag, can_take, group_operation, pull_of, reshaped};
use larissa_part::{Files, Operation, PointRef};
use larissa_sketch::{Constraint, Element, PointId, Sketch, SnapSettings, Support};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Carried;
use crate::attempt::Attempt;
use crate::gone;
use crate::measures::to_units;
use crate::names;
use crate::place::{FALLS_ON, Landing, Place};
use crate::refusal::Refusal;
use crate::report::{Note, Report};
use crate::session::Session;

/// Moves a point, and the drawing settles around it. A point held on a curve slides along it towards the place, unless let_go pulls it off. A place that falls on another point joins it, and one on a curve is held by it. A point held at the middle of a line carries the line, and the centre of an arc or of an ellipse carries the curve. When what holds the point keeps it from the place, a note `landed_elsewhere` says where it stands.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MovePoint {
    /// The number of the sketch.
    sketch: u32,
    /// The name of the point, such as "point 4". The origin does not move.
    point: String,
    to: Place,
    /// Whether to pull the point off what holds it. It is then held by nothing where it lands. The middle of a line is not let go of, which a note `still_held` says: erase that rule instead.
    #[serde(default)]
    let_go: bool,
}

const NO_GRID: SnapSettings = SnapSettings {
    point_reach: 0.0,
    curve_reach: 0.0,
    grid_step: None,
    grid_reach: 0.0,
};

impl Carried for MovePoint {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let sketch = names::sketch(document, self.sketch)?;
            let before = document.sketches()[sketch].clone();
            let point = names::point(&before, &self.point)?;
            if before.is_origin(point) {
                return Err(Refusal::OriginStays);
            }
            let to = self.to.landing(document, sketch)?;
            let reach = to_units(document, FALLS_ON);
            if !self.let_go && before.point(point).distance(to.at()) <= reach {
                return Err(Refusal::NothingMoved(called(point)));
            }
            let scale = document.scale();
            let hangs = before.grip_of(point).from_afar && !self.let_go;
            if hangs || !can_take(&before, point, self.let_go, scale) {
                return Err(self.held_back(&before, point));
            }
            let written = match before.carried_with_centre(point) {
                Some(group) => {
                    self.with_its_curve((sketch, &before), (point, group), &to, scale)?
                }
                None => self.alone((sketch, &before), point, &to, (reach, scale))?,
            };
            let joined = match &written {
                Operation::MovePoint { merged_into, .. } => *merged_into,
                _ => None,
            };
            attempt.apply(written)?;
            match joined {
                Some(kept) => joined_to(attempt, (sketch, &before), point, kept),
                None => {
                    let mut report = Report::answering(json!({ "moved": called(point) }));
                    report.notes = landed_elsewhere(attempt, sketch, &[(point, to.at())]);
                    if self.let_go {
                        report
                            .notes
                            .extend(still_at_a_middle(attempt, sketch, point));
                    }
                    Ok(report)
                }
            }
        })
    }
}

impl MovePoint {
    fn held_back(&self, drawing: &Sketch, point: PointId) -> Refusal {
        match self.let_go || drawing.holds_on(point).is_empty() {
            true => Refusal::CannotGo(called(point)),
            false => Refusal::HeldStill(called(point)),
        }
    }

    /// The centre of a curve carries it whole, and so joins nothing and is held
    /// on nothing.
    fn with_its_curve(
        &self,
        (index, before): (usize, &Sketch),
        (point, group): (PointId, Vec<PointId>),
        to: &Landing,
        scale: f64,
    ) -> Result<Operation, Refusal> {
        if self.let_go || self.to.says_what_is_there() {
            return Err(Refusal::CarriesItsCurve(called(point)));
        }
        let by = to.at() - before.point(point);
        let mut settled = before.clone();
        settled.move_together(&group, by, scale);
        group_operation((index, before), &settled, group, by)
            .ok_or_else(|| self.held_back(before, point))
    }

    fn alone(
        &self,
        (index, before): (usize, &Sketch),
        point: PointId,
        to: &Landing,
        (reach, scale): (f64, f64),
    ) -> Result<Operation, Refusal> {
        let named_holds: &[Support] = match &to.refers_to {
            PointRef::Held { on, .. } if self.to.says_what_is_there() => on,
            _ => &[],
        };
        if self.let_go && (self.to.asks_to_be_held() || !named_holds.is_empty()) {
            return Err(Refusal::LetGoHolds);
        }
        let pull = pull_of(before, point, self.let_go, scale);
        let landing = pull.landing(before, to.at(), to.at(), self.let_go, &NO_GRID);
        let drag = PointDrag {
            sketch: before,
            index,
            point,
            pull: &pull,
            letting_go: self.let_go,
            scale,
        };
        let settled = drag.settled(landing);
        let mut written = drag.dropped(&settled, landing, reach);
        let (joined, held) = match &mut written {
            Some(Operation::MovePoint {
                merged_into, on, ..
            }) => {
                if !named_holds.is_empty() {
                    on.retain(|support| named_holds.contains(support));
                }
                (merged_into.is_some(), on.clone())
            }
            _ => (false, Vec::new()),
        };
        let stays = before.point(point).distance(landing) <= reach;
        let let_off = self.let_go && !before.holds_on(point).is_empty();
        if !joined && held.is_empty() {
            match (stays, reshaped(before, &settled)) {
                (true, _) if !let_off => return Err(Refusal::NothingMoved(called(point))),
                (false, false) => return Err(self.held_back(before, point)),
                _ => {}
            }
        }
        let other = matches!(&to.refers_to, PointRef::Existing(other) if *other != point);
        let was_held = before.holds_on(point);
        let missed = named_holds
            .iter()
            .any(|named| !held.contains(named) && !was_held.contains(named));
        if missed || (other && self.to.says_what_is_there() && !joined) {
            return Err(self.held_back(before, point));
        }
        written.ok_or_else(|| self.held_back(before, point))
    }
}

fn called(point: PointId) -> String {
    names::of_element(Element::Point(point))
}

fn joined_to(
    attempt: &Attempt<'_>,
    (sketch, before): (usize, &Sketch),
    point: PointId,
    kept: PointId,
) -> Result<Report, Refusal> {
    let after = &attempt.document().sketches()[sketch];
    let (moved, joined) = (called(point), called(kept));
    if after.is_drawn(Element::Point(point)) {
        return Err(Refusal::CannotGo(moved));
    }
    let names = gone::besides(std::slice::from_ref(&moved), before, after, |name| {
        match name == moved {
            true => joined.clone(),
            false => name,
        }
    });
    let mut report = Report::answering(json!({ "moved": moved, "joined": joined }));
    if !names.is_empty() {
        report.notes.push(Note::AlsoErased { names });
    }
    Ok(report)
}

/// What `let_go` leaves: the key that pulls a point off what holds it never
/// takes it off the middle of a line, and the line goes with it.
fn still_at_a_middle(attempt: &Attempt<'_>, sketch: usize, moved: PointId) -> Option<Note> {
    let after = &attempt.document().sketches()[sketch];
    let rank = after
        .constraints()
        .iter()
        .position(|rule| matches!(rule, Constraint::Midpoint { point, .. } if *point == moved))?;
    Some(Note::StillHeld {
        point: called(moved),
        rule: names::of_rule(rank),
    })
}

/// A note for each point that does not stand at the place it was asked at.
pub(super) fn landed_elsewhere(
    attempt: &Attempt<'_>,
    sketch: usize,
    asked: &[(PointId, glam::DVec2)],
) -> Vec<Note> {
    let document = attempt.document();
    let (after, scale) = (&document.sketches()[sketch], document.scale());
    asked
        .iter()
        .map(|(point, place)| (*point, after.point(*point), *place))
        .filter(|(_, stands, place)| stands.distance(*place) > to_units(document, FALLS_ON))
        .map(|(point, stands, _)| Note::LandedElsewhere {
            point: called(point),
            x: stands.x * scale,
            y: stands.y * scale,
        })
        .collect()
}
