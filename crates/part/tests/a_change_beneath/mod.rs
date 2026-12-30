//! What is laid on a block, told by where it stands, to be held against itself
//! once a step before the block is changed: a place in space, never a rank.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, FaceAnchor, SectionAsked, SideDrawing};
use larissa_part::{ExtrusionMode, Operation, PartDocument, PointRef};
use larissa_sketch::{Element, WorkPlane};
use larissa_solid::{Body, EdgeName, FacePlane};

use crate::two_at_work::{OneFile, a_sketch, by_hand, long_ago, opened, point_at, reopened, solid};

/// How far a face is looked at from: nearer than anything beside it.
const BEFORE: f64 = 0.5;

/// A box that stands on its own drawing.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub low: DVec3,
    pub size: DVec3,
}

/// A side of it, by where one looks at it from.
#[derive(Clone, Copy, Debug)]
pub enum Side {
    Top,
    Front,
    Back,
    Left,
    Right,
}

impl Side {
    pub fn normal(self) -> DVec3 {
        match self {
            Side::Top => DVec3::Z,
            Side::Front => DVec3::NEG_Y,
            Side::Back => DVec3::Y,
            Side::Left => DVec3::NEG_X,
            Side::Right => DVec3::X,
        }
    }

    fn up(self) -> DVec3 {
        match self {
            Side::Top => DVec3::Y,
            _ => DVec3::Z,
        }
    }
}

impl Block {
    pub fn new(low: (f64, f64, f64), size: (f64, f64, f64)) -> Self {
        Self {
            low: low.into(),
            size: size.into(),
        }
    }

    /// A place on that side, a third of the way along it: clear of what the
    /// tests lay in the middle.
    fn on(&self, side: Side) -> DVec3 {
        let third = self.low + self.size * DVec3::new(0.3, 0.7, 0.6);
        let half = self.size / 2.0;
        let normal = side.normal();
        let middle = self.low + half;
        let across = normal * (middle + normal * half).dot(normal);
        third - normal * third.dot(normal) + across
    }
}

fn face_seen(body: &Body, at: DVec3, normal: DVec3) -> usize {
    let met = body.ray_hit(at + normal * BEFORE, -normal);
    met.unwrap_or_else(|| panic!("no face at {at}")).face
}

pub fn edge_between(body: &Body, block: &Block, sides: [Side; 2]) -> EdgeName {
    let sides = sides.map(|side| face_seen(body, block.on(side), side.normal()));
    edge_of(body, sides)
}

/// The edge where two faces meet, each the first met from a place going some way.
pub fn edge_met(body: &Body, looked: [(DVec3, DVec3); 2]) -> EdgeName {
    let faces = looked.map(|(from, going)| {
        let met = body.ray_hit(from, going);
        met.unwrap_or_else(|| panic!("no face from {from}")).face
    });
    edge_of(body, faces)
}

fn edge_of(body: &Body, faces: [usize; 2]) -> EdgeName {
    let mut names = body.edge_names().into_iter();
    let found = names.find(|name| {
        let lies_on = |face: &usize| {
            let mut sides = name.between.iter();
            sides.any(|side| side.contains(&(*face as u32)))
        };
        faces.iter().all(lies_on)
    });
    found.expect("an edge between the two")
}

fn plane_of(part: &PartDocument, face: usize, up: DVec3) -> WorkPlane {
    let FacePlane {
        corners, normal, ..
    } = part.body().plane_of(face).expect("a flat face");
    WorkPlane::from_face(&corners, normal, up)
}

/// A sketch laid on the face at that place, and its rank.
pub fn a_sketch_at(part: &mut PartDocument, at: DVec3, side: Side) -> usize {
    let (face, up) = (face_seen(part.body(), at, side.normal()), side.up());
    let plane = plane_of(part, face, up);
    let on = Some(FaceAnchor { face, up });
    by_hand(part, Operation::CreateSketch { plane, on });
    part.sketches().len() - 1
}

