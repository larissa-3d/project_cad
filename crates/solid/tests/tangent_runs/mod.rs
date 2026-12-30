//! Parts whose outline is a closed run of tangent lines and arcs, the run of
//! edges where such an outline meets a flat face, and what a chamfer or a
//! fillet of the whole run leaves of them, by closed forms summed run by run.

// Every test file that says `mod tangent_runs;` compiles this module afresh,
// and reads what it needs of a part. What another file relies on is dead code
// here, which is a fact about the compilation unit rather than about the
// repository.
#![allow(dead_code)]

pub mod at_random;
pub mod at_the_limit;
pub mod in_the_way;
pub mod key;
pub mod needles;
pub mod shut_in;
pub mod tip;

use std::collections::BTreeSet;
use std::f64::consts::{PI, SQRT_2, TAU};

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, enclosed, uncrossed};
use larissa_solid::{Body, Declined, EdgeName, Loop, step};

use crate::step_reader;

/// How near the arithmetic an exact volume or area comes, as a fraction of
/// it: the kernel's billionth.
pub const EXACT: f64 = 1e-9;

/// How far a value a step reports may stand from the one it was given, and a
/// point the body draws along an edge from the curve it is on, for a part a
/// few tens across: what is left is rounding.
pub const PLACE: f64 = 1e-9;

/// The drawing's tolerance, as a share of the reach of a body's own box,
/// over the area of its curved faces: `body/drawn.rs`'s, which no public
/// constant gives. #956's.
const DRAWN: f64 = 2e-4;

/// A chamfer or a fillet, as a value laid on edges.
#[derive(Clone, Copy, Debug)]
pub enum Blend {
    Chamfer,
    Fillet,
}

pub const BOTH: [Blend; 2] = [Blend::Chamfer, Blend::Fillet];

/// What a step laid: the body, the value asked and the value taken.
pub struct Laid {
    pub body: Body,
    pub asked: f64,
    pub taken: f64,
}

impl Blend {
    /// The edges `edges` of `part` chamfered or rounded at `value` in one step.
    pub fn on(self, part: &Body, edges: &[EdgeName], value: f64) -> Result<Laid, Declined> {
        match self {
            Blend::Chamfer => part.chamfer_edges(edges, value).map(|laid| Laid {
                body: laid.body,
                asked: laid.asked,
                taken: laid.taken,
            }),
            Blend::Fillet => part.fillet_edges(edges, value).map(|laid| Laid {
                body: laid.body,
                asked: laid.asked,
                taken: laid.taken,
            }),
        }
    }

    /// How far under the flat face the matter taken off reaches, `back` from
    /// the wall.
    pub fn depth(self, value: f64, back: f64) -> f64 {
        let left = (value - back).max(0.0);
        match self {
            Blend::Chamfer => left,
            Blend::Fillet => value - (value * value - left * left).sqrt(),
        }
    }

    /// The area of the section taken off a square edge, and how far back from
    /// the wall its centroid stands.
    fn section(self, value: f64) -> (f64, f64) {
        match self {
            Blend::Chamfer => (value * value / 2.0, value / 3.0),
            Blend::Fillet => (
                value * value * (1.0 - PI / 4.0),
                value * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI),
            ),
        }
    }

    /// The length across the face laid, and how far back from the wall the
    /// middle of that length stands.
    fn across(self, value: f64) -> (f64, f64) {
        match self {
            Blend::Chamfer => (value * SQRT_2, value / 2.0),
            Blend::Fillet => (value * PI / 2.0, value * (1.0 - 2.0 / PI)),
        }
    }
}

