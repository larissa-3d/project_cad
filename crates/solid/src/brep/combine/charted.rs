//! A sphere read about another axis (#938). A sphere's chart is the axis it
//! was turned about, an artefact of how it was made: the sphere is round
//! about every line through its centre. A plane of the other operand at a
//! slant through a pole of that chart cuts it along a circle where `θ` has
//! no value, which no trace reads where an arc of it is kept; a boolean so
//! declined is asked again of the operands with the sphere read about the
//! circle's own axis, where that circle is a latitude, and the result
//! carries it so. Only a boolean declined is asked again: a plane through a
//! pole whose arcs are all left out, a wedge beside a ball's top, declined
//! nothing, and the ball keeps the axis a later bore along it turns about.
//!
//! The operand is laid again whole on the sphere so read, each face holding
//! the poles of the new chart it holds. A sphere is read so only where every
//! circle on its faces, and every circle a plane of the other operand cuts
//! it along, stands clear of the new poles, and no surface but a plane, in
//! either operand, meets it but one whose axis holds its centre — a bore, a
//! knob or a ring about its chart's axis or another, which meets it along
//! the same circles whatever axis it is read about (#956, #1107); anywhere
//! else it is left as it is.
//!
//! A bore, a knob or a ring whose axis holds the sphere's centre is refused
//! where one of its rims passes within the drawing's reach of a pole of the
//! chart (#962), though the same rim of a sphere read about another axis is
//! built. A sphere already cut has its poles wherever its own edges left
//! room for them, a ball read from a file above all (`listed/charted.rs`),
//! and was bored at one radius and refused at the next (#1209). So a boolean
//! still declined is asked once more with each sphere so refused read about
//! the axis of the surface it is refused against: the rims are latitudes
//! there, and a bore takes both poles off with the ball it takes. A pole left
//! on a face with rims about several axes is laid out another way, which can
//! take minutes to draw.
//!
//! Where another circle on the sphere, its own or one a surface of the other
//! operand near it meets it along, runs by the poles of that axis, the sphere
//! is read about the axis whose poles stand furthest from every one of them,
//! those it has for latitudes there aside: the axis of one of those circles,
//! or a direction among many laid evenly all round. It is read about either
//! only where it carries nothing but circles and every one of them stands out
//! of the drawing's reach of the new poles; anywhere else, and where planes
//! alone are what declined the boolean, the step stays declined.
//!
//! Two spheres of one centre and radius are one surface whatever axes their
//! charts were laid about (#956), and a boolean between them is built as if
//! they shared one chart: before it, the second operand's sphere is read
//! about the first's axis, or, where a circle on its faces runs through a
//! pole of that chart, the first's about the second's, laid again whole as
//! above; where neither may be, both are left as they are.

use std::cell::OnceCell;

use glam::DVec3;

use crate::brep::assembly::tidied;
use crate::brep::chart::{self, edged, off_the_poles};
use crate::brep::curve::{Circle, Curve};
use crate::brep::relation::{Relation, about_its_centre, relation, whatever_its_chart};
use crate::brep::scale::Scale;
use crate::brep::surface::{Sphere, Surface};
use crate::brep::tessellation::FRONT;
use crate::brep::topology::{Body, FaceId, SurfaceId};

/// The axis a sphere of `body`, one of its surfaces, is to be read about
/// before a boolean with another body; none where it is to be left as it is.
type Reading = fn(&Body, SurfaceId, &Sphere, &Other, Scale) -> Option<Sphere>;

/// The box a face stands in, from its low corner to its high one.
type Room = [DVec3; 2];

/// The other operand of the one whose spheres are read, and the box each of
/// its faces stands in beside the surface it lies on, worked out once for them
/// all and only where one asks: of two parts of many balls and faces, doing so
/// for each sphere took several times as long as the boolean.
struct Other<'a> {
    body: &'a Body,
    rooms: OnceCell<Vec<(SurfaceId, Room)>>,
}

/// Each operand with every sphere the other's planes cut through a pole of
/// its chart read about the circle they cut it along, where it may be; none
/// for an operand left as it is.
pub(super) fn charted(first: &Body, second: &Body, scale: Scale) -> [Option<Body>; 2] {
    recharted(first, second, scale, about_a_circle)
}

