//! Decision 2, once per pair of surfaces whose faces, one of each operand,
//! stand in boxes that meet: the curves the pair shares, registered as lying
//! on both, and the points where such a curve crosses itself, where two
//! cylinders only touch, or where a cone's apex stands on the other surface.
//! A pair whose curve the kernel does not build, or one whose drawing may
//! cross and not let through (`doubt.rs`) — two walls standing too near each
//! other where their faces may meet (#577, #706, #720), a hole in the flank
//! of a pointed cone (#711) — declines the operation
//! unless its faces stand clear of each other, or, a band of a torus against
//! a plane or a cylinder along its axis, only touch where a circle of the
//! band meets the other (#700); a plane at a slant to a wall whose faces
//! stand clear is passed by first, whatever its pair makes, so that the conic
//! it cuts is registered only where two faces may meet along it.
//!
//! The boxes only spare the pairs that cannot meet; they decide nothing
//! else. A box round a face at a slant is loose, which costs a pair related
//! for nothing where the relation is built, and is decided on the faces
//! themselves where it is not.

use std::collections::BTreeSet;

use glam::DVec3;

use super::clear::{clear, touching};
use super::doubt::Near;
use super::operands::Operands;
use crate::brep::Declined;
use crate::brep::canonical::Registry;
use crate::brep::curve::Wall;
use crate::brep::domain::Location;
use crate::brep::relation::{Relation, at_a_slant, grazed, relation, too_near_to_build};
use crate::brep::surface::Surface;
use crate::brep::topology::{FaceId, SurfaceId};

/// A point a relation says must be a corner, on both surfaces of its pair
/// and on the registered curves passing through it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Special {
    pub point: DVec3,
    pub surfaces: [SurfaceId; 2],
    pub curves: Vec<usize>,
}

/// The special points, and the pairs related. Asked to let through the pairs
/// whose drawing may cross, a boolean that finds none is declined here: it
/// would answer as it did when they were declined.
pub(super) fn related(
    operands: &Operands,
    registry: &mut Registry,
) -> Result<(Vec<Special>, BTreeSet<[SurfaceId; 2]>), Declined> {
    let list = &operands.surfaces.list;
    let mut special = Vec::new();
    let mut done = BTreeSet::new();
    let mut let_through = false;
    for one in 0..list.len() {
        for other in one + 1..list.len() {
            let pair = [SurfaceId(one as u32), SurfaceId(other as u32)];
            if !facing(operands, pair) {
                continue;
            }
            done.insert(pair);
            let scale = operands.scale_of(pair);
            if at_a_slant(&list[one], &list[other], scale) && clear(operands, pair) {
                continue;
            }
            let found = relation(&list[one], &list[other], scale);
            let within = operands.meeting(pair);
            let meets = matches!(found, Relation::Meet(_));
            let refused = found == Relation::Unsupported;
            if refused
                || meets && on_a_pointed_face(operands, pair, &found)
                || meets && too_near_to_build(&list[one], &list[other], &within, scale)
                || (meets || found == Relation::Apart) && grazing(operands, pair, &within)
            {
                if refused && touching(operands, pair) || clear(operands, pair) {
                    continue;
                }
                if refused || operands.too_near == Near::Declined {
                    return Err(Declined::Unsupported);
                }
                let_through = true;
            }
            let ranks: Vec<usize> = found
                .curves()
                .into_iter()
                .map(|curve| registry.register(curve, &pair))
                .collect();
            match &found {
                Relation::Meet(meeting) => {
                    for node in &meeting.nodes {
                        special.push(Special {
                            point: node.point,
                            surfaces: pair,
                            curves: node
                                .on
                                .iter()
                                .map(|(component, _)| ranks[*component as usize])
                                .collect(),
                        });
                    }
                    if let Some(point) = meeting.contact {
                        special.push(Special {
                            point,
                            surfaces: pair,
                            curves: Vec::new(),
                        });
                    }
                }
                Relation::Rulings {
                    apex: Some(point), ..
                }
                | Relation::Ruling {
                    apex: Some(point), ..
                } => special.push(Special {
                    point: *point,
                    surfaces: pair,
                    curves: ranks.clone(),
                }),
                Relation::Apex(point) => special.push(Special {
                    point: *point,
                    surfaces: pair,
                    curves: Vec::new(),
                }),
                Relation::Meridians { poles, .. } => {
                    for pole in poles {
                        special.push(Special {
                            point: *pole,
                            surfaces: pair,
                            curves: ranks.clone(),
                        });
                    }
                }
                Relation::Apart
                | Relation::Same { .. }
                | Relation::Line(_)
                | Relation::Lines(_)
                | Relation::Tangent(_)
                | Relation::Parallel(_)
                | Relation::Circle(_)
                | Relation::Rims(_)
                | Relation::Rulings { apex: None, .. }
                | Relation::Ruling { apex: None, .. }
                | Relation::Conic(_)
                | Relation::Unsupported => {}
            }
        }
    }
    if operands.too_near == Near::Built && !let_through {
        return Err(Declined::Unsupported);
    }
    Ok((special, done))
}

