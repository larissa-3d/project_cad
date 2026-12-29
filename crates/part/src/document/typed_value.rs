//! What a value typed for a dimension means to the part, before anything is
//! recorded, and what a dimension then reads.

use larissa_sketch::{DimensionTarget, InPlace};

use super::PartDocument;
use crate::formula::Formula;

/// How a value typed for a dimension is to be taken.
#[derive(Clone, Debug, PartialEq)]
pub enum TypedValue {
    /// An angle a rule says without a number: the rule goes in its place.
    Rule(InPlace),
    /// It would lay the two traits of the angle parallel, or past a half turn.
    WouldLayParallel,
    /// The dimension already holds it, written the same way.
    Unchanged,
    /// A value to set.
    Value,
}

impl PartDocument {
    /// What a dimension reads, in millimetres or degrees: the value given of
    /// one that drives, what the drawing measures now of a readout, the value
    /// kept with it being of when it was laid. Nothing where none is laid.
    pub fn shown_value(&self, sketch: usize, target: DimensionTarget) -> Option<f64> {
        let laid = self.sketches().get(sketch)?.dimension_of(target)?;
        let measured = laid.driven.then(|| self.measured(sketch, target));
        Some(measured.flatten().unwrap_or(laid.value))
    }

    /// Reads `value`, which `written` comes to, typed for the dimension on
    /// `target`. `exact_angles_lay_rules` says whether an angle of exactly 0,
    /// 90 or 180 degrees is a rule rather than a number.
    pub fn typed_value(
        &self,
        sketch: usize,
        target: DimensionTarget,
        written: &Formula,
        value: f64,
        exact_angles_lay_rules: bool,
    ) -> TypedValue {
        let drawing = &self.sketches()[sketch];
        // Only a number typed as such: a value written from a variable would
        // lose its link to it, and stays a dimension.
        if exact_angles_lay_rules
            && written.as_number().is_some()
            && let Some(in_place) = drawing.rule_in_place_of(target, value)
        {
            return TypedValue::Rule(in_place);
        }
        if !target.takes(value) {
            return TypedValue::WouldLayParallel;
        }
        // The same value twice must not repeat an identical step in the
        // history — though the same number written from a variable, or no
        // longer from one, is a step: it changes what the value follows.
        let held = drawing.dimension_of(target).is_some_and(|dimension| {
            same_value(dimension.value, value) && dimension.written == written.note()
        });
        match held {
            true => TypedValue::Unchanged,
            false => TypedValue::Value,
        }
    }
}

/// Whether two values are one to the user: far under the tenth of a micron they
/// are shown to, and over the noise of working one out from the drawing.
pub fn same_value(first: f64, second: f64) -> bool {
    (first - second).abs() <= 1e-9 * first.abs().max(second.abs()).max(1.0)
}
