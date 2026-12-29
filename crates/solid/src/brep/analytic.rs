//! The bodies a step can be taken on.

use std::ops::Deref;

use super::Declined;
use super::curve::Curve;
use super::surface::Surface;
use super::topology::Body;

/// A body no face and no edge of which is a free form. Only
/// [`Body::analytic`] makes one, so a step that asks for it cannot be taken on
/// any other.
#[derive(Clone, Copy)]
pub(crate) struct Analytic<'a>(&'a Body);

impl Deref for Analytic<'_> {
    type Target = Body;

    fn deref(&self) -> &Body {
        self.0
    }
}

impl Body {
    pub(crate) fn analytic(&self) -> Result<Analytic<'_>, Declined> {
        let free = (self.surfaces.iter()).any(|surface| matches!(surface, Surface::Spline(_)))
            || (self.curves.iter()).any(|curve| matches!(curve, Curve::Spline(_)));
        if free {
            Err(Declined::FreeForm)
        } else {
            Ok(Analytic(self))
        }
    }
}
