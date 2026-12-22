//! The units a solid's lengths and angles are written in: the ones the
//! context of the representation holding the solid assigns, each an SI unit
//! with or without a prefix, or a unit converted from another.

use std::collections::BTreeMap;

use super::text::{Record, Value};
use super::{Entity, Exchange};
use crate::step::Unread;

/// What a unit of one kind is called, and how much the reader's own unit of
/// that kind its SI unit, unprefixed, stands for.
pub(super) struct Quantity {
    unit: &'static str,
    si: &'static str,
    size: f64,
    with_unit: &'static str,
    measure: &'static str,
}

/// Lengths, in millimetres.
pub(super) const LENGTH: Quantity = Quantity {
    unit: "LENGTH_UNIT",
    si: ".METRE.",
    size: 1000.0,
    with_unit: "LENGTH_MEASURE_WITH_UNIT",
    measure: "LENGTH_MEASURE",
};

/// Plane angles, in radians.
pub(super) const PLANE_ANGLE: Quantity = Quantity {
    unit: "PLANE_ANGLE_UNIT",
    si: ".RADIAN.",
    size: 1.0,
    with_unit: "PLANE_ANGLE_MEASURE_WITH_UNIT",
    measure: "PLANE_ANGLE_MEASURE",
};

/// The representation that holds `solid` among its items, and its context:
/// malformed where none does.
pub(super) fn holding(
    instances: &BTreeMap<usize, Vec<Record>>,
    solid: usize,
) -> Result<(usize, usize), Unread> {
    let holds = |items: &[Value]| {
        (items.iter()).any(|item| matches!(item, Value::Reference(number) if *number == solid))
    };
    (instances.iter())
        .find_map(|(&number, records)| match records.as_slice() {
            [record] if record.keyword.ends_with("REPRESENTATION") => {
                match record.values.as_slice() {
                    [_, Value::List(items), Value::Reference(context)] if holds(items) => {
                        Some((number, *context))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .ok_or(Unread::Malformed {
            entity: Some(solid),
        })
}

impl Exchange {
    /// How much of the reader's own unit of a quantity one of the file's
    /// stands for, by the unit of that kind the solid's context assigns. A
    /// file that assigns none is malformed; a unit read as none of that kind
    /// is declined by its number.
    pub(super) fn unit(&self, quantity: &Quantity) -> Result<f64, Unread> {
        let malformed = Unread::Malformed {
            entity: Some(self.context),
        };
        let assigned = (self.part(self.context, "GLOBAL_UNIT_ASSIGNED_CONTEXT"))
            .ok_or_else(|| malformed.clone())?;
        let unit = (assigned.references(0)?.into_iter())
            .find(|&unit| self.part(unit, quantity.unit).is_some())
            .ok_or(malformed)?;
        (self.size(unit, quantity)).ok_or(Unread::UnheldUnit { entity: unit })
    }

    /// The distance the file declares two points one under, in the reader's
    /// own unit: none where it declares none.
    pub(super) fn uncertainty(&self) -> Option<f64> {
        let assigned = self.part(self.context, "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT")?;
        (assigned.references(0).ok()?.into_iter()).find_map(|number| {
            let declared = self.expect(number, "UNCERTAINTY_MEASURE_WITH_UNIT").ok()?;
            let unit = self.size(declared.reference(1).ok()?, &LENGTH)?;
            Some(declared.measure(&LENGTH)? * unit / self.millimetres_per_unit)
        })
    }

    /// How much a unit stands for, each conversion followed down to the SI
    /// unit it is told in; none for a unit of another kind, or a conversion
    /// that comes back on itself.
    fn size(&self, mut unit: usize, quantity: &Quantity) -> Option<f64> {
        let mut factor = 1.0;
        for _ in 0..self.instances.len() {
            if let Some(si) = self.part(unit, "SI_UNIT") {
                return Some(factor * si.si(quantity)?);
            }
            let conversion = self.part(unit, "CONVERSION_BASED_UNIT")?;
            let measure = (self.expect(conversion.reference(1).ok()?, quantity.with_unit)).ok()?;
            factor *= measure.measure(quantity)?;
            unit = measure.reference(1).ok()?;
        }
        None
    }
}

impl Entity<'_> {
    /// How much an SI unit of the quantity stands for, its prefix a power of
    /// ten or none.
    fn si(&self, quantity: &Quantity) -> Option<f64> {
        if !matches!(self.value(1).ok()?, Value::Enumeration(name) if name == quantity.si) {
            return None;
        }
        let exponent: i32 = match self.value(0).ok()? {
            Value::Unset => 0,
            Value::Enumeration(prefix) => match prefix.as_str() {
                ".EXA." => 18,
                ".PETA." => 15,
                ".TERA." => 12,
                ".GIGA." => 9,
                ".MEGA." => 6,
                ".KILO." => 3,
                ".HECTO." => 2,
                ".DECA." => 1,
                ".DECI." => -1,
                ".CENTI." => -2,
                ".MILLI." => -3,
                ".MICRO." => -6,
                ".NANO." => -9,
                ".PICO." => -12,
                ".FEMTO." => -15,
                ".ATTO." => -18,
                _ => return None,
            },
            _ => return None,
        };
        let ten = 10f64.powi(exponent.abs());
        Some(if exponent < 0 {
            quantity.size / ten
        } else {
            quantity.size * ten
        })
    }

    /// The measure a measure with its unit gives, typed as the quantity's.
    fn measure(&self, quantity: &Quantity) -> Option<f64> {
        match self.value(0).ok()? {
            Value::Typed(name, values) if name == quantity.measure => match values[..] {
                [Value::Number(measure)] => Some(measure),
                _ => None,
            },
            _ => None,
        }
    }
}
