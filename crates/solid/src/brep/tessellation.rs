//! The triangles a body is drawn with and held to the rules by.
//!
//! Every edge is sampled once ([`sampling`]) and every face cut in its
//! surface's parameters from those very samples ([`outline`], [`sweep`]), so
//! two faces along an edge stand on the same points and the triangles close
//! by construction. No point is added inside a face: on a plane none is
//! needed, and on a cylinder every curve has a sample at every angle of the
//! grid, so that no triangle spans more than one step of it — but beside a
//! line where two walls touch, whose nearest steps [`contact`] withholds. So
//! too on a cone, whose rims share its grid, and whose apex stands for every
//! angle: a face reaching it is a fan from it. The one exception is a face
//! of a sphere or a torus (#576): a doubly curved surface sags both ways,
//! along its latitude circles and along its meridians, and a triangle
//! reaching from one latitude circle to the next would leave it by far more
//! than the tolerance however fine the grid of angles; so the face is cut in
//! strips between the rows of a grid along the meridian, and the lattice
//! points where the rows cross the angles are added inside the face — on no
//! edge, so that every edge's samples are still shared with the face beyond
//! it. A face of a sphere that chart cannot lay out, for whatever reason — a
//! circle that is neither a latitude nor a meridian, a loop its strips
//! cannot follow — is cut on its central projection instead (#800), points
//! added inside it until every triangle stands within the tolerance, on no
//! edge either. One with a circle of another axis that chart cannot hold
//! either (#805) is cut in strips on its sphere read about the axis every
//! circle of it turns about, or, holding and reaching no pole, laid out in
//! its own `(θ, φ)` and refined there as on the central chart. Any other
//! face reaching some 87° or more from every direction, or behind the plane
//! of its chart, is left open, as is a face of a torus its chart refuses.
//! A face of a free form is cut in the parameters of its patch and refined
//! there (#1432), and a round one a free-form curve bounds is left open.
//! A point added inside a face of a sphere within the tolerance of a plane
//! touching the sphere at a point is laid on the plane, where the kernel
//! decided the two touch (#939), rather than a hair through its face.
//! Each face is cut alone, so two faces standing within the tolerance of
//! each other can fold onto each other across their edge; [`folds`] cuts
//! them the other way once all are cut. A ring no thicker than four hundred
//! of the kernel's tolerances, nor than a hundredth of the tolerance,
//! between a sphere and a wall about an axis through its centre, its two
//! faces bounded by the same circles, is not cut at all ([`skins`]).
//!
//! A body whose triangles cross, or a face of which cannot be cut, is cut
//! again in other ways ([`AGAIN`]), and the first cut free of both, and
//! closed besides, is drawn; when none is, the first one of all (#786). It is
//! a second try rather than one more pass over the samples because the rays
//! the walls give each other do not settle: every pass added after them cured
//! one body and crossed another. A cut replaced only when it is wrong takes
//! nothing from one that is right, which is handed back bit for bit. A cut of
//! more than [`WEIGHED`] triangles is not looked at for a crossing, and
//! stands as it is.
//!
//! The first of those ways is no finer than the cut it replaces: it drops the
//! relay a wall crossing two others a hair off parallel makes between them
//! ([`contact`]), which leaves a cap of theirs uncut at every tolerance
//! (#866). A body with no relay skips it: it would make the first cut over.
//! The next makes one place of two edges' samples a tolerance or so apart
//! ([`Samples::join_touches`]), and the one after does both: two walls the
//! kernel takes to touch leave such a pair on one ray of a third, out of order,
//! and the third is left uncut (#872). Either starts from the samples of the
//! cut it joins them in, sampling being most of what a cut costs, and is
//! skipped where those hold no such pair: it would make that cut over. The rest
//! cut finer, the relays kept and the samples left apart.
//!
//! The finer cuts go down by steps to about a third of the tolerance, then
//! straight to a tenth (#755). The steps catch a sampling that falls badly,
//! which a neighbouring one does not. The last is for two walls a hair apart
//! that part so slowly, beside a third, that no neighbouring cut tells them
//! apart: only far finer triangles do. On the body that asked for it, the shrunk
//! 353000000016959, every fraction tried down to a fifth left them crossed, and
//! every one from 0.15 down parted them. It comes last because it lays the most
//! triangles and can take as long as two of the others. A body no way makes
//! right pays for it on top of all the others, each time it is cut.
//!
//! Trying folds that no flip undoes is what can take minutes (#1335), so the
//! triangles looked at for a fold that stays are counted, over all the cuts of a
//! body together, and a cut whose folds use up what they may ([`LOOKED_AT`]) is
//! given up: the face it was at counts as uncut. What a fold that comes out cost
//! is not counted. The count is of triangles and never of seconds, so that a
//! part is drawn or declined the same on every machine. Once a cut is given up,
//! [`ONCE_GIVEN_UP`] is the one way still tried, with nothing left to look at:
//! it is right only if it folds nowhere. Where it is not, the body is declined
//! for the face given up, whichever cut that was. A body that never uses up its
//! count goes through every way, and is drawn as its first cut stands when none
//! is right, crossed or not.
//!
//! A body far from the origin is asked as finely as its size wants (#1347), and
//! two walls leaning a hair off each other may cross there and not at a share
//! of how far it stands. It is cut that finely once only, and that cut weighed
//! however many triangles it has: where it is wrong, the body goes through
//! every way at the coarser share, going through them all at both having taken
//! thirty times as long ([`Body::triangles_by_face`]).

