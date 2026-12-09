//! The unit a solid's lengths are written in, as millimetres: the length
//! unit the context of the representation holding the solid assigns, a metre
//! with or without a prefix, or a unit converted from another.

use super::text::Value;
use super::{Entity, Exchange};
use crate::step::Unread;

impl Exchange {
    /// How many millimetres one of the file's lengths stands for, by the
    /// length unit the context of the solid's representation assigns. A file
    /// that gives no such unit is malformed; a unit read as no length is
    /// declined by its number.
    pub(super) fn length_unit(&self, solid: usize) -> Result<f64, Unread> {
        let context = (self.context_of(solid)).ok_or(Unread::Malformed {
            entity: Some(solid),
        })?;
        let malformed = Unread::Malformed {
            entity: Some(context),
        };
        let assigned = (self.part(context, "GLOBAL_UNIT_ASSIGNED_CONTEXT"))
            .ok_or_else(|| malformed.clone())?;
        let unit = (assigned.references(0)?.into_iter())
            .find(|&unit| self.part(unit, "LENGTH_UNIT").is_some())
            .ok_or(malformed)?;
        (self.millimetres(unit)).ok_or(Unread::UnheldUnit { entity: unit })
    }

    /// The context of the representation that holds the solid among its
    /// items.
    fn context_of(&self, solid: usize) -> Option<usize> {
        let holds = |items: &[Value]| {
            (items.iter()).any(|item| matches!(item, Value::Reference(number) if *number == solid))
        };
        self.instances
            .values()
            .find_map(|records| match records.as_slice() {
                [record] if record.keyword.ends_with("REPRESENTATION") => {
                    match record.values.as_slice() {
                        [_, Value::List(items), Value::Reference(context)] if holds(items) => {
                            Some(*context)
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
    }

    /// The millimetres a unit stands for, each conversion followed down to
    /// the metre it is told in; none for a unit of anything else, or a
    /// conversion that comes back on itself.
    fn millimetres(&self, mut unit: usize) -> Option<f64> {
        let mut factor = 1.0;
        for _ in 0..self.instances.len() {
            if let Some(si) = self.part(unit, "SI_UNIT") {
                return Some(factor * si.metre()?);
            }
            let conversion = self.part(unit, "CONVERSION_BASED_UNIT")?;
            let measure =
                (self.expect(conversion.reference(1).ok()?, "LENGTH_MEASURE_WITH_UNIT")).ok()?;
            factor *= measure.measure(0)?;
            unit = measure.reference(1).ok()?;
        }
        None
    }
}

impl Entity<'_> {
    /// The millimetres an SI unit stands for: a metre, its prefix a power of
    /// ten or none.
    fn metre(&self) -> Option<f64> {
        if !matches!(self.value(1).ok()?, Value::Enumeration(name) if name == ".METRE.") {
            return None;
        }
        let exponent = match self.value(0).ok()? {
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
        Some(10f64.powi(exponent + 3))
    }

    /// A length a measure with its unit gives, typed as one.
    fn measure(&self, rank: usize) -> Option<f64> {
        match self.value(rank).ok()? {
            Value::Typed(name, values) if name == "LENGTH_MEASURE" => match values[..] {
                [Value::Number(length)] => Some(length),
                _ => None,
            },
            _ => None,
        }
    }
}
