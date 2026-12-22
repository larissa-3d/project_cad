//! A surface that never passes through itself.

use super::{Flaw, Triangle};
use crate::brep::crossing::whole::first_crossing;

#[cfg(test)]
use super::{NEAR, reach};
#[cfg(test)]
use crate::brep::crossing::Pair;
#[cfg(test)]
use crate::brep::crossing::whole::{Face, pairs};

/// Whether no face of a surface crosses another, or lies on another, as
/// `brep::crossing::whole` reads it: the definition the kernel itself cuts
/// a drawing again by.
pub fn uncrossed(triangles: &[Triangle]) -> Result<(), Flaw> {
    match first_crossing(triangles) {
        None => Ok(()),
        Some((one, other)) => Err(Flaw::Crossing {
            first: Box::new(triangles[one]),
            second: Box::new(triangles[other]),
        }),
    }
}

#[cfg(test)]
mod tests;