/// A rectangle drawn in that sketch between two places in space.
pub fn a_box_drawn(part: &mut PartDocument, sketch: usize, from: DVec3, to: DVec3) {
    let plane = part.sketches()[sketch].plane;
    let rectangle = Operation::AddRectangle {
        sketch,
        corner: PointRef::New(plane.to_local(from)),
        opposite: PointRef::New(plane.to_local(to)),
        construction: false,
    };
    by_hand(part, rectangle);
}

pub fn raises(
    part: &mut PartDocument,
    sketch: usize,
    inside: &[DVec3],
    distance: f64,
    mode: ExtrusionMode,
) -> u32 {
    let plane = part.sketches()[sketch].plane;
    let places: Vec<DVec2> = inside.iter().map(|at| plane.to_local(*at)).collect();
    let areas = part.areas_at(sketch, &places);
    assert_eq!(areas.len(), places.len(), "an area at each of {inside:?}");
    let raised = Operation::Extrude {
        sketch,
        areas,
        distance: distance.into(),
        mode,
    };
    by_hand(part, raised)
}

/// Raises the block from that sketch, or cuts it out.
pub fn a_block(part: &mut PartDocument, sketch: usize, block: &Block) -> u32 {
    let Block { low, size } = *block;
    a_box_drawn(part, sketch, low, low + size);
    raises(
        part,
        sketch,
        &[low + size / 2.0],
        size.z,
        ExtrusionMode::Add,
    )
}

pub fn a_blend(edges: Vec<EdgeName>, shape: BlendShape, size: f64) -> Operation {
    Operation::Blend {
        edges,
        shape,
        size: size.into(),
    }
}

/// What the test laid, by the words it says of each.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    sketches: Vec<(String, usize)>,
    sections: Vec<(String, usize)>,
    steps: Vec<(String, u32)>,
}

/// Where each thing laid stands, or that it is said lost.
pub type Places = Vec<(String, String)>;

const LOST: &str = "said lost";

impl Laid {
    pub fn sketch(&mut self, part: &mut PartDocument, what: &str, at: DVec3, side: Side) -> usize {
        let sketch = a_sketch_at(part, at, side);
        self.sketches.push((what.to_string(), sketch));
        sketch
    }

    pub fn step(&mut self, part: &mut PartDocument, what: &str, operation: Operation) -> u32 {
        let step = by_hand(part, operation);
        assert!(!part.broken_steps().contains(&step), "{what} is not built");
        self.steps.push((what.to_string(), step));
        step
    }

    pub fn chamfer(
        &mut self,
        part: &mut PartDocument,
        what: &str,
        block: &Block,
        sides: [Side; 2],
    ) -> u32 {
        let edge = edge_between(part.body(), block, sides);
        self.step(part, what, a_blend(vec![edge], BlendShape::Chamfer, 1.0))
    }

    fn section(&mut self, part: &mut PartDocument, what: &str, at: DVec3, side: Side) {
        let (face, up) = (face_seen(part.body(), at, side.normal()), side.up());
        let asked = SectionAsked {
            plane: plane_of(part, face, up),
            on: Some(FaceAnchor { face, up }),
            offset: -1.0,
            behind: SideDrawing::SeeThrough,
            in_front: SideDrawing::Opaque,
            tilt_about_u_degrees: 0.0,
            tilt_about_v_degrees: 0.0,
            pivot: DVec3::ZERO,
        };
        by_hand(part, Operation::SaveSection(asked));
        let section = part.sections().last().expect("a section").id;
        self.sections.push((what.to_string(), section));
    }

    /// One of everything that names a face or an edge, on that block.
    pub fn on_the_block(&mut self, part: &mut PartDocument, block: &Block) {
        self.chamfer(
            part,
            "the chamfer of its top edge",
            block,
            [Side::Top, Side::Front],
        );
        self.chamfer(
            part,
            "the chamfer of its upright edge",
            block,
            [Side::Right, Side::Back],
        );
        self.sketch(
            part,
            "the sketch on its left side",
            block.on(Side::Left),
            Side::Left,
        );
        self.section(
            part,
            "the section on its right side",
            block.on(Side::Right),
            Side::Right,
        );
        let at = block.on(Side::Top);
        let on_top = self.sketch(part, "the sketch on its top", at, Side::Top);
        let edge = DVec3::new(3.0, 3.0, 0.0);
        a_box_drawn(part, on_top, at - edge, at + edge);
        let stud = raises(part, on_top, &[at], 4.0, ExtrusionMode::Add);
        self.steps.push(("the stud on its top".to_string(), stud));
    }