/// Each operand with every sphere a surface of the other is refused against
/// for its chart alone read about the axis whose poles stand clearest, where
/// it may be, and the spheres the two then share about one axis; none for an
/// operand left as it is.
pub(super) fn cleared(first: &Body, second: &Body, scale: Scale) -> [Option<Body>; 2] {
    let [one, other] = recharted(first, second, scale, about_a_wall);
    if one.is_none() && other.is_none() {
        return [None, None];
    }
    let [first, second] = aligned(
        one.as_ref().unwrap_or(first),
        other.as_ref().unwrap_or(second),
        scale,
    );
    [first.or(one), second.or(other)]
}

fn recharted(first: &Body, second: &Body, scale: Scale, reading: Reading) -> [Option<Body>; 2] {
    [(first, second), (second, first)].map(|(body, other)| read_so(body, other, scale, reading))
}

fn read_so(body: &Body, other: &Body, scale: Scale, reading: Reading) -> Option<Body> {
    let other = &Other {
        body: other,
        rooms: OnceCell::new(),
    };
    let read: Vec<(usize, Sphere)> = (body.surfaces.iter().enumerate())
        .filter_map(|(rank, surface)| match surface {
            Surface::Sphere(sphere) => {
                reading(body, SurfaceId(rank as u32), sphere, other, scale).map(|read| (rank, read))
            }
            Surface::Plane(_)
            | Surface::Cylinder(_)
            | Surface::Cone(_)
            | Surface::Elliptic(_)
            | Surface::Torus(_)
            | Surface::Spline(_) => None,
        })
        .collect();
    laid_again(body, read)
}

/// The two operands with the spheres one shares with the other, read about
/// another axis there, read about the other's axis: the second's, or else
/// the first's, as the module says; none for an operand left as it is.
pub(super) fn aligned(first: &Body, second: &Body, scale: Scale) -> [Option<Body>; 2] {
    match onto(second, first, scale) {
        Some(second) => [None, Some(second)],
        None => [onto(first, second, scale), None],
    }
}

/// `body` with each of its spheres that `other` holds about another axis
/// read about that one; none where it holds no such sphere, or where a curve
/// on the faces of one is no circle or runs through a pole of the chart it
/// would be read in.
fn onto(body: &Body, other: &Body, scale: Scale) -> Option<Body> {
    let eps = scale.eps();
    let mut read = Vec::new();
    for (rank, surface) in body.surfaces.iter().enumerate() {
        let Surface::Sphere(sphere) = surface else {
            continue;
        };
        let Some(chart) = other.surfaces.iter().find_map(|theirs| match theirs {
            Surface::Sphere(chart)
                if sphere.axis.cross(chart.axis).length() * sphere.radius > eps
                    && matches!(relation(surface, theirs, scale), Relation::Same { .. }) =>
            {
                Some(chart)
            }
            _ => None,
        }) else {
            continue;
        };
        let about = sphere.about(chart.axis);
        let lying = lying(body, SurfaceId(rank as u32));
        if !off_the_poles(&about, edged(body, &lying), eps) {
            return None;
        }
        read.push((rank, about));
    }
    laid_again(body, read)
}

/// `body` with each surface `read` names replaced by its sphere, laid again
/// whole; none where nothing is read, or where it cannot be laid so.
fn laid_again(body: &Body, read: Vec<(usize, Sphere)>) -> Option<Body> {
    if read.is_empty() {
        return None;
    }
    let mut turned = body.clone();
    for (rank, about) in read {
        turned.surfaces[rank] = Surface::Sphere(about);
    }
    let faces = turned.faces.clone();
    tidied(turned, faces, &[])
        .ok()
        .map(|laid| laid.told_as(body))
}

/// `sphere`, the surface `rank` of `body`, read about the axis of a circle a
/// plane of `other` whose face may meet one of `body` on it cuts it along
/// through a pole of its chart, as the module says; none where it is to be
/// left as it is.
fn about_a_circle(
    body: &Body,
    rank: SurfaceId,
    sphere: &Sphere,
    other: &Other,
    scale: Scale,
) -> Option<Sphere> {
    let eps = scale.eps();
    let own = Surface::Sphere(*sphere);
    let lying = lying(body, rank);
    let planes = || {
        (other.body.surfaces.iter().enumerate())
            .filter(|(_, surface)| matches!(surface, Surface::Plane(_)))
            .map(|(at, plane)| (SurfaceId(at as u32), relation(&own, plane, scale)))
    };
    let through = planes().find_map(|(plane, found)| match found {
        Relation::Circle(circle)
            if sphere.through_a_pole(&circle, eps)
                && other.faces_one_of(&rooms(body, &lying, eps), plane, eps) =>
        {
            Some(circle)
        }
        _ => None,
    })?;
    let besides = (body.surfaces.iter().enumerate())
        .filter(|&(at, _)| at != rank.0 as usize)
        .map(|(_, surface)| surface);
    let ruled_by_the_axis = (other.body.surfaces.iter().chain(besides)).any(|surface| {
        !matches!(surface, Surface::Plane(_))
            && !about_its_centre(&own, surface, scale)
            && relation(&own, surface, scale) != Relation::Unsupported
    });
    if ruled_by_the_axis {
        return None;
    }
    let about = sphere.about(through.axis);
    let off = planes().all(|(_, found)| off_the_poles(&about, found.curves().iter(), eps))
        && off_the_poles(&about, edged(body, &lying), eps);
    off.then_some(about)
}

