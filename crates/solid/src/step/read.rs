//! A file's text read back into the listing of the one solid it holds: its
//! instances parsed, the unit its lengths are written in read, then the solid
//! walked from its shell down to its points, each surface and curve read onto
//! the kernel's own, a cone's angle in the unit the file's angles are in.

mod analytic;
mod between;
mod conic;
mod fitted;
mod geometry;
mod laid_back;
mod offset;
mod shell;
mod swept;
mod text;
mod trimmed;
mod units;

use std::collections::BTreeMap;

use super::Unread;
use crate::brep::Listing;
use text::{Record, Value};

/// The keywords of a manifold solid: one closed shell, or one with voids.
const SOLIDS: [&str; 2] = ["MANIFOLD_SOLID_BREP", "BREP_WITH_VOIDS"];

/// The records a complex instance of a curve or a surface carries that say
/// only what every one of its kind is, never which kind it is.
const GENERIC: [&str; 6] = [
    "BOUNDED_CURVE",
    "BOUNDED_SURFACE",
    "CURVE",
    "GEOMETRIC_REPRESENTATION_ITEM",
    "REPRESENTATION_ITEM",
    "SURFACE",
];

/// The listing of the file's manifold solid, its lengths, read in the unit
/// its representation assigns, in units of `millimetres_per_unit`, and the
/// number in the file of each face it lists. A file holding several is
/// declined, by how many it holds.
pub fn listing(text: &str, millimetres_per_unit: f64) -> Result<(Listing, Vec<usize>), Unread> {
    let instances = text::instances(text)?;
    let solids: Vec<usize> = (instances.iter())
        .filter(|(_, records)| {
            matches!(records.as_slice(), [record] if SOLIDS.contains(&record.keyword.as_str()))
        })
        .map(|(&number, _)| number)
        .collect();
    let solid = match solids[..] {
        [] => return Err(Unread::NoSolid),
        [solid] => solid,
        _ => {
            return Err(Unread::SeveralSolids {
                count: solids.len(),
            });
        }
    };
    let context = units::context_of(&instances, solid)?;
    let mut exchange = Exchange {
        instances,
        context,
        millimetres_per_file_unit: 1.0,
        millimetres_per_unit,
    };
    exchange.millimetres_per_file_unit = exchange.unit(&units::LENGTH)?;
    shell::listing(&exchange, solid)
}

/// The instances of a file, the context of its solid's representation, the
/// unit its lengths are written in, and the unit they are given back in.
struct Exchange {
    instances: BTreeMap<usize, Vec<Record>>,
    context: usize,
    millimetres_per_file_unit: f64,
    millimetres_per_unit: f64,
}

/// An instance of one record, its values read as its keyword takes them.
struct Entity<'a> {
    number: usize,
    keyword: &'a str,
    values: &'a [Value],
}

impl Exchange {
    /// The instance numbered `number`: malformed where there is none, and
    /// unheld where it is complex, several records the reader takes none of,
    /// named by the first that says more than what every geometric item is.
    fn entity(&self, number: usize) -> Result<Entity<'_>, Unread> {
        match self.instances.get(&number).map(Vec::as_slice) {
            Some([record]) => Ok(Entity {
                number,
                keyword: &record.keyword,
                values: &record.values,
            }),
            Some(records @ [first, ..]) => Err(Unread::Unheld {
                entity: number,
                keyword: (records.iter())
                    .find(|record| !GENERIC.contains(&record.keyword.as_str()))
                    .unwrap_or(first)
                    .keyword
                    .clone(),
            }),
            Some([]) | None => Err(Unread::Malformed {
                entity: Some(number),
            }),
        }
    }

    /// The instance `number` names, which is to be a `keyword`.
    fn expect(&self, number: usize, keyword: &str) -> Result<Entity<'_>, Unread> {
        let entity = self.entity(number)?;
        if entity.keyword == keyword {
            Ok(entity)
        } else {
            Err(entity.unheld())
        }
    }

    /// The record of `keyword` in the instance numbered `number`, alone in
    /// it or one of a complex instance's.
    fn part(&self, number: usize, keyword: &str) -> Option<Entity<'_>> {
        let records = self.instances.get(&number)?;
        let record = records.iter().find(|record| record.keyword == keyword)?;
        Some(Entity {
            number,
            keyword: &record.keyword,
            values: &record.values,
        })
    }

    fn length(&self, written: f64) -> f64 {
        written * self.millimetres_per_file_unit / self.millimetres_per_unit
    }
}

impl<'a> Entity<'a> {
    fn unheld(&self) -> Unread {
        Unread::Unheld {
            entity: self.number,
            keyword: self.keyword.to_owned(),
        }
    }

    fn malformed(&self) -> Unread {
        Unread::Malformed {
            entity: Some(self.number),
        }
    }

    fn value(&self, rank: usize) -> Result<&'a Value, Unread> {
        self.values.get(rank).ok_or_else(|| self.malformed())
    }

    fn reference(&self, rank: usize) -> Result<usize, Unread> {
        match self.value(rank)? {
            Value::Reference(number) => Ok(*number),
            _ => Err(self.malformed()),
        }
    }

    fn text(&self, rank: usize) -> Result<&str, Unread> {
        match self.value(rank)? {
            Value::Text(text) => Ok(text),
            _ => Err(self.malformed()),
        }
    }

    fn number(&self, rank: usize) -> Result<f64, Unread> {
        match self.value(rank)? {
            Value::Number(number) => Ok(*number),
            _ => Err(self.malformed()),
        }
    }

    fn flag(&self, rank: usize) -> Result<bool, Unread> {
        match self.value(rank)? {
            Value::Enumeration(flag) if flag == ".T." => Ok(true),
            Value::Enumeration(flag) if flag == ".F." => Ok(false),
            _ => Err(self.malformed()),
        }
    }

    fn list(&self, rank: usize) -> Result<&'a [Value], Unread> {
        match self.value(rank)? {
            Value::List(values) => Ok(values),
            _ => Err(self.malformed()),
        }
    }

    fn references(&self, rank: usize) -> Result<Vec<usize>, Unread> {
        let references = self.list(rank)?.iter().map(|value| match value {
            Value::Reference(number) => Ok(*number),
            _ => Err(self.malformed()),
        });
        references.collect()
    }
}
