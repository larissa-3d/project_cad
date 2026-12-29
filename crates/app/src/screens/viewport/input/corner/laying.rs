//! What `Entrée` lays for the chamfer and the fillet: the operation every
//! corner taken is cut by, the values typed as the drawing measures them, and
//! a value too big held back with the largest that fits offered instead.

use larissa_part::history::{ChamferAsked, CutAsked, CutChange};
use larissa_part::{Formula, NoFit, Operation, Variables, cut_fits, cut_laid};
use larissa_sketch::{Chamfer, ChamferMode, Corner, CornerCutId, CutShape, LockedInput};

use crate::screens::SketchContext;

/// Why the values typed are held back rather than laid, as the key of the
/// sentence that says so — nothing when they fit every corner taken.
///
/// A value too big for a corner is not laid: the field offers the largest that
/// fits, and a second `Entrée` lays that.
pub(super) fn held_back(
    context: &mut SketchContext<'_>,
    index: usize,
    taken: &[Corner],
    asked: Chamfer,
    rounding: bool,
) -> Option<&'static str> {
    let sketch = context.document.sketches().get(index)?;
    let scale = context.document.scale();
    match cut_fits(sketch, taken, shape_of(rounding, asked), scale) {
        Ok(()) => None,
        Err(NoFit::NoRoom) => Some("sketch.corner_has_no_room"),
        Err(NoFit::TooBig { largest }) => {
            offer_the_largest(context, largest);
            Some("sketch.cut_too_big")
        }
    }
}

/// The operation that lays every corner taken. Whether each of them fits is
/// the drawing's business, and a corner too tight is counted and said rather
/// than stopping the rest.
///
/// Each value goes in as it was typed, so that a corner cut from the part's
/// variables follows them: `written` is what the two fields hold, as written.
pub(super) fn laying(
    index: usize,
    taken: Vec<Corner>,
    asked: Chamfer,
    rounding: bool,
    written: [Option<Formula>; 2],
    construction: bool,
) -> Operation {
    let asked = as_written(asked, rounding, written);
    cut_laid(index, taken, asked, construction)
}

/// The operation that gives a whole group its new values in place.
pub(super) fn reshaping(
    index: usize,
    cut: CornerCutId,
    asked: Chamfer,
    rounding: bool,
    written: [Option<Formula>; 2],
) -> Operation {
    Operation::CutChange(CutChange::Reshape {
        sketch: index,
        cut,
        value: as_written(asked, rounding, written),
    })
}

/// The values typed, each as it was written, so that a cut written from the
/// part's variables follows them.
fn as_written(asked: Chamfer, rounding: bool, written: [Option<Formula>; 2]) -> CutAsked {
    let [first, second] = written;
    let as_typed = |typed: Option<Formula>, number: f64| typed.unwrap_or(Formula::Number(number));
    match asked {
        Chamfer::Equal(reach) if rounding => CutAsked::Fillet(as_typed(first, reach)),
        Chamfer::Equal(reach) => CutAsked::Chamfer(ChamferAsked::Equal(as_typed(first, reach))),
        Chamfer::Angled { along, degrees } => CutAsked::Chamfer(ChamferAsked::Angled {
            along: as_typed(first, along),
            degrees: as_typed(second, degrees),
        }),
        Chamfer::Sided {
            first: near,
            second: far,
        } => CutAsked::Chamfer(ChamferAsked::Sided {
            first: as_typed(first, near),
            second: as_typed(second, far),
        }),
    }
}

/// What a fillet or a chamfer draws on a corner, for the values typed.
pub(super) fn shape_of(rounding: bool, asked: Chamfer) -> CutShape {
    match (rounding, asked) {
        (true, Chamfer::Equal(radius)) => CutShape::Fillet { radius },
        (_, chamfer) => CutShape::Chamfer(chamfer),
    }
}

/// Puts the largest values that fit into the fields, in place of those typed:
/// an angle is left as it was.
fn offer_the_largest(context: &mut SketchContext<'_>, largest: CutShape) {
    let values = match largest {
        CutShape::Fillet { radius } => [Some(radius), None],
        CutShape::Chamfer(Chamfer::Equal(reach)) => [Some(reach), None],
        CutShape::Chamfer(Chamfer::Sided { first, second }) => [Some(first), Some(second)],
        CutShape::Chamfer(Chamfer::Angled { along, .. }) => [Some(along), None],
    };
    for (rank, value) in values.into_iter().enumerate() {
        let Some(value) = value else { continue };
        let field = context.editor.live.field(rank);
        field.text = format!("{value}");
        field.take(&Variables::default());
    }
}

/// The values the tool needs, once they have all been typed. A fillet asks for
/// a radius and nothing else, whichever mode the chamfer beside it is in.
pub(super) fn typed(locked: LockedInput, mode: ChamferMode, rounding: bool) -> Option<Chamfer> {
    let first = locked.first?;
    if rounding {
        return Some(Chamfer::Equal(first));
    }
    match mode.wants() {
        1 => Some(mode.of(first, first)),
        _ => Some(mode.of(first, locked.second?)),
    }
}
