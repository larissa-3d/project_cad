//! Where along the rulings the terms of `D` are counted from (#1419), and what
//! two walls laid metres from the origin leave of a touch counted there.

use std::f64::consts::TAU;

use super::{NEAR_A_NODE, ROUNDING, Ruled, Terms};

/// How many times larger `D`'s terms may be from the ruling's foot than from a
/// place by the two walls and still be counted from it: under that, the rounding
/// is a few times what it could be.
const FAR: f64 = 16.0;

/// [`ROUNDING`] where `D` is counted from another place than the rulings' feet:
/// there the terms keep their digits, and what is left is how far off the walls
/// themselves were laid, some thousands of roundings of the distance they stand at, by what a
/// unit of it is worth in `D`.
const LAID: f64 = 16.0 * ROUNDING;

impl Ruled {
    /// The length along the ruling to count `A`, `B` and `C` from: that of the
    /// ruling's foot, unless `D`'s terms are over [`FAR`] times as large from
    /// there as from the apex, or from beside the place the cone's axis passes
    /// nearest the other wall's. The foot is the ruling's point nearest the
    /// origin's level, and from it the terms of two walls metres away are the
    /// square of those metres, which cancel down to the walls' own size: at
    /// 3 m the ends of a lap were lost by some microns, and the speed there with
    /// them (#1419).
    pub(super) fn local_base(&self) -> f64 {
        let (axis, other) = (self.cone.axis, self.other.axis);
        let (along, apart) = (axis.dot(other), self.cone.origin - self.other.origin);
        let nearest = (along * apart.dot(other) - apart.dot(axis)) / (1.0 - along * along);
        let found = [self.cone.apex_at(), nearest * self.cone.ruling.x]
            .map(|base| (base, self.size_from(base)))
            .into_iter()
            .filter(|(base, size)| base.is_finite() && size.is_finite())
            .min_by(|one, other| one.1.total_cmp(&other.1));
        match found {
            Some((base, least)) if least * FAR < self.size_from(0.0) => base,
            _ => 0.0,
        }
    }

    /// The greatest size of `D`'s terms counted from `base`, at a few angles.
    fn size_from(&self, base: f64) -> f64 {
        let read = Ruled {
            base,
            ..Ruled::lapless(&self.cone, self.other)
        };
        (0..8)
            .map(|eighth| read.terms(TAU * f64::from(eighth) / 8.0).size())
            .fold(0.0, f64::max)
    }

    /// `A`, `B` and `C` on the ruling at `θ`, `l` counted from `base`.
    pub(in crate::brep::meet) fn terms(&self, theta: f64) -> Terms {
        let (sin, cos) = theta.sin_cos();
        let cone = &self.cone;
        let radial = cone.u * cos + cone.v * sin;
        let turned = cone.v * cos - cone.u * sin;
        let (height, radius) = (cone.height_at(self.base), cone.radius_at(self.base));
        let level = cone.origin + cone.axis * height;
        // By the walls, the level first: what it is off by is then the same on
        // every ruling, and the curve that of two walls a rounding away.
        let from = if self.base == 0.0 {
            level + radial * radius - self.other.origin
        } else {
            level - self.other.origin + radial * radius
        };
        let [d, d1] = self.ruling(theta);
        let mut terms = self.other.along([from, turned * radius], [d, d1]);
        for [double, residue] in &self.residues {
            terms.touched(theta - double, *residue);
        }
        terms
    }

    /// Below this, `D` is nought.
    pub(super) fn rounding(&self) -> f64 {
        if self.base == 0.0 {
            ROUNDING * self.size
        } else {
            LAID * (self.size * self.size_from(0.0)).sqrt()
        }
    }
}

impl Terms {
    /// The terms of walls that touch where these leave `D` a `residue`, `off` the
    /// ruling there: all of it is taken off `C` at the touch, and nothing past
    /// where no other zero may stand. Laid a hair off, the curve would jump from
    /// one root to the other as it goes through, or stop short of it.
    pub(super) fn touched(&mut self, off: f64, residue: f64) {
        let reach = NEAR_A_NODE.sqrt();
        let share = (off - TAU * (off / TAU).round()) / reach;
        let left = 1.0 - share * share;
        if left <= 0.0 {
            return;
        }
        let [a, a1] = self.a;
        let taken = residue * left * left / (4.0 * a);
        self.c[0] += taken;
        self.c[1] -= residue * left * share / (a * reach) + taken * a1 / a;
    }
}