    /// A groove across the top of the block, which parts it in two, and a sketch
    /// on each half.
    pub fn on_its_top_in_two(&mut self, part: &mut PartDocument, block: &Block) {
        let Block { low, size } = *block;
        let top = low.z + size.z;
        let at = |along: f64, across: f64| {
            DVec3::new(low.x + size.x * along, low.y + size.y * across, top)
        };
        let sketch = a_sketch_at(part, at(0.8, 0.5), Side::Top);
        a_box_drawn(part, sketch, at(0.55, -0.1), at(0.65, 1.1));
        raises(part, sketch, &[at(0.6, 0.5)], -2.0, ExtrusionMode::Cut);
        for (what, along) in [("left", 0.1), ("right", 0.8)] {
            let what = format!("the sketch on the {what} half");
            self.sketch(part, &what, at(along, 0.5), Side::Top);
        }
    }

    pub fn places(&self, part: &PartDocument) -> Places {
        let on = |plane: &WorkPlane| [plane.origin, plane.u, plane.v].map(solid).join(" / ");
        let sketches = self.sketches.iter().map(|(what, sketch)| {
            let there = !part.is_adrift(*sketch);
            let plane = part.sketches()[*sketch].plane;
            (what, there.then(|| on(&plane)))
        });
        let kept = part.sections();
        let sections = self.sections.iter().map(|(what, id)| {
            let one = kept.iter().find(|one| one.id == *id).expect("it is kept");
            (what, (!one.broken).then(|| on(&one.plane)))
        });
        let broken = part.broken_steps();
        let steps = self.steps.iter().map(|(what, step)| {
            let made = part.faces_made_by(*step).into_iter();
            let mut corners: Vec<String> = made
                .flat_map(|face| corners_of(part.body(), face))
                .map(|corner| solid(corner).replace(" (", "("))
                .collect();
            corners.sort();
            corners.dedup();
            let there = !broken.contains(step);
            (what, there.then(|| corners.join(" ")))
        });
        let all = sketches.chain(sections).chain(steps);
        all.map(|(what, at)| (what.clone(), at.unwrap_or_else(|| LOST.to_string())))
            .collect()
    }

    /// The words of all that is said lost.
    pub fn lost(&self, part: &PartDocument) -> Vec<String> {
        let places = self.places(part).into_iter();
        let lost = places.filter(|(_, at)| at == LOST);
        lost.map(|(what, _)| what).collect()
    }
}

/// The corners of a flat face, and of the box a curved one is in.
fn corners_of(body: &Body, face: usize) -> Vec<DVec3> {
    if let Some(flat) = body.plane_of(face) {
        return flat.corners;
    }
    let all: Vec<DVec3> = body.triangles_of(face).flatten().collect();
    let low = all.iter().copied().reduce(DVec3::min);
    let high = all.iter().copied().reduce(DVec3::max);
    low.into_iter().chain(high).collect()
}

/// What does not stand where it is meant to.
pub fn moved(meant: &Places, now: &Places, when: &str) -> Vec<String> {
    let mut wrong = Wrong::default();
    wrong.finds(meant, now, when);
    wrong.told("")
}

/// Each thing not where it is meant to be, with when it is found so.
#[derive(Default)]
struct Wrong(BTreeMap<String, Vec<String>>);

impl Wrong {
    fn finds(&mut self, meant: &Places, now: &Places, when: &str) {
        for ((what, meant), (_, now)) in meant.iter().zip(now) {
            if meant != now {
                let told = format!("{what}\n    is at  {now}\n    not at {meant}");
                self.0.entry(told).or_default().push(when.to_string());
            }
        }
    }

