//! The areas of the drawing and the crossings of its curves, walked once and
//! kept until something the walk reads changes.
//!
//! Each sketch keeps its own: two shown at once, or a drawing and the copy a
//! drag moves, would otherwise take each other's place at every reading.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::discriminant;
use std::sync::Arc;

use glam::DVec2;

use super::Sketch;
use crate::chamfer::Chamfer;
use crate::circle::Circle;
use crate::corner_cut::{CornerCut, CutShape};
use crate::regions::Region;

/// What a walk found, against a print of the drawing it was made on.
type Kept<T> = RefCell<Option<(u64, Arc<[T]>)>>;

/// The last walk of each.
#[derive(Clone, Debug, Default)]
pub(super) struct KeptWalks {
    areas: Kept<Region>,
    crossings: Kept<DVec2>,
}

/// What `kept` holds for this print, or what `walk` gives, kept in its place.
fn once<T>(kept: &Kept<T>, print: u64, walk: impl FnOnce() -> Vec<T>) -> Arc<[T]> {
    if let Some((was, found)) = kept.borrow().as_ref()
        && *was == print
    {
        return found.clone();
    }
    let found: Arc<[T]> = walk().into();
    *kept.borrow_mut() = Some((print, found.clone()));
    found
}

impl Sketch {
    /// The areas [`Sketch::regions`] gives, shared rather than copied: for what
    /// reads them at every frame.
    pub fn shared_regions(&self) -> Arc<[Region]> {
        once(&self.walked.areas, self.print_of_what_is_walked(), || {
            self.walk_regions()
        })
    }

    /// Every place two curves of the drawing run through without a point of
    /// the drawing's own standing there.
    ///
    /// A crossing a point already occupies is that point, and is not reported
    /// twice.
    pub fn crossings(&self) -> Vec<DVec2> {
        once(
            &self.walked.crossings,
            self.print_of_what_is_walked(),
            || self.walk_crossings(),
        )
        .to_vec()
    }

    /// Everything the areas and the crossings answer to, in one number: the
    /// shapes, where they stand, and what is construction or erased. Neither
    /// the rules nor the values, which the walk reads nothing of.
    fn print_of_what_is_walked(&self) -> u64 {
        let mut print = DefaultHasher::new();
        for point in &self.points {
            hash_all(&point.to_array(), &mut print);
        }
        self.segments.hash(&mut print);
        self.arcs.hash(&mut print);
        self.ellipses.hash(&mut print);
        self.erased.hash(&mut print);
        self.points.len().hash(&mut print);
        self.circles.len().hash(&mut print);
        for circle in &self.circles {
            let Circle {
                center,
                radius,
                construction,
            } = circle;
            (center, construction).hash(&mut print);
            hash_all(&[*radius], &mut print);
        }
        for cut in &self.corner_cuts {
            let CornerCut {
                corner,
                sides,
                shape,
                construction,
                group: _,
            } = cut;
            (corner, sides, construction).hash(&mut print);
            hash_shape(shape, &mut print);
        }
        print.finish()
    }
}

fn hash_shape(shape: &CutShape, print: &mut DefaultHasher) {
    discriminant(shape).hash(print);
    match shape {
        CutShape::Fillet { radius } => hash_all(&[*radius], print),
        CutShape::Chamfer(chamfer) => {
            discriminant(chamfer).hash(print);
            match *chamfer {
                Chamfer::Equal(reach) => hash_all(&[reach], print),
                Chamfer::Angled { along, degrees } => hash_all(&[along, degrees], print),
                Chamfer::Sided { first, second } => hash_all(&[first, second], print),
            }
        }
    }
}

fn hash_all(values: &[f64], print: &mut DefaultHasher) {
    for value in values {
        value.to_bits().hash(print);
    }
}
