//! A file's text read back into the listing of the solid it holds: its
//! instances parsed, then the solid walked from its shell down to its points,
//! each surface and curve read onto the kernel's own.

mod geometry;
mod shell;
mod text;

use std::collections::BTreeMap;

use super::Unread;
use crate::brep::Listing;
use text::{Record, Value};

/// The listing of the file's first manifold solid, its lengths, read in
/// millimetres, in units of `millimetres_per_unit`.
pub fn listing(text: &str, millimetres_per_unit: f64) -> Result<Listing, Unread> {
    let exchange = Exchange {
        instances: text::instances(text)?,
        millimetres_per_unit,
    };
    shell::listing(&exchange)
}

/// The instances of a file, and the unit its lengths are given back in.
struct Exchange {
    instances: BTreeMap<usize, Vec<Record>>,
    millimetres_per_unit: f64,
}

/// An instance of one record, its values read as its keyword takes them.
struct Entity<'a> {
    number: usize,
    keyword: &'a str,
    values: &'a [Value],
}

impl Exchange {
    /// The first instance of `keyword`, in the order of their numbers.
    fn first(&self, keyword: &str) -> Option<Entity<'_>> {
        self.instances
            .iter()
            .find_map(|(&number, records)| match records.as_slice() {
                [record] if record.keyword == keyword => Some(Entity {
                    number,
                    keyword: &record.keyword,
                    values: &record.values,
                }),
                _ => None,
            })
    }

    /// The instance numbered `number`: malformed where there is none, and
    /// unheld where it is complex, several records the reader takes none of.
    fn entity(&self, number: usize) -> Result<Entity<'_>, Unread> {
        match self.instances.get(&number).map(Vec::as_slice) {
            Some([record]) => Ok(Entity {
                number,
                keyword: &record.keyword,
                values: &record.values,
            }),
            Some([record, ..]) => Err(Unread::Unheld {
                entity: number,
                keyword: record.keyword.clone(),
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

    fn length(&self, millimetres: f64) -> f64 {
        millimetres / self.millimetres_per_unit
    }
}

impl Entity<'_> {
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

    fn value(&self, rank: usize) -> Result<&Value, Unread> {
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

    fn list(&self, rank: usize) -> Result<&[Value], Unread> {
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