mod bends;
mod closing;
mod contact;
mod folds;
mod outline;
mod sampling;
mod skins;
mod sweep;

use std::collections::BTreeSet;

use glam::DVec3;

use super::VIEWED;
use super::crossing::whole::first_crossing;
use super::surface::Surface;
use super::topology::{Body, FaceId};
pub(crate) use closing::{closed, place, unmet};
use folds::Drawn;
pub(in crate::brep) use outline::FRONT;
use outline::Outline;
use sampling::Samples;
pub(in crate::brep) use sampling::divisions_in;
pub(crate) use sweep::triangles as region;

/// A way of cutting a body into triangles: how far they may stand from its
/// surfaces, and what becomes of its relays and of the places its edges touch
/// at. A tolerance alone is the way a body is first cut, its relays kept and
/// its touches left apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cutting {
    tolerance: f64,
    relays: Relays,
    touches: Touches,
}

/// What a wall crossing two others a hair off parallel does with the rays of
/// each: it carries them to the other, or drops them
/// ([`contact::relays`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Relays {
    Kept,
    Dropped,
}

/// What the samples of two edges are, where the kernel takes the edges to touch
/// and leaves no vertex, but they stand further apart than rounding: two places,
/// or one ([`Samples::join_touches`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Touches {
    Apart,
    Joined,
}

impl From<f64> for Cutting {
    fn from(tolerance: f64) -> Cutting {
        Cutting {
            tolerance,
            relays: Relays::Kept,
            touches: Touches::Apart,
        }
    }
}

/// The ways a body cut wrong is cut again, in the order they are tried, the
/// tolerance of each a share of the one asked. A way joining touches takes the
/// samples of the cut that left them apart, its relays the same, and so comes
/// after it, once.
const AGAIN: [Cutting; 8] = [
    as_asked(Relays::Dropped, Touches::Apart),
    as_asked(Relays::Kept, Touches::Joined),
    as_asked(Relays::Dropped, Touches::Joined),
    finer(0.9),
    finer(0.75),
    finer(0.5),
    ONCE_GIVEN_UP,
    finer(0.1),
];

/// The one way of [`AGAIN`] still tried once the folds of a cut are given up:
/// fine enough to part a ball of 5 from a shaft 0.0004 under its radius, for
/// far fewer triangles than the last (#1335).
const ONCE_GIVEN_UP: Cutting = finer(0.35);

const fn as_asked(relays: Relays, touches: Touches) -> Cutting {
    Cutting {
        tolerance: 1.0,
        relays,
        touches,
    }
}

const fn finer(tolerance: f64) -> Cutting {
    Cutting {
        tolerance,
        relays: Relays::Kept,
        touches: Touches::Apart,
    }
}

/// The most triangles a cut is weighed for a crossing at. Weighing a larger one
/// costs more than cutting it did, while the bodies found cut wrong are cut
/// into a few thousand triangles at most: such a body is drawn as its first cut
/// stands, crossed or not. A cut made again is weighed whatever its size, and
/// so is the fine one of a body far from the origin.
const WEIGHED: usize = 20_000;

/// The most triangles looked at for the folds of a body that stay, over all its
/// cuts: some three times what any body of the tests drawn right takes. Or
/// [`LOOKED_AT_EACH`] for each triangle of its first cut, read before the folds
/// are undone, where that is more: a large part that folds in many places is not
/// declined for being large. No bound parts every body a way draws right from
/// those none does: a tube of a wall some hundred-thousandths of its radius, cut
/// at a slant and drawn finely, may be right in its last cut alone, after more
/// than this. It is declined, rather than waited for (#1300).
const LOOKED_AT: usize = 1_000_000;
const LOOKED_AT_EACH: usize = 50;

