//! The curve a cone meets another wall along, read once per pair and kept:
//! finding where `D` vanishes costs hundreds of evaluations, and each point
//! asked of the curve would pay it again.

use std::cell::RefCell;
use std::rc::Rc;

use glam::DVec3;

use super::ruled::Ruled;
use crate::brep::curve::Wall;
use crate::brep::surface::Cone;

/// How many pairs of a cone and a wall the reading of their curve, or the
/// want of one, is kept for. The pair last asked comes first, so a run of
/// points along one curve finds it at once; a cone a body bores in more
/// places than this is read again.
const KEPT: usize = 256;

/// A pair of a cone and a wall, and its reading or the want of one.
type Kept = (Wall, Wall, Option<Rc<Ruled>>);

thread_local! {
    static READ: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

/// The curve a cone meets another wall along, read once per pair; none
/// where it is not read along the cone's rulings, kept too, or against a
/// sphere or a torus, which no reading of rulings takes.
pub(super) fn ruled(cone: &Wall, other: &Wall) -> Option<Rc<Ruled>> {
    let (Wall::Cone(own), Wall::Cylinder(_) | Wall::Elliptic(_) | Wall::Cone(_)) = (cone, other)
    else {
        return None;
    };
    READ.with(|read| {
        let mut read = read.borrow_mut();
        if let Some(rank) = read
            .iter()
            .position(|(one, two, _)| one == cone && two == other)
        {
            read[..=rank].rotate_right(1);
            return read[0].2.clone();
        }
        let ruled = Ruled::of(own, other).map(Rc::new);
        read.truncate(KEPT - 1);
        read.insert(0, (*cone, *other, ruled.clone()));
        ruled
    })
}

/// Whether a cone's rulings meet `other` in a true quadratic all round, or,
/// `other` a cone, the other's rulings meet the first so: the pairs
/// `ruled.rs` reads.
pub(in crate::brep) fn steady(cone: &Cone, other: &Wall) -> bool {
    ruled(&Wall::Cone(*cone), other).is_some()
        || matches!(other, Wall::Cone(_) if ruled(other, &Wall::Cone(*cone)).is_some())
}

/// Where the rulings of a cone come nearest `other` — at each angle where
/// `D` turns, the double root, kept on the cone's own nappe — read along the
/// cone's rulings or, `other` a cone, along its own: where two walls that
/// do not quite meet come closest, or barely cross. Each point comes with
/// the wall it lies on, the cone whose rulings it was read along.
pub(in crate::brep) fn nearest_approaches(cone: &Cone, other: &Wall) -> Vec<(DVec3, Wall)> {
    let mut readings = vec![(Wall::Cone(*cone), ruled(&Wall::Cone(*cone), other))];
    if let Wall::Cone(_) = other {
        readings.push((*other, ruled(other, &Wall::Cone(*cone))));
    }
    readings
        .into_iter()
        .filter_map(|(on, read)| Some((on, read?)))
        .flat_map(|(on, read)| read.nearest().into_iter().map(move |point| (point, on)))
        .collect()
}