/// `sphere`, the surface `rank` of `body`, read about the axis of a surface
/// of `other` facing it and refused against it for its chart alone, or else
/// about the axis whose poles stand clearest of every circle on it, as the
/// module says; none where no surface is so refused, or where no axis clears
/// every circle.
fn about_a_wall(
    body: &Body,
    rank: SurfaceId,
    sphere: &Sphere,
    other: &Other,
    scale: Scale,
) -> Option<Sphere> {
    let eps = scale.eps();
    let own = Surface::Sphere(*sphere);
    let lying = lying(body, rank);
    let rooms = rooms(body, &lying, eps);
    let met: Vec<(&Surface, Relation)> = (other.body.surfaces.iter().enumerate())
        .filter(|&(at, _)| other.faces_one_of(&rooms, SurfaceId(at as u32), eps))
        .map(|(_, surface)| (surface, whatever_its_chart(sphere, surface, scale)))
        .collect();
    let refused: Vec<DVec3> = (met.iter())
        .filter(|(surface, met)| {
            *met != Relation::Unsupported && relation(&own, surface, scale) == Relation::Unsupported
        })
        .flat_map(|(_, met)| met.curves())
        .filter_map(|curve| circled(&curve).map(|circle| circle.axis))
        .collect();
    if refused.is_empty() {
        return None;
    }
    let circles: Vec<Circle> = (met.iter().flat_map(|(_, met)| met.curves()))
        .map(|curve| circled(&curve))
        .chain(edged(body, &lying).map(circled))
        .collect::<Option<_>>()?;
    let clear = |about: &Sphere| {
        (circles.iter()).all(|circle| about.holds(circle, eps) || !about.near_a_pole(circle, FRONT))
    };
    chart::clearest(sphere, &circles, refused.into_iter(), eps, clear).or_else(|| {
        let axes = (circles.iter().map(|circle| circle.axis)).chain(every_way());
        chart::clearest(sphere, &circles, axes, eps, clear)
    })
}

fn circled(curve: &Curve) -> Option<Circle> {
    match curve {
        Curve::Circle(circle) => Some(*circle),
        Curve::Line(_) | Curve::Meet(_) | Curve::Conic(_) | Curve::Spline(_) => None,
    }
}

/// Directions all round, the faces, edges and corners of a cube and those
/// halfway between them, for one to stand clear of a few circles.
fn every_way() -> impl Iterator<Item = DVec3> {
    let steps = || (-2..=2).map(f64::from);
    steps()
        .flat_map(move |x| steps().flat_map(move |y| steps().map(move |z| DVec3::new(x, y, z))))
        .filter_map(DVec3::try_normalize)
}

/// The faces of `body` lying on its surface `rank`.
fn lying(body: &Body, rank: SurfaceId) -> Vec<FaceId> {
    body.face_ids()
        .filter(|&face| body.face(face).surface == rank)
        .collect()
}

/// The boxes the faces `lying` of `body` stand in.
fn rooms(body: &Body, lying: &[FaceId], eps: f64) -> Vec<Room> {
    lying.iter().map(|&face| body.boxed(face, eps)).collect()
}

impl Other<'_> {
    /// Whether a face of it on its surface `on` stands in a box meeting one of
    /// `rooms`.
    fn faces_one_of(&self, rooms: &[Room], on: SurfaceId, eps: f64) -> bool {
        let mine = self.rooms.get_or_init(|| {
            (self.body.face_ids())
                .map(|face| (self.body.face(face).surface, self.body.boxed(face, eps)))
                .collect()
        });
        (mine.iter().filter(|(surface, _)| *surface == on)).any(|(_, [low, high])| {
            (rooms.iter()).any(|[from, to]| low.cmple(*to).all() && from.cmple(*high).all())
        })
    }
}
