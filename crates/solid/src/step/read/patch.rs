//! A face's surface where it is a B-spline patch, read as the file writes it:
//! one record that holds every attribute, or a complex instance of several, one
//! of them its weights where its poles are weighed. One the kernel does not hold
//! is declined by its face, and what reading it would take is told before it is
//! read (#1457).

use glam::DVec3;

use super::knots::{counts, knots};
use super::text::Value;
use super::{Entity, Exchange};
use crate::brep::{Broken, HIGHEST, Scale, SplineSurface, Surface, WrittenSurface};
use crate::step::{PatchFlaw, Unread};

/// The most [`cost`] a patch is read at: some ten seconds.
const MOST: f64 = (1 << 23) as f64;

/// What a piece costs whatever its degree, its volume and its area being
/// summed over a few hundred places of it.
const PIECE: f64 = 1024.0;

/// What one along a side costs besides: an edge there is cut at each knot, each
/// time it is read on the patch.
const BORDER: f64 = 3072.0;

/// How many pieces' worth of products a patch costs besides: the feet of the
/// corners it is drawn by are looked for all over it.
const DRAWN: f64 = 12.0;

/// The records a patch is read from: where its degrees, its poles, its knots
/// and its weights stand.
struct Patch<'a> {
    named: Entity<'a>,
    degrees: [f64; 2],
    poles: &'a [Value],
    multiplicities: [&'a [Value]; 2],
    knots: [&'a [Value]; 2],
    weights: Option<&'a [Value]>,
}

impl Exchange {
    /// The patch `number` is, for the `face` that lies on it: none where it is
    /// a surface of another kind.
    pub(super) fn patch(&self, number: usize, face: &Entity) -> Result<Option<Surface>, Unread> {
        let Some(patch) = self.patch_records(number)? else {
            return Ok(None);
        };
        let written = self.written(&patch)?;
        if written.degrees.iter().any(|&degree| degree > HIGHEST) || cost(&written) > MOST {
            return Err(face.lies_on(PatchFlaw::Costly));
        }
        match SplineSurface::try_from(written) {
            Ok(patch) => Ok(Some(Surface::Spline(patch))),
            Err(broken) => Err(face.not_held(&patch.named, broken)),
        }
    }

    /// Declines `face` where the patch it lies on is closed or pointed within
    /// the tolerance of the solid, which is told by its corners.
    pub(super) fn is_open(
        &self,
        surface: &Surface,
        face: usize,
        scale: Scale,
    ) -> Result<(), Unread> {
        let Surface::Spline(patch) = surface else {
            return Ok(());
        };
        let face = self.expect(face, "ADVANCED_FACE")?;
        (patch.open_within(scale.eps())).map_err(|broken| face.not_held(&face, broken))
    }

    fn patch_records(&self, number: usize) -> Result<Option<Patch<'_>>, Unread> {
        let part = |keyword| self.part(number, keyword);
        let Some(knotted) = part("B_SPLINE_SURFACE_WITH_KNOTS") else {
            return Ok(None);
        };
        if let Ok(surface) = self.entity(number) {
            return Ok(Some(Patch {
                degrees: [surface.number(1)?, surface.number(2)?],
                poles: surface.list(3)?,
                multiplicities: [surface.list(8)?, surface.list(9)?],
                knots: [surface.list(10)?, surface.list(11)?],
                weights: None,
                named: surface,
            }));
        }
        let Some(surface) = part("B_SPLINE_SURFACE") else {
            return Ok(None);
        };
        let rational = part("RATIONAL_B_SPLINE_SURFACE");
        Ok(Some(Patch {
            degrees: [surface.number(0)?, surface.number(1)?],
            poles: surface.list(2)?,
            multiplicities: [knotted.list(0)?, knotted.list(1)?],
            knots: [knotted.list(2)?, knotted.list(3)?],
            weights: (rational.map(|rational| rational.list(0))).transpose()?,
            named: surface,
        }))
    }

    fn written(&self, patch: &Patch) -> Result<WrittenSurface, Unread> {
        let malformed = || patch.named.malformed();
        let poles = rows(patch.poles, |pole| match pole {
            Value::Reference(pole) => Some(*pole),
            _ => None,
        });
        let (counted, poles) = poles.ok_or_else(malformed)?;
        let weights = match patch.weights {
            None => None,
            Some(weights) => {
                let weights = rows(weights, |weight| match weight {
                    Value::Number(weight) => Some(*weight),
                    _ => None,
                });
                let (_, weights) =
                    (weights.filter(|(alike, _)| *alike == counted)).ok_or_else(malformed)?;
                Some(weights)
            }
        };
        let way = |way: usize| {
            let degree = patch.degrees[way];
            if !counts(degree, 1, counted[way].saturating_sub(1)) {
                return None;
            }
            let degree = degree as usize;
            let total = counted[way] + degree + 1;
            let knots = knots(patch.multiplicities[way], patch.knots[way], total)?;
            Some((degree, knots))
        };
        let [first, second] = [0, 1].map(|rank| way(rank).ok_or_else(malformed));
        let (first, second) = (first?, second?);
        Ok(WrittenSurface {
            degrees: [first.0, second.0],
            counts: counted,
            poles: (poles.into_iter())
                .map(|pole| self.point(pole))
                .collect::<Result<Vec<DVec3>, _>>()?,
            weights,
            knots: [first.1, second.1],
        })
    }
}

impl Entity<'_> {
    /// What this face is declined as, the patch `named` not being held.
    fn not_held(&self, named: &Entity, broken: Broken) -> Unread {
        let why = match broken {
            Broken::Malformed => return named.malformed(),
            Broken::Empty => return named.unheld(),
            Broken::Closed => PatchFlaw::Closed,
            Broken::Creased => PatchFlaw::Creased,
            Broken::Folded => PatchFlaw::Folded,
            Broken::Pointed => PatchFlaw::Pointed,
        };
        self.lies_on(why)
    }

    fn lies_on(&self, why: PatchFlaw) -> Unread {
        self.text(0).map_or_else(
            |unread| unread,
            |name| Unread::UnheldPatch {
                face: self.number,
                name: name.to_owned(),
                why,
            },
        )
    }
}

/// How many rows a list of lists holds and how many values each does, and the
/// values one row after the other: none where a row is no list, one is not as
/// long as the first, or `read` takes nothing of a value.
fn rows<T>(rows: &[Value], read: impl Fn(&Value) -> Option<T>) -> Option<([usize; 2], Vec<T>)> {
    let mut columns = None;
    let mut values = Vec::new();
    for row in rows {
        let Value::List(row) = row else {
            return None;
        };
        if *columns.get_or_insert(row.len()) != row.len() {
            return None;
        }
        for value in row {
            values.push(read(value)?);
        }
    }
    Some(([rows.len(), columns?], values))
}

/// What opening a part on a patch takes, told from its degrees and its count of
/// pieces before anything is cut, in products of two poles of a piece: its
/// normal, and the distance to a place, multiply every pole by every pole. The
/// figures were fitted to parts of one to eight thousand pieces, of degree two
/// to 25: a unit is about a microsecond, two at most.
fn cost(patch: &WrittenSurface) -> f64 {
    let [first, second] = [0, 1].map(|way| {
        let spans = patch.knots[way].len().saturating_sub(1);
        spans.min(patch.counts[way] - patch.degrees[way]) as f64
    });
    let poles = (patch.degrees.iter()).fold(1.0, |poles, &degree| poles * (degree + 1) as f64);
    let products = poles * poles;
    first * second * (products + PIECE) + 2.0 * (first + second) * BORDER + DRAWN * products
}
