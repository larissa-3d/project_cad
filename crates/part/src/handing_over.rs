//! A drawing handed over to the kernel: the areas a step of matter stands on,
//! read on a copy whose arcs and traits held tangent meet truly tangent, so that
//! the edges raised from them can be blended; and the step made from that copy,
//! or from the drawing as it stands where the kernel declines the copy (#1407).
//!
//! The drawing the part keeps is never touched: squared, it would read as freer
//! than it is.
//!
//! Two steps on one drawing share their walls to the bit. The copy is squared a
//! whole figure at a time, each the same whatever is asked with it, and every
//! area reached from the step's own through shared borders has its figures
//! squared with them. The two may stand a hair apart only where the kernel
//! declines one step's copy and takes the other's, or where the copy no longer
//! encloses the areas the drawing does for one of them and not for the other.

use std::collections::BTreeSet;

use larissa_sketch::{Area, CurveId, Region, SegmentId, Sketch};
use larissa_solid::{Body, Declined};

use crate::broken::Broken;
use crate::history::{ExtrusionMode, RevolutionAxis};
use crate::state::PartState;

/// A drawing, the areas of it a step stands on, and whether one it stood on is
/// no longer enclosed.
pub(crate) struct Handed {
    pub(crate) drawing: Sketch,
    pub(crate) areas: Vec<Region>,
    pub(crate) lost: bool,
}

/// What a step of matter makes from a drawing handed over.
pub(crate) trait Tool {
    fn lost(&self) -> bool;
    /// The matter alone, numbered above the part's.
    fn tool(&self, part: &Body) -> Result<Body, Declined>;
    /// Counts a body past the numbers the step would have named.
    fn count_past(&self, body: &mut Body);
}

impl PartState {
    /// The areas of a sketch a step stands on, as its drawings are to be tried
    /// in turn: the copy set square, where anything was to be, then the drawing
    /// as it stands. `about` is the trait a turn goes about, squared with them.
    pub(crate) fn handed_over(
        &self,
        index: usize,
        areas: &[Area],
        about: Option<SegmentId>,
    ) -> Vec<Handed> {
        let Some(drawn) = self.sketches.get(index) else {
            return Vec::new();
        };
        let regions = drawn.shared_regions();
        // The name an area was given at the click is followed through every cut
        // made since, and then asked of the drawing.
        let ranks: Vec<usize> = (areas.iter())
            .filter_map(|area| self.area_rank(index, area, &regions))
            .collect();
        let handed = |drawing: Sketch, regions: &[Region]| Handed {
            drawing,
            areas: ranks.iter().map(|rank| regions[*rank].clone()).collect(),
            lost: ranks.len() < areas.len(),
        };
        let mut curves = curves_reached(&regions, &ranks);
        curves.extend(about.map(CurveId::Segment));
        let squared = drawn
            .squared_along(&curves, self.scale())
            .map(|squared| (squared.shared_regions(), squared))
            .filter(|(again, _)| enclose_alike(again, &regions))
            .map(|(again, squared)| handed(squared, &again));
        (squared.into_iter())
            .chain([handed(drawn.clone(), &regions)])
            .collect()
    }

    /// Joins the first of these tools the kernel takes to the part, or takes it
    /// out. Declined with the last of them, the step is broken, and counted past
    /// the numbers it would have given its faces.
    pub(crate) fn make<T: Tool>(&mut self, tried: impl Iterator<Item = T>, mode: ExtrusionMode) {
        let mut declined = None;
        for step in tried {
            self.forget_the_ghost();
            let made = step.tool(&self.body).and_then(|tool| {
                if !self.shows(&tool, mode) {
                    step.count_past(&mut self.body);
                    return Ok(());
                }
                self.combine(tool, mode)
            });
            match made {
                Ok(()) => {
                    // An area the drawing no longer encloses raises nothing,
                    // which is a size that no longer holds.
                    if step.lost() {
                        self.broke(Broken::Operation(self.replaying));
                    }
                    return;
                }
                Err(reason) => declined = Some((step, reason)),
            }
        }
        if let Some((step, reason)) = declined {
            self.declined_with(reason, |body| step.count_past(body));
        }
    }
}

impl RevolutionAxis {
    /// The trait of the drawing the axis is, when it is one.
    pub(crate) fn drawn(self) -> Option<SegmentId> {
        match self {
            Self::Segment(segment) => Some(segment),
            Self::Sketch(_) => None,
        }
    }
}

/// The curves around these areas and their holes, and around every area reached
/// from them through a border two share. A corner of a shared border may be the
/// neighbour's alone to say, and has to stand in one place for both.
fn curves_reached(regions: &[Region], ranks: &[usize]) -> BTreeSet<CurveId> {
    let around = |region: &Region| region.bounds().concat();
    let mut curves: BTreeSet<CurveId> = (ranks.iter().map(|rank| &regions[*rank]))
        .flat_map(|region| {
            let holes = region.holes.iter().flat_map(|hole| hole.bounds.concat());
            around(region).into_iter().chain(holes)
        })
        .collect();
    let mut left: Vec<Vec<CurveId>> = regions.iter().map(around).collect();
    loop {
        let (reached, others): (Vec<_>, Vec<_>) = (left.into_iter())
            .partition(|around| around.iter().any(|curve| curves.contains(curve)));
        if reached.is_empty() {
            return curves;
        }
        curves.extend(reached.into_iter().flatten());
        left = others;
    }
}

/// Whether two readings of one drawing enclose the same areas in the same order.
fn enclose_alike(one: &[Region], other: &[Region]) -> bool {
    one.len() == other.len()
        && (one.iter().zip(other)).all(|(one, other)| {
            one.bounds() == other.bounds()
                && one.depth == other.depth
                && one.holes.len() == other.holes.len()
                && (one.holes.iter().zip(&other.holes))
                    .all(|(one, other)| one.bounds == other.bounds)
        })
}