impl Body {
    /// Triangles standing within `tolerance` of the true surfaces, closed,
    /// facing out of the matter. A face that cannot be laid out or cut is
    /// left open rather than drawn wrong: the rules on the triangles see it.
    pub fn triangles(&self, tolerance: f64) -> Vec<[DVec3; 3]> {
        self.cut_within(tolerance).triangles
    }

    /// The triangles the body is viewed by: those within `tolerance`, or, for
    /// a body standing further from the origin than it is large, those within
    /// the share [`VIEWED`] of how far it stands where its first cut comes out
    /// wrong. That cut is weighed whatever its size: one of more than
    /// [`WEIGHED`] triangles may cross where the coarser one does not.
    pub fn triangles_by_face(&self, tolerance: f64) -> Cut {
        let coarser = VIEWED * self.reach_from_the_origin();
        if coarser <= tolerance || !self.is_curved() {
            return self.cut_within(tolerance);
        }
        let asked = Cutting::from(tolerance);
        let fine = self.cut_on(Samples::of(self, asked), asked, &mut None);
        if fine.holds() {
            fine
        } else {
            self.cut_within(coarser)
        }
    }

    fn is_curved(&self) -> bool {
        self.face_ids()
            .any(|id| !matches!(self.surface(self.face(id).surface), Surface::Plane(_)))
    }

    /// The same triangles as [`Body::triangles`], and beside them the face each
    /// one belongs to. A face is never drawn alone: its edges are sampled with
    /// every face along them, so that the triangles of two faces close against
    /// each other. Cut again when they come out wrong, which no way of cutting
    /// changes for a body with no curved face, nor dropping the relays of a
    /// body with none, nor joining the places its edges touch at where the
    /// samples hold none apart.
    pub fn cut_within(&self, tolerance: f64) -> Cut {
        let asked = Cutting::from(tolerance);
        let samples = Samples::of(self, asked);
        let mut left = None;
        let mut first = self.cut_on(samples.clone(), asked, &mut left);
        if !self.is_curved() || first.is_right() {
            return first;
        }
        let mut kept = Some(samples);
        let mut dropped = None;
        for way in AGAIN {
            if left == Some(0) && way != ONCE_GIVEN_UP {
                continue;
            }
            let way = Cutting {
                tolerance: way.tolerance * tolerance,
                ..way
            };
            let samples = match (way.relays, way.touches) {
                (Relays::Kept, Touches::Apart) => Some(Samples::of(self, way)),
                (Relays::Kept, Touches::Joined) => kept.take(),
                (Relays::Dropped, Touches::Apart) => {
                    let relayed = !contact::relays(self).is_empty();
                    dropped = relayed.then(|| Samples::of(self, way));
                    dropped.clone()
                }
                (Relays::Dropped, Touches::Joined) => dropped.take(),
            };
            let Some(mut samples) = samples else {
                continue;
            };
            if way.touches == Touches::Joined && !samples.join_touches(self.scale().eps()) {
                continue;
            }
            let again = self.cut_on(samples, way, &mut left);
            if again.stands_in_for(&first) {
                return again;
            }
            if left == Some(0) && first.uncut.is_empty() {
                first.uncut = again.uncut;
            }
        }
        first
    }

    #[cfg(test)]
    fn cut_at(&self, cutting: impl Into<Cutting>) -> Cut {
        let cutting = cutting.into();
        self.cut_on(Samples::of(self, cutting), cutting, &mut None)
    }

    /// The faces some triangles of are left out for lying on one another's
    /// where the body is cut by `cutting`, and those of a ring too thin to be
    /// cut, two by two: what they are drawn at holds for them together only.
    pub(crate) fn folded(&self, cutting: Cutting) -> BTreeSet<[FaceId; 2]> {
        self.cut_and_folded(Samples::of(self, cutting), cutting, &mut None)
            .1
    }

    /// The triangles standing on `samples`, which are those of `cutting`.
    /// `left` is how many triangles may still be looked at for the folds that
    /// stay, in this cut and the next, none before the first cut of the body,
    /// which sets it.
    fn cut_on(&self, samples: Samples, cutting: Cutting, left: &mut Option<usize>) -> Cut {
        self.cut_and_folded(samples, cutting, left).0
    }