/// The ground's plane.
pub fn ground() -> Frame {
    Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

/// The ground's plane turned by `degrees` about `axis`, its origin at `to`.
pub fn carried(axis: DVec3, degrees: f64, to: DVec3) -> Frame {
    let turn = DQuat::from_axis_angle(axis.normalize(), degrees.to_radians());
    Frame {
        origin: to,
        u: turn * DVec3::X,
        v: turn * DVec3::Y,
    }
}

/// An outline with its runs, as the drawing hands it to the exact kernel.
fn profile(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// `outline`, drawn on `frame` lifted to `from`, raised to `to` along its
/// normal: a tool of `part`, its faces numbered past the part's.
pub fn tool(part: &Body, frame: Frame, outline: Contour, [from, to]: [f64; 2]) -> Body {
    let lifted = Frame {
        origin: frame.origin + frame.normal() * from,
        ..frame
    };
    part.tool_raised(&profile(outline), lifted, frame.normal() * (to - from))
        .expect("the tool raises")
}

/// A circle of `radius` about `centre`, drawn as one whole turn.
pub fn circle(centre: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![centre + DVec2::X * radius],
        runs: vec![Run::Round {
            center: centre,
            turn: TAU,
        }],
    }
}

/// The square of side `2 * half` about `centre`.
pub fn square(centre: DVec2, half: f64) -> Contour {
    Contour::rectangle(centre - half, centre + half)
}

/// The polygon with each corner rounded by its radius, as a sketch's fillets
/// leave it: a side, the round at its end, the side after it and so on,
/// starting with the first side.
pub fn rounded(polygon: &[DVec2], radii: &[f64]) -> Contour {
    let count = polygon.len();
    let stands = |corner: usize| {
        let corner = corner % count;
        let at = polygon[corner];
        let along = (at - polygon[(corner + count - 1) % count]).normalize();
        let after = (polygon[(corner + 1) % count] - at).normalize();
        let turn = along.angle_to(after);
        let back = radii[corner] * (turn.abs() / 2.0).tan();
        let center = at - along * back + along.perp() * radii[corner] * turn.signum();
        (at - along * back, center, turn, at + after * back)
    };
    let mut outline = Contour {
        corners: Vec::new(),
        runs: Vec::new(),
    };
    for side in 0..count {
        let (_, _, _, from) = stands(side);
        let (to, center, turn, _) = stands(side + 1);
        outline.corners.extend([from, to]);
        outline
            .runs
            .extend([Run::Straight, Run::Round { center, turn }]);
    }
    outline
}

/// A rectangle with a corner at the origin, its four corners rounded by
/// `corner`.
pub fn rounded_rectangle([long, wide]: [f64; 2], corner: f64) -> Contour {
    let low_and_high = Contour::rectangle(DVec2::ZERO, DVec2::new(long, wide));
    rounded(&low_and_high.corners, &[corner; 4])
}

/// A slot 12 between the centres of its two round ends of 4: two lines and
/// two half circles.
pub fn slot() -> Contour {
    let end = |x: f64| Run::Round {
        center: DVec2::new(x, 4.0),
        turn: PI,
    };
    Contour {
        corners: vec![
            DVec2::ZERO,
            DVec2::new(12.0, 0.0),
            DVec2::new(12.0, 8.0),
            DVec2::new(0.0, 8.0),
        ],
        runs: vec![Run::Straight, end(12.0), Run::Straight, end(0.0)],
    }
}

/// An angle bracket's outline, every corner rounded, each by its own radius:
/// five round corners and, between two of them, one hollow, of `hollow`.
pub fn bracket(hollow: f64) -> Contour {
    rounded(
        &[
            DVec2::ZERO,
            DVec2::new(24.0, 0.0),
            DVec2::new(24.0, 10.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(10.0, 20.0),
            DVec2::new(0.0, 20.0),
        ],
        &[3.0, 2.0, 3.5, hollow, 2.5, 3.0],
    )
}

/// A waisted outline of four arcs and no line: two round ends of 4 centred 6
/// either side of the middle, and between them two hollow arcs of 6 centred
/// 8 above and below it, so that the waist is 4 wide.
pub fn waisted() -> Contour {
    let (hollow, end) = (2.0 * 0.6f64.asin(), 2.0 * 0.8f64.atan2(-0.6));
    let (x, y) = (3.6, 3.2);
    let round = |center: DVec2, turn: f64| Run::Round { center, turn };
    Contour {
        corners: vec![
            DVec2::new(x, -y),
            DVec2::new(x, y),
            DVec2::new(-x, y),
            DVec2::new(-x, -y),
        ],
        runs: vec![
            round(DVec2::new(6.0, 0.0), end),
            round(DVec2::new(0.0, 8.0), -hollow),
            round(DVec2::new(-6.0, 0.0), end),
            round(DVec2::new(0.0, -8.0), -hollow),
        ],
    }
}

/// How far a point of the plan stands from a run of the outline, and whether
/// on its left, where an anticlockwise outline encloses.
fn off_the_run(outline: &Contour, run: usize, at: DVec2) -> (f64, bool) {
    let corners = &outline.corners;
    let (from, to) = (corners[run], corners[(run + 1) % corners.len()]);
    match outline.runs[run] {
        Run::Straight => {
            let way = to - from;
            let share = (at - from).dot(way) / way.length_squared();
            let nearest = from + way * share.clamp(0.0, 1.0);
            (at.distance(nearest), way.perp_dot(at - from) > 0.0)
        }
        Run::Round { center, turn } => {
            let radius = from.distance(center);
            let round = ((at - center).to_angle() - (from - center).to_angle()) * turn.signum();
            let off = match round.rem_euclid(TAU) <= turn.abs() {
                true => (at.distance(center) - radius).abs(),
                false => at.distance(from).min(at.distance(to)),
            };
            (off, (at.distance(center) < radius) == (turn > 0.0))
        }
        Run::Oval { .. } => panic!("no outline here holds an ellipse"),
    }
}

/// How far a point of the plan stands from the outline, and whether inside
/// it: read off the run nearest to it, which tangent runs leave no doubt
/// about, or off both where a tip is nearest, inside neither or both.
pub fn off_the_outline(outline: &Contour, at: DVec2) -> (f64, bool) {
    let runs = 0..outline.runs.len();
    let each: Vec<(f64, bool)> = runs.map(|run| off_the_run(outline, run, at)).collect();
    let nearest = (each.iter()).fold(f64::INFINITY, |least, (off, _)| least.min(*off));
    let mut as_near = each.iter().filter(|(off, _)| off - nearest <= 1e-12);
    (nearest, as_near.all(|(_, inside)| *inside))
}

/// A part with a flat face bounded by `outline`, drawn anticlockwise on
/// `frame`, at `rim` along its normal, the walls square to it running from
/// there to `foot`: a block's top or, where the matter is outside the outline,
/// the face a pocket opens in. With what the arithmetic says it holds, and
/// the area of its curved faces.
pub struct Part {
    pub body: Body,
    pub volume: f64,
    pub curved: f64,
    pub outline: Contour,
    pub frame: Frame,
    pub rim: f64,
    pub foot: f64,
    pub inside: bool,
}

/// The area an anticlockwise outline of lines and arcs encloses.
fn plan(outline: &Contour) -> f64 {
    let count = outline.corners.len();
    (0..count)
        .map(|run| {
            let (from, to) = (outline.corners[run], outline.corners[(run + 1) % count]);
            let chord = from.perp_dot(to) / 2.0;
            match outline.runs[run] {
                Run::Round { center, turn } => {
                    let radius = from.distance(center);
                    chord + radius * radius * (turn - turn.sin()) / 2.0
                }
                _ => chord,
            }
        })
        .sum()
}

impl Part {
    /// `outline` drawn on `frame` and raised by `height`, down where it is
    /// negative; the face to blend the upper of the two.
    pub fn block(frame: Frame, outline: Contour, height: f64) -> Part {
        let empty = Body::default();
        let raised = tool(&empty, frame, outline.clone(), [0.0, height]);
        let mut part = Part {
            body: empty.union(&raised).expect("the block is built"),
            volume: plan(&outline) * height.abs(),
            curved: 0.0,
            outline,
            frame,
            rim: height.max(0.0),
            foot: height.min(0.0),
            inside: true,
        };
        part.curved = part.round_walls(height.abs());
        part.holds_its_volume("the block, before any step");
        part
    }

    /// A block 10 high reaching 6 past `outline` on every side, and a pocket
    /// of that outline cut `deep` into its top; through it where `deep` is 10.
    pub fn pocketed(frame: Frame, outline: Contour, deep: f64) -> Part {
        let [low, high] = box_of(&outline);
        let (low, high) = ((low - 6.0).round(), (high + 6.0).round());
        Part::pocketed_in(frame, [low, high], outline, deep)
    }

    /// A block 10 high between the corners `low` and `high`, and a pocket of
    /// `outline` cut `deep` into its top; through it where `deep` is 10.
    pub fn pocketed_in(frame: Frame, [low, high]: [DVec2; 2], outline: Contour, deep: f64) -> Part {
        let top = 10.0;
        let block = Part::block(frame, Contour::rectangle(low, high), top);
        let through = if deep < top { 0.0 } else { 1.0 };
        let span = [top - deep - through, top + 1.0];
        let hollow = tool(&block.body, frame, outline.clone(), span);
        let mut part = Part {
            body: block.body.difference(&hollow).expect("the pocket is cut"),
            volume: block.volume - plan(&outline) * deep,
            curved: 0.0,
            outline,
            frame,
            rim: top,
            foot: top - deep,
            inside: false,
        };
        part.curved = part.round_walls(deep);
        part.holds_its_volume("the pocketed block, before any step");
        part
    }

    /// The part less a hole of `radius` through it at `centre`.
    pub fn drilled(&self, centre: DVec2, radius: f64) -> Part {
        let high = (self.rim - self.foot).abs().max(10.0);
        let through = [
            self.rim.min(self.foot) - high,
            self.rim.max(self.foot) + high,
        ];
        let deep = match self.inside {
            true => (self.rim - self.foot).abs(),
            false => 10.0,
        };
        let drill = tool(&self.body, self.frame, circle(centre, radius), through);
        let drilled = self.body.difference(&drill);
        Part {
            body: drilled.unwrap_or_else(|declined| {
                panic!("a hole of {radius} at {centre}: declined, {declined:?}")
            }),
            volume: self.volume - PI * radius * radius * deep,
            curved: self.curved + TAU * radius * deep,
            outline: self.outline.clone(),
            ..*self
        }
    }

    /// The same part, the run at the other end of its walls the one to blend.
    pub fn turned_over(&self) -> Part {
        Part {
            body: self.body.clone(),
            outline: self.outline.clone(),
            rim: self.foot,
            foot: self.rim,
            ..*self
        }
    }

    pub fn runs(&self) -> usize {
        self.outline.runs.len()
    }

    /// The area of the round walls of the outline, `high` high.
    fn round_walls(&self, high: f64) -> f64 {
        let arcs = (0..self.runs()).filter(|&run| self.arc(run).is_some());
        arcs.map(|run| self.length(run) * high).sum()
    }

    /// The centre, the radius and the turn of an arc of the outline.
    pub fn arc(&self, run: usize) -> Option<(DVec2, f64, f64)> {
        match self.outline.runs[run] {
            Run::Round { center, turn } => {
                Some((center, self.outline.corners[run].distance(center), turn))
            }
            _ => None,
        }
    }

    pub fn length(&self, run: usize) -> f64 {
        match self.arc(run) {
            Some((_, radius, turn)) => radius * turn.abs(),
            None => {
                let corners = &self.outline.corners;
                corners[run].distance(corners[(run + 1) % corners.len()])
            }
        }
    }

    /// The length of the run carried `back` from the wall into the flat face:
    /// shorter on an arc the matter stands inside of or up to a tip, longer on a
    /// hollow one.
    fn length_back(&self, run: usize, back: f64) -> f64 {
        let around = self.arc(run).map_or(0.0, |(_, _, turn)| turn);
        let shorter = around * back + tip::shorter_by(&self.outline, run, back);
        self.length(run) - if self.inside { shorter } else { -shorter }
    }

    /// The matter a blend of the whole run takes off, summed run by run: a
    /// line's section times its length, and an arc's, by Pappus, times the way
    /// its centroid goes round the arc's axis.
    pub fn taken_off(&self, blend: Blend, value: f64) -> f64 {
        let (area, back) = blend.section(value);
        (0..self.runs())
            .map(|run| area * self.length_back(run, back))
            .sum()
    }

    /// The name of the edge where the flat face meets the wall of a run: the
    /// one edge drawn wholly along it, its middle too.
    pub fn edge(&self, run: usize) -> EdgeName {
        let normal = self.frame.normal();
        let near = PLACE.max(1e-12 * self.reach());
        let on_the_run = |point: DVec3| {
            let from = point - self.frame.origin;
            let at = DVec2::new(from.dot(self.frame.u), from.dot(self.frame.v));
            let nearest = off_the_run(&self.outline, run, at).0;
            (from.dot(normal) - self.rim).abs() < near && nearest < near
        };
        let named: Vec<EdgeName> = (self.body.drawn_edges().into_iter())
            .filter(|edge| edge.points.iter().all(|&point| on_the_run(point)))
            .map(|edge| edge.name)
            .filter(|name| self.body.middle_of(name).is_some_and(on_the_run))
            .collect();
        let [name] = &named[..] else {
            panic!("one edge along run {run}, where {named:?} are");
        };
        name.clone()
    }

    pub fn every_edge(&self) -> Vec<EdgeName> {
        (0..self.runs()).map(|run| self.edge(run)).collect()
    }

    /// The numbers the flat face and each run's wall answer to, off the names
    /// of the edges between them.
    fn faces(&self) -> (usize, Vec<usize>) {
        let sides: Vec<[u32; 2]> = (self.every_edge().iter())
            .map(|name| {
                name.between.each_ref().map(|side| match side[..] {
                    [number] => number,
                    _ => panic!("one number a side, where {side:?} are"),
                })
            })
            .collect();
        let [first, second] = [sides[0], sides[1]];
        let top = (first.into_iter())
            .find(|number| second.contains(number))
            .expect("two edges of the run share the flat face");
        let walls = sides
            .iter()
            .map(|&[one, other]| if one == top { other } else { one } as usize)
            .collect();
        (top as usize, walls)
    }

    /// How high the walls of the run are.
    pub fn high(&self) -> f64 {
        (self.rim - self.foot).abs()
    }

    /// Whether a blend of `value` takes the walls whole, down to the foot.
    pub fn is_taken_to_its_foot(&self, value: f64) -> bool {
        value >= self.high() - PLACE.max(1e-12 * self.reach())
    }

    fn reach(&self) -> f64 {
        let (low, high) = self.body.bounds().expect("the part holds matter");
        low.abs().max(high.abs()).max_element()
    }

    /// How far the volume the kernel says may stand from the arithmetic's: its
    /// billionth, and the rounding of a sum over faces of moments about the
    /// origin, each as large as the cube of how far the part reaches: nothing
    /// near it, some billionths of a small part metres away.
    pub fn slack(&self) -> f64 {
        EXACT * self.volume + f64::EPSILON * self.reach().powi(3)
    }

    pub fn holds_its_volume(&self, what: &str) {
        let volume = self.body.volume();
        assert!(
            (volume - self.volume).abs() <= self.slack(),
            "{what}: it holds {volume}, where the arithmetic gives {}, {:e} of it apart",
            self.volume,
            (volume - self.volume).abs() / self.volume
        );
    }

    /// Holds what a blend of `value` on `edges`, some or all of the run's,
    /// leaves: the value taken whole; the matter of the whole run taken off
    /// to the billionth, by a body exact, closed, uncrossed, written to STEP
    /// and read back; one face laid along each run, the lot answering to one
    /// new number; and every face there before still there under its own
    /// number, the flat one and the walls set back by the value, but for walls
    /// no higher than it, which are gone, the faces laid ending on the foot's
    /// own edges. Gives back the part so blended.
    pub fn blended(&self, edges: &[EdgeName], blend: Blend, value: f64, what: &str) -> Part {
        self.reduced(edges, blend, [value, value], what)
    }

    /// Holds the same of a blend asked for one value and made at another, the
    /// part's own limit where it is less; and that each arc of that very
    /// radius, the matter within it, comes to a point of the flat face.
    pub fn reduced(
        &self,
        edges: &[EdgeName],
        blend: Blend,
        [asked, value]: [f64; 2],
        what: &str,
    ) -> Part {
        let what = &format!("{what}, {blend:?} of {asked}");
        let laid = blend
            .on(&self.body, edges, asked)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));
        assert!(
            laid.asked == asked && (laid.taken - value).abs() < PLACE.max(1e-12 * self.reach()),
            "{what}: asked {} and took {}, where {value} fits",
            laid.asked,
            laid.taken
        );
        let after = self.less_a_blend(laid.body, (blend, value));
        after.is_sound(what);
        let solid = after.written(what);
        let before = self.written(what);
        let walls = if self.is_taken_to_its_foot(value) {
            self.runs()
        } else {
            0
        };
        assert_eq!(
            solid.faces + walls,
            before.faces + self.runs(),
            "{what}: one face more for each run, and one less for each wall gone"
        );
        self.leaves_its_faces(&after.body, (blend, value), what);
        after.has_its_circles(&solid, value, what);
        let top = self.faces().0;
        self.has_its_tips(&after.body, (blend, value), what);
        self.comes_to_its_points([&before, &solid], (&after.body, top), (blend, value), what);
        after
    }

    /// The part whose body is what a blend of `value` left of this one, with
    /// what the arithmetic says it holds.
    pub fn less_a_blend(&self, body: Body, (blend, value): (Blend, f64)) -> Part {
        let runs = 0..self.runs();
        let (across, back) = blend.across(value);
        let laid_on = |run: usize| across * self.length_back(run, back);
        let (_, rounds) = (runs.clone()).fold((0.0, 0.0), |(flat, round), run| {
            match (blend, self.arc(run)) {
                (Blend::Chamfer, None) => (flat + laid_on(run), round),
                _ => (flat, round + laid_on(run)),
            }
        });
        Part {
            body,
            volume: self.volume - self.taken_off(blend, value),
            curved: self.curved + rounds - self.round_walls(value),
            outline: self.outline.clone(),
            ..*self
        }
    }

    /// Holds that the body keeps the rules every solid must: exact, holding
    /// what the arithmetic promises, its triangles closed, uncrossed and
    /// enclosing that within the drawing's tolerance over its curved faces.
    pub fn is_sound(&self, what: &str) {
        assert!(self.body.is_exact(), "{what}: not exact");
        self.holds_its_volume(what);
        let triangles = self.body.triangles();
        assert_eq!(closed(&triangles), Ok(()), "{what}");
        assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
        let drawn = DRAWN * Scale::of(self.reach()).reach() * self.curved;
        let enclosed = enclosed(&triangles);
        assert!(
            (enclosed - self.volume).abs() <= drawn + EXACT * self.volume,
            "{what}: its triangles enclose {enclosed}, where the arithmetic gives {}, more than \
             the {drawn} the drawing's tolerance leaves",
            self.volume
        );
    }

    /// Holds that the body is written to STEP and read back, by a reader that
    /// shares nothing with the kernel and by the kernel, as one closed solid
    /// of the same matter, its loops on their faces within a tolerance no
    /// wider than the kernel's; and gives what the first reader read.
    pub fn written(&self, what: &str) -> step_reader::Solid {
        let text = step::of(&self.body, 1.0)
            .unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"));
        let solid = step_reader::read(&text)
            .unwrap_or_else(|fault| panic!("{what}: the file does not read back, {fault}"));
        let tolerance = Scale::HAIR * Scale::of(self.reach()).eps();
        assert!(
            solid.worst <= solid.uncertainty && solid.uncertainty <= tolerance * (1.0 + 1e-12),
            "{what}: a loop stands {} off its face, the file's tolerance is {}, the kernel's \
             {tolerance}",
            solid.worst,
            solid.uncertainty
        );
        assert!(
            (solid.volume - self.volume).abs() <= tolerance * solid.area,
            "{what}: the file encloses {}, where the arithmetic gives {}",
            solid.volume,
            self.volume
        );
        let read = step_reader::held::alone(what, &text);
        assert!(
            read.is_exact() && (read.volume() - self.volume).abs() <= self.slack(),
            "{what}: read back by the kernel, it holds {}, where the arithmetic gives {}",
            read.volume(),
            self.volume
        );
        solid
    }

    /// The numbers faces of `after`, a step laid on this part, answer to and
    /// none of the part did.
    pub fn numbers_made(&self, after: &Body) -> Vec<usize> {
        let before = numbers(&self.body);
        (numbers(after).into_iter())
            .filter(|number| !before.contains(number))
            .collect()
    }

    fn leaves_its_faces(&self, after: &Body, (blend, value): (Blend, f64), what: &str) {
        let made = self.numbers_made(after);
        assert_eq!(
            made,
            [self.body.faces_end()],
            "{what}: the faces laid answer to one number, the next"
        );
        let (across, back) = blend.across(value);
        let runs = 0..self.runs();
        let (top, walls) = self.faces();
        let mut expected: Vec<(usize, f64)> = numbers(&self.body)
            .into_iter()
            .map(|number| {
                (
                    number,
                    self.body.area_of(number).expect("the face is there"),
                )
            })
            .collect();
        for (number, area) in &mut expected {
            if *number == top {
                let half = value / 2.0;
                let set_back: f64 = runs.clone().map(|run| self.length_back(run, half)).sum();
                *area -= set_back * value;
            }
            for (run, _) in walls.iter().enumerate().filter(|(_, wall)| *wall == number) {
                *area -= self.length(run) * value;
            }
        }
        let laid = runs.map(|run| across * self.length_back(run, back)).sum();
        expected.push((made[0], laid));
        let whole: f64 = expected.iter().map(|(_, area)| area).sum();
        let to_the_foot = self.is_taken_to_its_foot(value);
        for (number, area) in expected {
            if to_the_foot && walls.contains(&number) {
                assert!(
                    !after.has_face(number),
                    "{what}: the wall {number} is there, where the blend is as high as it"
                );
                continue;
            }
            let left = after.area_of(number);
            assert!(
                left.is_some_and(|left| (left - area).abs() <= EXACT * whole),
                "{what}: face {number} is left {left:?} of area, where the arithmetic gives {area}"
            );
        }
        if to_the_foot {
            let foot = Part {
                body: after.clone(),
                outline: self.outline.clone(),
                rim: self.foot,
                foot: self.rim,
                ..*self
            };
            for (run, edge) in foot.every_edge().iter().enumerate() {
                assert!(
                    (edge.between.iter()).any(|side| side[..] == [made[0] as u32]),
                    "{what}: the foot's edge along run {run} is between {:?}, none of them laid",
                    edge.between
                );
            }
        }
    }

    /// Holds that the file has, for each arc of the run, the two circles a
    /// blend of `value` leaves its faces by: one in the flat face, set back
    /// from the wall, and one on the wall.
    fn has_its_circles(&self, solid: &step_reader::Solid, value: f64, what: &str) {
        let normal = self.frame.normal();
        let down = (self.foot - self.rim).signum() * value;
        for run in 0..self.runs() {
            let Some((center, radius, turn)) = self.arc(run) else {
                continue;
            };
            let set_back = radius - value * turn.signum() * if self.inside { 1.0 } else { -1.0 };
            let kept = (!self.comes_to_a_point(run, value)).then_some((self.rim, set_back));
            for (height, expected) in kept.into_iter().chain([(self.rim + down, radius)]) {
                let centre = self.frame.at(center) + normal * height;
                assert!(
                    solid.circles.iter().any(|&(at, axis, written)| {
                        at.distance(centre) <= solid.uncertainty
                            && axis.cross(normal).length() <= solid.uncertainty
                            && (written - expected).abs() <= solid.uncertainty
                    }),
                    "{what}: no edge of the file is the circle of {expected} about {centre}, run \
                     {run}: {:?}",
                    solid.circles
                );
            }
        }
    }
}

/// The point a `share` of the way along a run of the outline.
pub fn along(outline: &Contour, run: usize, share: f64) -> DVec2 {
    let (from, to) = (
        outline.corners[run],
        outline.corners[(run + 1) % outline.corners.len()],
    );
    match outline.runs[run] {
        Run::Round { center, turn } => {
            center + DVec2::from_angle(turn * share).rotate(from - center)
        }
        _ => from.lerp(to, share),
    }
}

/// The box an outline reaches over, a hair wider.
pub fn box_of(outline: &Contour) -> [DVec2; 2] {
    let places = (0..outline.runs.len())
        .flat_map(|run| (0..=64).map(move |step| (run, f64::from(step) / 64.0)))
        .map(|(run, share)| along(outline, run, share));
    let (low, high) = places.fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(low, high), at| {
        (low.min(at), high.max(at))
    });
    let hair = (high - low) * 1e-2;
    [low - hair, high + hair]
}

/// Every number some face of the body answers to: a step's, below where the
/// steps' numbers end, and a piece's, past them.
fn numbers(body: &Body) -> BTreeSet<usize> {
    (0..body.faces_end())
        .chain(body.pieces())
        .filter(|&number| body.has_face(number))
        .collect()
}
