//! What a user selects, by the things themselves and not by their names: those
//! are what the tests are after.

use glam::DVec3;
use larissa_mcp::{Selected, Thing};
use larissa_part::PartDocument;
use larissa_sketch::{
    ArcId, CircleId, Constraint, CornerCutId, DimensionTarget, Element, PointId, SegmentId,
    Selection,
};
use larissa_solid::Body;

pub fn line(number: usize) -> Selection {
    Selection::Element(Element::Segment(SegmentId(number - 1)))
}

pub fn point(number: usize) -> Selection {
    Selection::Element(Element::Point(PointId(number)))
}

pub fn circle(number: usize) -> Selection {
    Selection::Element(Element::Circle(CircleId(number - 1)))
}

pub fn arc(number: usize) -> Selection {
    Selection::Element(Element::Arc(ArcId(number - 1)))
}

pub fn cut(number: usize) -> Selection {
    Selection::Cut(CornerCutId(number - 1))
}

/// The dimension that gives a line its length.
pub fn length_of(number: usize) -> Selection {
    Selection::Dimension(DimensionTarget::Length(SegmentId(number - 1)))
}

pub fn rule(rule: Constraint) -> Selection {
    Selection::Rule(rule)
}

/// Those things, in the sketch of that rank.
pub fn in_sketch(sketch: usize, of: Vec<Selection>) -> Selected {
    Selected::InASketch { sketch, of }
}

pub fn of_the_part(things: Vec<Thing>) -> Selected {
    Selected::OfThePart(things)
}

fn only_body(part: &PartDocument) -> &Body {
    part.bodies().first().expect("the part holds matter")
}

/// The flat face looking that way that stands furthest, in the first body.
pub fn face_looking(part: &PartDocument, way: DVec3) -> Thing {
    let body = only_body(part);
    let reach = |face: &usize| body.point_on(*face).expect("a place on it").at.dot(way);
    let face = body
        .faces()
        .into_iter()
        .filter(|face| body.is_flat(*face))
        .filter(|face| {
            let normal = body.point_on(*face).expect("a place on it").normal;
            normal.distance(way) < 1e-6
        })
        .max_by(|one, other| reach(one).total_cmp(&reach(other)))
        .expect("a face looks that way");
    Thing::Face { body: 0, face }
}

/// The edge between those two places, in millimetres, either way round.
pub fn edge_between(part: &PartDocument, one: [f64; 3], other: [f64; 3]) -> Thing {
    let (one, other) = (DVec3::from(one), DVec3::from(other));
    let edge = only_body(part)
        .edges()
        .into_iter()
        .find(|edge| {
            let [from, to] = edge.ends.map(|end| end * part.scale());
            let runs = |a: DVec3, b: DVec3| from.distance(a) < 1e-6 && to.distance(b) < 1e-6;
            runs(one, other) || runs(other, one)
        })
        .expect("an edge runs there");
    Thing::Edge {
        body: 0,
        edge: edge.name,
    }
}

pub fn corner_at(part: &PartDocument, at: [f64; 3]) -> Thing {
    let at = DVec3::from(at);
    let corner = only_body(part)
        .drawn_vertices()
        .into_iter()
        .find(|corner| (corner.point * part.scale()).distance(at) < 1e-6)
        .expect("a corner stands there");
    Thing::Corner {
        body: 0,
        corner: corner.name,
    }
}