/// Every other pair of surfaces a registered curve lies on both of, related
/// too, so that every curve such a pair shares is registered — the other line
/// where a plane cuts a cylinder, though no edge runs along it — and a corner
/// lying on both is told which of them it stands on. A curve a pair shares
/// may come to lie on a third surface, making pairs of its own: they are
/// related in turn, until none is left. A pair of one operand alone is not
/// the boolean's to decline.
pub(super) fn completed(
    operands: &Operands,
    registry: &mut Registry,
    done: &BTreeSet<[SurfaceId; 2]>,
) {
    let mut related = done.clone();
    let list = &operands.surfaces.list;
    loop {
        let mut pairs = BTreeSet::new();
        for registered in &registry.list {
            let support = &registered.support;
            for (index, &one) in support.iter().enumerate() {
                for &other in &support[index + 1..] {
                    if !related.contains(&[one, other]) {
                        pairs.insert([one, other]);
                    }
                }
            }
        }
        if pairs.is_empty() {
            return;
        }
        for [one, other] in pairs {
            related.insert([one, other]);
            let found = relation(
                &list[one.0 as usize],
                &list[other.0 as usize],
                operands.scale_of([one, other]),
            );
            for curve in found.curves() {
                registry.register(curve, &[one, other]);
            }
        }
    }
}

/// Whether a face of one operand on one surface of the pair and a face of
/// the other on the other surface stand in boxes that meet.
pub(super) fn facing(operands: &Operands, [one, other]: [SurfaceId; 2]) -> bool {
    let on = |operand: usize, surface: SurfaceId| -> &[FaceId] {
        &operands.lying[operand][surface.0 as usize]
    };
    let near = |firsts: &[FaceId], seconds: &[FaceId]| {
        firsts
            .iter()
            .any(|first| seconds.iter().any(|second| operands.near(*first, *second)))
    };
    near(on(0, one), on(1, other)) || near(on(0, other), on(1, one))
}

/// Whether the cone and the wall of a pair graze (`relation/nearly_parallel.rs`)
/// at a place standing on a face of one operand on one surface of the pair
/// and on a face of the other operand on the other, its foot on each read
/// against the faces lying there within the sag the place is read at, a
/// face whose boundary cannot be traced read as holding it. The boxes
/// `within` round the faces only spare the places that cannot be on them: a
/// slot's drafted round end, leaving its front a few degrees short of the
/// ruling nearest a fillet's round tangent to that front, stands in the
/// round's box at that ruling, though no triangle of it is drawn there
/// (#907).
fn grazing(operands: &Operands, pair: [SurfaceId; 2], within: &[[DVec3; 2]]) -> bool {
    let list = &operands.surfaces.list;
    let [one, other] = pair;
    let places = grazed(
        &list[one.0 as usize],
        &list[other.0 as usize],
        within,
        operands.scale_of(pair),
    );
    places.into_iter().any(|(place, room)| {
        let on = |operand: usize, surface: SurfaceId| {
            let shared = &list[surface.0 as usize];
            let foot = shared.point(shared.parameters(place));
            operands
                .located(operand, surface, foot, room)
                .map_or(true, |located| {
                    located
                        .iter()
                        .any(|(_, location)| *location != Location::Outside)
                })
        };
        on(0, one) && on(1, other) || on(0, other) && on(1, one)
    })
}

/// Whether a curve read along a cone's rulings (`meet/ruled.rs`) has a
/// component that does not go round the axis of a cone of the pair — a hole
/// in its side — while a face of that cone, in either operand, holds its
/// apex: a pole within it, or a corner at it. In the cone's chart the apex
/// is a line, and a fan from it beside such a hole may lay two edges along
/// one ruling, its triangles crossing (#577): such a pair is let through
/// only once the boolean is declined, and the body kept where its drawing
/// holds (#711). A component going round the axis parts the apex from the
/// rest, and is built at the first asking.
fn on_a_pointed_face(operands: &Operands, pair: [SurfaceId; 2], found: &Relation) -> bool {
    let Relation::Meet(meeting) = found else {
        return false;
    };
    let eps = operands.scale.eps();
    pair.into_iter().any(|surface| {
        let Surface::Cone(cone) = operands.surfaces.list[surface.0 as usize] else {
            return false;
        };
        let aside = meeting
            .components
            .iter()
            .any(|meet| meet.winds_round(&Wall::Cone(cone)) == Some(false));
        let apex = cone.apex();
        aside
            && (0..2).any(|operand| {
                let body = operands.bodies[operand];
                operands.lying[operand][surface.0 as usize]
                    .iter()
                    .any(|&face| {
                        !body.poles_held(face).is_empty()
                            || body.face(face).loops.iter().flatten().any(|coedge| {
                                body.edge(coedge.edge)
                                    .ends
                                    .iter()
                                    .flatten()
                                    .any(|vertex| body.vertex(*vertex).point.distance(apex) <= eps)
                            })
                    })
            })
    })
}
