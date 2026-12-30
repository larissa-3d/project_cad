//! Turning a sketch's areas into matter, or taking matter away, by a prism
//! along the plane's normal; and what every step of matter shares with the
//! sweep around an axis, in `revolution.rs`.

use glam::{DVec2, DVec3};
use larissa_sketch::{Area, Region, Sketch};
use larissa_solid::profile::{Frame, Profile};
use larissa_solid::{Body, Declined};

use crate::broken::Broken;
use crate::formula::Formula;
use crate::handing_over::{Handed, Tool};
use crate::history::{ExtrusionMode, Operation};
use crate::nothing_raised::raises;
use crate::profile::profile;
use crate::state::PartState;

impl PartState {
    /// Raises a step of matter, or cuts it, noting the faces of the part it
    /// made under the number of the operation replayed: a tool's faces are
    /// numbered above the part's, so they are the ones numbered from where
    /// the part's ended. Noted even when the step made nothing, so that every
    /// step of matter has its note.
    pub(crate) fn raising(&mut self, raise: impl FnOnce(&mut Self)) {
        let from = self.body.faces_end();
        raise(self);
        self.made
            .push((self.replaying, from..self.body.faces_end()));
    }

    /// The faces the part still holds of those the step of matter of that
    /// number made, and the pieces a later cut parted from them, which answer
    /// to numbers of their own: a cut makes none of the pieces it leaves of
    /// another step's face.
    pub(crate) fn faces_made(&self, step: u32) -> Vec<usize> {
        let made = self.made.iter().find(|(number, _)| *number == step);
        made.map_or_else(Vec::new, |(_, made)| {
            let root = |piece: usize| {
                std::iter::successors(Some(piece), |&face| self.body.parted_from(face))
                    .last()
                    .unwrap_or(piece)
            };
            // Walked number by number, which holds only while `profile` hands
            // exact runs: on the flats, an exact body's pieces would carry the
            // count past 2^31 and stretch the range with it.
            made.clone()
                .filter(|face| self.body.has_face(*face))
                .chain(
                    self.body
                        .pieces()
                        .into_iter()
                        .filter(|&piece| made.contains(&root(piece))),
                )
                .collect()
        })
    }

    /// Joins a tool to the part, or takes it out. A step the kernel declines
    /// leaves the part as it was; one it built though it reads it unstably is
    /// noted with its lean. The tool's own pieces stand square or along each
    /// other, and are not read.
    pub(crate) fn combine(&mut self, tool: Body, mode: ExtrusionMode) -> Result<(), Declined> {
        if tool.is_empty() {
            return Ok(());
        }
        self.body = match mode {
            ExtrusionMode::Add => self.body.union(&tool),
            ExtrusionMode::Cut => self.body.difference(&tool),
        }?;
        if let Some(unstable) = self.body.unstable() {
            self.unstable.insert(self.replaying, unstable);
        }
        Ok(())
    }

    /// Turns the chosen areas of a sketch into a prism and joins it to the
    /// part, or takes it out.
    ///
    /// Every area is turned into matter first and the lot is applied in one go:
    /// two areas extruded together must behave as one shape, not as two that
    /// happen to be cut one after the other.
    pub(crate) fn extrude(
        &mut self,
        index: usize,
        areas: &[Area],
        distance: &Formula,
        mode: ExtrusionMode,
    ) {
        let Some(distance) = self.size(distance, raises) else {
            return;
        };
        self.fix_a_unit_at_a_millimetre();
        let handed = self.handed_over(index, areas, None);
        let far = distance / self.scale();
        self.make(handed.iter().map(|handed| Prism::of(handed, far)), mode);
    }

    /// The matter a step would raise or take away, alone: the same for an
    /// addition and a cut, neither joined to the part nor cut from it, and
    /// nothing noted. Nothing for a size that raises nothing, or a tool the
    /// kernel declines.
    pub(crate) fn tool_of(&self, operation: &Operation) -> Option<Body> {
        match operation {
            Operation::Extrude {
                sketch,
                areas,
                distance,
                ..
            } => self.raised_tool(*sketch, areas, distance),
            Operation::Revolve {
                sketch,
                areas,
                axis,
                angle,
                ..
            } => self.turned_tool(*sketch, areas, *axis, angle),
            _ => None,
        }
    }

    /// The matter an extrusion would raise, alone, with nothing noted.
    fn raised_tool(&self, index: usize, areas: &[Area], distance: &Formula) -> Option<Body> {
        let distance = distance
            .value(&self.values)
            .filter(|travel| raises(*travel))?;
        // The scale is read as a step fixes it: a unit at a millimetre when
        // the part has none yet.
        let far = distance / self.scale();
        let handed = self.handed_over(index, areas, None);
        (handed.iter()).find_map(|handed| Prism::of(handed, far).tool(&self.body).ok())
    }

    /// A step the kernel declined: broken, named among the declined ones with
    /// the reason it gave, and counted past the numbers it would have given its
    /// faces, so that the steps after it number theirs as if it had stood.
    pub(crate) fn declined_with(&mut self, reason: Declined, count_past: impl FnOnce(&mut Body)) {
        self.broke(Broken::Operation(self.replaying));
        self.declined.insert(self.replaying, reason);
        count_past(&mut self.body);
    }

    /// The areas of a drawing these places fall in, each named by the curves
    /// that bound it.
    ///
    /// This is what a click means, and it is worked out at the moment of the
    /// click and never again: snapping and what lies under the cursor depend
    /// on the view at the time, the same reason `PointRef` records the point
    /// a click landed on.
    pub fn areas_at(&self, sketch: usize, places: &[DVec2]) -> Vec<Area> {
        let Some(drawing) = self.sketches.get(sketch) else {
            return Vec::new();
        };
        let regions = drawing.shared_regions();
        places
            .iter()
            .filter_map(|place| {
                let rank = larissa_sketch::area_under(&regions, *place)?;
                Some(Area::of(&regions[rank], *place))
            })
            .collect()
    }
}

/// What a raise is built from: the areas it stands on, with their triangles,
/// and the way it travels.
struct Prism<'a> {
    handed: &'a Handed,
    triangles: Vec<Vec<[DVec2; 3]>>,
    frame: Frame,
    travel: DVec3,
}

impl<'a> Prism<'a> {
    fn of(handed: &'a Handed, far: f64) -> Self {
        Self {
            triangles: handed.areas.iter().map(Region::face_triangles).collect(),
            frame: frame_of(&handed.drawing),
            travel: handed.drawing.plane.normal() * far,
            handed,
        }
    }

    fn profiles(&self) -> impl Iterator<Item = Profile<'_>> {
        (self.handed.areas.iter().zip(&self.triangles))
            .map(|(region, triangles)| profile(region, triangles))
    }
}

impl Tool for Prism<'_> {
    fn lost(&self) -> bool {
        self.handed.lost
    }

    /// Every area raised against the part's matter and joined into one tool.
    fn tool(&self, part: &Body) -> Result<Body, Declined> {
        self.profiles().try_fold(Body::default(), |tool, profile| {
            tool.union(&part.tool_raised(&profile, self.frame, self.travel)?)
        })
    }

    fn count_past(&self, body: &mut Body) {
        self.profiles()
            .for_each(|profile| body.count_past(&profile));
    }
}

/// The frame a sketch's areas stand in, for the kernels.
pub(crate) fn frame_of(sketch: &Sketch) -> Frame {
    Frame {
        origin: sketch.plane.origin,
        u: sketch.plane.u,
        v: sketch.plane.v,
    }
}
