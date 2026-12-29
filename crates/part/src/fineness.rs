//! How near its true surfaces a part is written out in triangles.

use larissa_solid::{Body, stl};

/// The levels an STL file is written at, by hand or by command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fineness {
    Coarse,
    Normal,
    Fine,
}

impl Fineness {
    /// The furthest a triangle stands from the part, in millimetres.
    pub fn gap(self) -> f64 {
        match self {
            Self::Coarse => 0.1,
            Self::Normal => 0.02,
            Self::Fine => 0.005,
        }
    }

    /// The level to suggest when this one does not cover `bodies` whole: the
    /// first of the others that does, the coarser tried first.
    pub fn covering_instead(self, bodies: &[Body], millimetres_per_unit: f64) -> Option<Self> {
        self.in_place()
            .into_iter()
            .find(|level| stl::of_bodies(bodies, level.gap(), millimetres_per_unit).is_ok())
    }

    fn in_place(self) -> [Self; 2] {
        match self {
            Self::Fine => [Self::Normal, Self::Coarse],
            Self::Normal => [Self::Coarse, Self::Fine],
            Self::Coarse => [Self::Normal, Self::Fine],
        }
    }
}