    fn told(self, what: &str) -> Vec<String> {
        let all = self.0.into_iter();
        all.map(|(told, when)| format!("{what}[{}] {told}", when.join(", ")))
            .collect()
    }
}

pub fn put_away_and_opened(part: &PartDocument) -> PartDocument {
    let files = OneFile::default();
    part.put_away(&files, Path::new("/parts/Bracket.lpart"), long_ago())
        .expect("the part is put away");
    opened(&files).expect("the part opens again")
}

/// The part built again from its history where it stands; as it is where something
/// out in the middle leaves no such place.
pub fn built_again(part: &PartDocument) -> PartDocument {
    let mut built = part.clone();
    let last = part.history.last_in_effect().next();
    let place = last.map_or(0, |(last, _)| last + 1);
    if part.history.crossed_going_to(place).is_empty() {
        built.rewind_to(place);
    }
    built
}

/// The part, and all it can be read as besides.
pub fn in_every_way(part: &PartDocument) -> [(&'static str, PartDocument); 4] {
    [
        ("live", part.clone()),
        ("rebuilt from its history", built_again(part)),
        ("saved and opened", reopened(part)),
        (
            "put away and opened",
            put_away_and_opened(&reopened(&put_away_and_opened(part))),
        ),
    ]
}

/// What does not stand where it is meant to, on the part however it is read, and
/// on the way back to `before` and forth again.
pub fn moved_in_any_way(
    laid: &Laid,
    before: &PartDocument,
    part: &PartDocument,
    what: &str,
) -> Vec<String> {
    let (meant, mut wrong) = (laid.places(before), Wrong::default());
    for (when, read) in in_every_way(part) {
        wrong.finds(&meant, &laid.places(&read), when);
        assert_eq!(read.history, part.history, "{what}, {when}");
    }
    let since = part.history.operations().len() - before.history.operations().len();
    let mut back = part.clone();
    assert!((0..since).all(|_| back.undo()), "{what} is undone");
    wrong.finds(&meant, &laid.places(&back), "undone");
    assert!((0..since).all(|_| back.redo()), "{what} is redone");
    wrong.finds(&meant, &laid.places(&back), "redone");
    wrong.told(&format!("{what} "))
}

pub fn none_moved(wrong: Vec<String>) {
    let few: Vec<&str> = wrong.iter().take(12).map(String::as_str).collect();
    assert!(
        wrong.is_empty(),
        "{} are not on their own thing, among them:\n{}",
        wrong.len(),
        few.join("\n"),
    );
}

/// Three traits closed on one another, each a step of its own.
pub fn a_triangle(part: &mut PartDocument, sketch: usize, corners: [(f64, f64); 3]) {
    let [a, b, c] = corners.map(DVec2::from);
    let trait_between = |start, end| Operation::AddSegment {
        sketch,
        start,
        end,
        construction: false,
    };
    by_hand(part, trait_between(PointRef::New(a), PointRef::New(b)));
    let from = PointRef::Existing(point_at(part, sketch, b.x, b.y));
    by_hand(part, trait_between(from, PointRef::New(c)));
    let from = PointRef::Existing(point_at(part, sketch, c.x, c.y));
    let to = PointRef::Existing(point_at(part, sketch, a.x, a.y));
    by_hand(part, trait_between(from, to));
}

/// The circle centred there is erased.
pub fn a_circle_goes(part: &mut PartDocument, sketch: usize, at: (f64, f64)) {
    let drawing = &part.sketches()[sketch];
    let mut circles = drawing.live_circles();
    let there = |center: DVec2| center.distance(at.into()) < 1e-6;
    let found = circles.find(|(_, circle)| there(drawing.points()[circle.center.0]));
    let elements = vec![Element::Circle(found.expect("a circle there").0)];
    let erased = Operation::EraseMany {
        sketch,
        elements,
        dimensions: Vec::new(),
        constraints: Vec::new(),
    };
    drop(circles);
    by_hand(part, erased);
}

/// Another sketch on the ground.
pub fn a_sketch_below(part: &mut PartDocument) -> usize {
    by_hand(part, a_sketch());
    part.sketches().len() - 1
}
