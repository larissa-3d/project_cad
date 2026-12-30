//! Turning a sketch's areas around an axis lying in its plane, into matter or
//! matter taken away.

use glam::DVec2;
use larissa_sketch::{Area, Region, Sketch};
use larissa_solid::profile::{Frame, Profile};
use larissa_solid::turning::{Axis, Lie, Turn};
use larissa_solid::{Body, Declined};

use crate::extrusion::frame_of;
use crate::formula::Formula;
use crate::handing_over::{Handed, Tool};
use crate::history::{ExtrusionMode, RevolutionAxis};
use crate::nothing_raised::turns;
use crate::profile::profile;
use crate::state::PartState;

impl PartState {
    /// Sweeps the chosen areas around an axis of the sketch and joins the
    /// result to the part, or takes it out.
    ///
    /// An area across the axis would sweep through itself: it is cut along
    /// the axis first, and each side is turned on its own, as if the axis had
    /// been drawn across it. A turn of straight runs and arcs is the exact
    /// kernel's (#576); one with an ellipse, or a profile the kernel cannot lay
    /// against its axis, is a broken step (#632).
    pub(crate) fn revolve(
        &mut self,
        index: usize,
        areas: &[Area],
        axis: RevolutionAxis,
        degrees: &Formula,
        mode: ExtrusionMode,
    ) {
        let Some(degrees) = self.size(degrees, turns) else {
            return;
        };
        let handed = self.handed_over(index, areas, axis.drawn());
        let turnings = handed
            .iter()
            .filter_map(|handed| Turning::of(handed, axis, degrees));
        self.make(turnings, mode);
    }

    /// The matter a revolution would turn, alone, with nothing noted.
    pub(crate) fn turned_tool(
        &self,
        index: usize,
        areas: &[Area],
        axis: RevolutionAxis,
        degrees: &Formula,
    ) -> Option<Body> {
        let degrees = degrees.value(&self.values).filter(|turn| turns(*turn))?;
        (self.handed_over(index, areas, axis.drawn()).iter())
            .filter_map(|handed| Turning::of(handed, axis, degrees))
            .find_map(|turning| turning.tool(&self.body).ok())
    }
}

/// What a turn is built from: each area as the turn takes it, with its
/// triangles and its turn, whether an area is lost, and the frame they stand
/// in.
struct Turning {
    sides: Vec<(Region, Vec<[DVec2; 3]>, Turn)>,
    lost: bool,
    frame: Frame,
}

impl Turning {
    /// The areas handed over as a turn of that many degrees about that axis
    /// takes them, or nothing when the axis is none.
    fn of(handed: &Handed, axis: RevolutionAxis, degrees: f64) -> Option<Self> {
        let drawing = &handed.drawing;
        let axis = axis_in_sketch(drawing, axis)?;
        Some(Self {
            sides: sides_of(drawing, &handed.areas, axis, degrees.to_radians()),
            lost: handed.lost,
            frame: frame_of(drawing),
        })
    }

    fn profiles(&self) -> impl Iterator<Item = (Profile<'_>, &Turn)> {
        (self.sides.iter()).map(|(region, triangles, turn)| (profile(region, triangles), turn))
    }
}

impl Tool for Turning {
    fn lost(&self) -> bool {
        self.lost
    }

    /// Every side turned against the part's matter and joined into one tool.
    fn tool(&self, part: &Body) -> Result<Body, Declined> {
        (self.profiles()).try_fold(Body::default(), |tool, (profile, turn)| {
            tool.union(&part.tool_turned(&profile, self.frame, turn)?)
        })
    }

    fn count_past(&self, body: &mut Body) {
        for (profile, turn) in self.profiles() {
            body.count_past_turned(&profile, self.frame, turn);
        }
    }
}

/// Where a revolution's axis lies, in the sketch's own coordinates.
fn axis_in_sketch(sketch: &Sketch, axis: RevolutionAxis) -> Option<Axis> {
    match axis {
        RevolutionAxis::Sketch(axis) => Some(Axis {
            origin: DVec2::ZERO,
            direction: axis.direction(),
        }),
        RevolutionAxis::Segment(segment) => {
            if segment.0 >= sketch.segments().len() {
                return None;
            }
            let (start, end) = sketch.endpoints(segment);
            ((end - start).length() > 1e-6).then_some(Axis {
                origin: start,
                direction: end - start,
            })
        }
    }
}

/// Each area as a turn takes it, with its triangles: whole when it lies on
/// one side of the axis, and cut along the axis into its sides when it lies
/// across it. Every side keeps the band its whole area was read at, so that
/// a corner the drawing left a hair off the axis lands on it whichever side
/// it ended up in. Turned whole, a side the other side's turn holds already
/// is left out.
fn sides_of(
    sketch: &Sketch,
    standing: &[Region],
    axis: Axis,
    angle: f64,
) -> Vec<(Region, Vec<[DVec2; 3]>, Turn)> {
    let resolution = sketch.resolution();
    let mut sides = Vec::new();
    for region in standing {
        let triangles = region.face_triangles();
        let whole = profile(region, &triangles);
        let turn = Turn::of(axis, angle, resolution, &whole);
        if turn.lie(&whole) != Lie::Across {
            sides.push((region.clone(), triangles, turn));
            continue;
        }
        let pieces: Vec<(Region, Vec<[DVec2; 3]>)> = sketch
            .pieces_across(region, axis.origin, axis.direction)
            .into_iter()
            .map(|side| {
                let triangles = side.face_triangles();
                (side, triangles)
            })
            .collect();
        let profiles: Vec<Profile> = pieces
            .iter()
            .map(|(side, triangles)| profile(side, triangles))
            .collect();
        let needed = turn.sides_needed(&profiles);
        for (index, (side, triangles)) in pieces.into_iter().enumerate() {
            if needed.contains(&index) {
                sides.push((side, triangles, turn));
            }
        }
    }
    sides
}