    fn cut_and_folded(
        &self,
        mut samples: Samples,
        cutting: Cutting,
        left: &mut Option<usize>,
    ) -> (Cut, BTreeSet<[FaceId; 2]>) {
        let tolerance = cutting.tolerance;
        let capped = samples.capped(self, tolerance);
        let rings = skins::rings(self, tolerance);
        let mut drawn = Vec::new();
        let mut uncut = Vec::new();
        for id in self
            .face_ids()
            .filter(|id| !rings.iter().flatten().any(|ring| ring == id))
        {
            let from = samples.count();
            let Some((outline, cut)) = Outline::cut_of(self, &mut samples, id, tolerance) else {
                uncut.push(id);
                continue;
            };
            if let Surface::Sphere(sphere) = self.surface(self.face(id).surface) {
                samples.on_a_touching_plane(self, sphere, from);
            }
            drawn.push(Drawn {
                face: id,
                outline,
                triangles: cut,
                surface: self.surface(self.face(id).surface).clone(),
            });
        }
        folds::cut_alike(&mut drawn, self, &samples, self.scale().eps(), tolerance);
        let left = left.get_or_insert_with(|| {
            let triangles: usize = drawn.iter().map(|each| each.triangles.len()).sum();
            LOOKED_AT.max(LOOKED_AT_EACH * triangles)
        });
        let eps = self.scale().eps();
        uncut.extend(folds::unfolded(&mut drawn, &samples, eps, tolerance, left));
        let mut oriented = Vec::new();
        for Drawn {
            face: id,
            outline,
            triangles: cut,
            ..
        } in drawn
        {
            for corners in cut {
                let [a, b, c] = corners.map(|corner| outline.samples[corner]);
                if a == b || b == c || c == a {
                    continue;
                }
                oriented.push((
                    id,
                    if self.face(id).flipped {
                        [a, c, b]
                    } else {
                        [a, b, c]
                    },
                ));
            }
        }
        let mut folded = skins::cancelled(&mut oriented);
        folded.extend(rings);
        let faces = oriented.iter().map(|(id, _)| *id).collect();
        let triangles = oriented
            .into_iter()
            .map(|(_, corners)| corners.map(|sample| samples.point(sample)))
            .collect();
        let cut = Cut {
            triangles,
            faces,
            uncut,
            capped,
            cutting,
        };
        (cut, folded)
    }
}

impl Body {
    /// Each edge's points, by the edge's rank, as triangles cut by `cutting`
    /// stand on them — [`Cut::cutting`], not the tolerance they were asked at:
    /// from its first vertex to its last, and a ring round to where it
    /// started.
    pub(crate) fn edge_lines(&self, cutting: Cutting) -> Vec<Vec<DVec3>> {
        let samples = Samples::of(self, cutting);
        self.edge_ids()
            .map(|edge| {
                let mut line: Vec<DVec3> = samples
                    .edge(edge)
                    .iter()
                    .map(|&sample| samples.point(sample))
                    .collect();
                if self.edge(edge).ends.is_none()
                    && let Some(&start) = line.first()
                {
                    line.push(start);
                }
                line
            })
            .collect()
    }
}

/// The triangles of a body, the face each belongs to, the faces that could
/// not be laid out or cut, left open, and the one its folds were given up on
/// ([`LOOKED_AT`]), drawn as it was then, whether some round was too wide to be
/// held within the tolerance by the most steps a turn is cut into, and the way
/// they were cut: the one asked, or one of those the body was cut again in.
///
/// A body no way draws right is handed back as its first cut stands. Where the
/// folds of a later one were given up, the face they were given up on is among
/// the uncut ones all the same, though drawn here: the body is declined for it.
///
/// A face cut into nothing is not among them: one thinner than the
/// tolerance — a sliver a hair wide between a bore and a wall — has its
/// triangles collapse onto its edges, and the faces either side of it close
/// against each other across it. Nor are the two faces of a ring as thin
/// between a sphere and a wall, which are not cut.
pub struct Cut {
    pub triangles: Vec<[DVec3; 3]>,
    pub faces: Vec<FaceId>,
    pub uncut: Vec<FaceId>,
    pub capped: bool,
    pub(crate) cutting: Cutting,
}

impl Cut {
    /// Whether every face is cut and no two triangles cross, a cut of more
    /// than [`WEIGHED`] of them being taken not to.
    fn is_right(&self) -> bool {
        self.uncut.is_empty()
            && (self.triangles.len() > WEIGHED || first_crossing(&self.triangles).is_none())
    }

    /// Whether this cut may be drawn in place of `first`, which came out
    /// wrong: with none of the faults looked for in that one, nor one it had
    /// not — a skin left open, or a round capped, which an export refuses.
    fn stands_in_for(&self, first: &Cut) -> bool {
        (first.capped || !self.capped) && self.holds()
    }

    /// Whether every face is cut and the triangles are closed and uncrossed,
    /// however many they are.
    pub(crate) fn holds(&self) -> bool {
        self.uncut.is_empty()
            && closed(&self.triangles)
            && first_crossing(&self.triangles).is_none()
    }
}

#[cfg(test)]
pub(crate) mod tests;
