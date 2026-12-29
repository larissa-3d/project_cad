//! What cutting corners asks of a part, by hand or by command: whether the
//! values fit before anything is laid, and the step that lays them.

use larissa_sketch::{Corner, CutShape, CutSide, PointId, Sketch};

use crate::history::{CutAsked, Operation};

/// Why values are held back rather than laid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoFit {
    /// A corner gives the cut no place, whatever its size.
    NoRoom,
    /// Too big for the tightest corner. `largest` is the most that fits all of
    /// them, in millimetres: every length cut down by the same share.
    TooBig { largest: CutShape },
}

/// Whether `asked`, in millimetres, fits every one of these corners at once.
///
/// The largest is read down to the fourth decimal, never up: it has to fit once
/// laid.
pub fn cut_fits(
    sketch: &Sketch,
    corners: &[Corner],
    asked: CutShape,
    millimeters_per_unit: f64,
) -> Result<(), NoFit> {
    let corners: Vec<(PointId, CutSide, CutSide)> = corners
        .iter()
        .filter_map(|corner| sketch.sides_of(*corner))
        .collect();
    let share = sketch.fitting_share_at(&corners, asked.in_units(millimeters_per_unit));
    if share <= 0.0 {
        return Err(NoFit::NoRoom);
    }
    if share < 1.0 {
        let largest = asked.each_length(|value| (value * share * 1e4).floor() / 1e4);
        return Err(NoFit::TooBig { largest });
    }
    Ok(())
}

/// The step that cuts these corners as one group.
pub fn cut_laid(
    sketch: usize,
    corners: Vec<Corner>,
    asked: CutAsked,
    construction: bool,
) -> Operation {
    match asked {
        CutAsked::Fillet(radius) => Operation::Fillet {
            sketch,
            corners,
            radius,
            construction,
        },
        CutAsked::Chamfer(mode) => Operation::Chamfer {
            sketch,
            corners,
            mode,
            construction,
        },
    }
}
