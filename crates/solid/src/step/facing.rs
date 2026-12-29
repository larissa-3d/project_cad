//! A solid read from a file held to the way its faces face: matter behind
//! each face, which the kernel's own winding finds a little behind a point
//! inside it. A face the file writes facing into its solid — its sense
//! turned against its loops and its neighbours' — is no body to read, even
//! where the kernel builds one, and a body enclosing no matter is none
//! either.
//!
//! Most such faces never come this far: a flat, a round or elliptic wall or a
//! cone turned over in its loops is refused by them before the body is drawn
//! ([`Body::turned_over`]). What is told here is what the loops of a face
//! alone do not say: a whole shell facing in, a ball or a ring facing in, a
//! shell running through itself.
//!
//! The matter is sought behind a place of the face that can be trusted: no
//! other face, nor an edge, is met near it along its normal, on either side, or
//! nothing would tell the back of the face from that of the other. What touches
//! the face there at a point, or along a line, does not at another place
//! (#1350). It is sought halfway to the next face the normal may meet, so that
//! a sheet thinner than the step is never stepped across, wherever it stands
//! (#1346). One place can still miscount the two sides of a sheet that thin, so
//! the first that can be trusted settles a face it finds matter behind, and a
//! face is refused only where most of those that can be trusted find none. The
//! tolerance is that of the body's reach, whatever slack its corners ask for
//! (#1290): so many slacks behind a face would step out through the far side of
//! the part.
//!
//! What is left untold is not refused, whichever way it faces, unless the body
//! as a whole encloses no matter. A face with no place to trust — of a sheet
//! thinner than that nearness, or narrower than the tolerance — is one, and a
//! face its places are evenly divided on another. So is a part of a ball or of
//! a ring turned over where no other face of the part is on that ball or ring,
//! the nose of a hole or a bead: it is the other part of it, and where the
//! faces round it agree, the file describes another solid, whole. Where there
//! is another, that other part lies on top of it. Two faces of one sound body
//! never share a place inside both, so a face one of whose places another of
//! its ball or ring holds is refused, though either of the two may be the one
//! turned over. The two sides of a sheet are of two balls or rings, however
//! thin it is.

use std::iter::once_with;

use glam::DVec2;

use crate::brep::{Body, Face, FaceId, Listing, Location, Rays, Scale, Surface, gap};

/// How many of the kernel's tolerances behind a face its matter is sought
/// at most: far enough to stand on one side of it.
const BEHIND: f64 = 1e4;

/// Where in a face its matter is sought behind it besides its middle, as shares
/// of a strip and of a chord of its domain: with no simple ratio between them,
/// so that no line of the face runs through many of them.
const ELSEWHERE: [[f64; 2]; 4] = [[0.29, 0.37], [0.71, 0.61], [0.37, 0.77], [0.61, 0.23]];

/// The first face of a ball or of a ring another face of the same one holds a
/// place of inside, further from its border than the body's tolerance and from
/// the poles of the chart it is read in, by the ranks it answers to in the
/// listing. The body takes for one the two sides of a sheet thinner than that:
/// one ball is what `listing` gives as one, to rounding, about whichever axis
/// it is written.
pub(super) fn covered<'a>(body: &'a Body, listing: &Listing) -> Option<&'a [u32]> {
    let written = |face: &Face| &listing.faces[face.numbers[0] as usize].surface;
    let of_one = |one: &Face, other: &Face| {
        let one_round = match written(one) {
            Surface::Sphere(_) => true,
            Surface::Torus(_) => one.surface == other.surface,
            _ => false,
        };
        one_round && gap(written(one), written(other)) <= body.told()
    };
    let holds = |other: FaceId, face: FaceId| {
        let [own, others] = [face, other].map(|face| body.surface(body.face(face).surface));
        places(body, face).any(|at| {
            let there = others.parameters(own.point(at));
            body.locate(other, there, body.scale.eps()) == Ok(Location::Inside)
        })
    };
    let on_another = |&face: &FaceId| {
        (body.face_ids())
            .filter(|&other| other != face && of_one(body.face(face), body.face(other)))
            .any(|other| holds(other, face))
    };
    (body.face_ids().find(on_another)).map(|face| body.face(face).numbers.as_slice())
}

/// The first face that the kernel finds no matter behind, by the ranks it
/// answers to in the listing; the first of all where there is none such and the
/// body encloses no matter all the same, or is not weighed.
pub(super) fn inside_out(body: &Body) -> Option<&[u32]> {
    let eps = Scale::of(body.scale.reach()).eps();
    let rays = body.rays(eps);
    (body.face_ids())
        .find(|&face| faces_in(body, &rays, face, eps))
        .or_else(|| {
            let volume = body.volume();
            (body.face_ids().next()).filter(|_| volume.is_nan() || volume <= 0.0)
        })
        .map(|face| body.face(face).numbers.as_slice())
}

/// Whether most of the places of `face` that can be trusted have no matter
/// behind them. Its middle comes first, in however narrow a strip it stands, and
/// the others are asked only where the first to be trusted has none.
fn faces_in(body: &Body, rays: &Rays, face: FaceId, eps: f64) -> bool {
    let mut backed = places(body, face)
        .filter_map(|at| wraps_behind(body, rays, face, at, eps))
        .map(|wraps| wraps == 1);
    if backed.next() != Some(false) {
        return false;
    }
    let (right, wrong): (Vec<bool>, Vec<bool>) = backed.partition(|&backed| backed);
    1 + wrong.len() > right.len()
}

/// The places `face` is looked at from: its middle, then those elsewhere in it.
fn places(body: &Body, face: FaceId) -> impl Iterator<Item = DVec2> {
    let elsewhere = (ELSEWHERE.into_iter()).map(move |shares| body.point_inside_at(face, shares));
    once_with(move || body.point_inside(face))
        .chain(elsewhere)
        .filter_map(|at| at.ok()?)
}

/// How many times the body wraps what stands behind the place `at` of `face`;
/// none where that place cannot be trusted.
fn wraps_behind(body: &Body, rays: &Rays, face: FaceId, at: DVec2, eps: f64) -> Option<i32> {
    let lying = body.face(face);
    let surface = body.surface(lying.surface);
    let point = surface.point(at);
    let inward = surface.normal(at) * if lying.flipped { 1.0 } else { -1.0 };
    let next = rays.clear_from(face, point, inward, Scale::HAIR * eps)?;
    let behind = point + inward * (next / 2.0).min(BEHIND * eps);
    rays.winding(behind).ok()
}
