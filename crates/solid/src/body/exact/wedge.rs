//! What a chamfer (#696) and a fillet (#697) share: the straight edge between
//! two flat faces they take off where the faces meet outwards and fill in
//! where they meet inwards (#778), read off the body with how far each face
//! runs from it, the cut or the join of a prism raised along it — or turned
//! about the axis of a circular edge (#700) — and the check that it left the
//! one face the step names.

mod chain;
mod circular;
mod closing;
mod corners;
mod end;
mod extent;
mod fill;
mod flush;
mod odd;
mod overlap;
mod pairs;
mod reach;
mod reading;
mod ring;
mod section;
mod set_backs;
mod sides;
mod slope;
mod sphere;
mod step;
mod torus;
mod triangle;

use std::collections::BTreeSet;

use glam::DVec3;

use super::{Exact, PIECES, lineage, root};
use crate::body::caught::caught;
use crate::brep::{self, Declined, EdgeId, EdgeName, FaceId, Scale};
use crate::profile::{Contour, Frame};

pub(super) use closing::{Apex, Closing};
use flush::{Flush, Stop};
pub(super) use odd::Around;
use overlap::OVERLAPS;
pub(super) use pairs::{Together, together};
pub(super) use section::{Side, least_standoff};
pub(super) use sphere::{cell, hollowed_across, rounded_across, sphere_across};
use step::Kind;
pub(super) use triangle::{cut_across, joined_across, polygon_across, tip};

/// A straight edge between two flat faces: a point of it, the way it runs, its
/// two faces and the numbers they answer to on the body it was read on, for
/// each the way it faces and the way into it, square to the edge, how far the
/// nearer face runs that way from the edge where its blend runs — the most a
/// chamfer can set back, as a step reads it, endless until then — how far a
/// curved face one of its ends runs into stands out past its faces, which a
/// cut's prism must reach, whether the faces meet inwards, the way into
/// either running the way the other faces: a corner to fill in rather than
/// cut off — and the edges its cut's face crosses at the convex corners it
/// ends at, as [`corners::crossed`] reads them once a step has its list,
/// none until then. A circular edge's (#700) is read at the one point of the
/// circle where it starts, as [`circular`] reads it: `point`, `along`,
/// `outward` and `into` hold there alone, `reach` is read round the circle,
/// `dip` is nought and `crossed` empty. It goes to a kind's `most` and `tool`
/// alone, which read the section at that point; nothing that reads `point`
/// and `along` as a line, or `outward` as planes — a step, its corners, its
/// set-backs, its pairs, [`Exact::off_its_sides`] — is ever handed one.
pub(super) struct Wedge {
    pub point: DVec3,
    pub along: DVec3,
    pub faces: [FaceId; 2],
    pub numbers: [Vec<u32>; 2],
    pub outward: [DVec3; 2],
    pub into: [DVec3; 2],
    pub reach: f64,
    pub dip: f64,
    pub inwards: bool,
    pub crossed: Vec<[DVec3; 2]>,
}

/// What a step raises to cut an edge off or fill it in: the section, square
/// to the edge, whose first run lays the face the step names, the frame it
/// stands in, and the travel along the edge.
pub(super) type Prism = (Contour, Frame, DVec3);

/// What a kind lays where the edges of one step meet: two whose set-backs
/// meet across the face they share, as one, where `together` lays them so —
/// any other two each laid alone — a corner three meet at, closed, and one
/// of mixed sense, gone round its odd edge as `around` says.
#[derive(Clone, Copy)]
pub(super) struct Meeting {
    pub together: Together,
    pub closing: Closing,
    pub around: Around,
}

impl Exact {
    /// The body with the edge each name finds cut off, or filled in where its
    /// faces meet inwards, by the prism `tool` raises over its wedge for the
    /// one value taken, in the order the names come; that value: `asked`, or
    /// the most every edge gives — what `most` says each edge's two faces give
    /// alone, and, for two parallel edges facing each other across a face they
    /// share, what keeps the set-backs they make on it from crossing, by the
    /// set-back of a value of one `set_back` says, and, for any two edges not
    /// meeting at a corner, what keeps their set-backs from reaching one point
    /// of a straight edge of the body bounding a face of each — the edge where
    /// the face one ends on meets a face of the other, or the edge between two
    /// that are not parallel on a face they share — each read on the body as
    /// given. Set-backs that would meet only on a curved edge are not measured:
    /// the laying declines them where they meet. The pairs whose set-backs meet
    /// across their face that `meeting` lays together, the earlier first, are each laid as one, the face they shared
    /// gone — by the prism it raises, or as one slope or two flats meeting in
    /// a crease at the value their set-backs meet at, whichever is named
    /// first, and a chain of cuts beside fills — a flight's noses and feet —
    /// as one slope across it, as [`Exact::sloped`] lays them; every other edge is
    /// laid alone. Two edges meeting at a convex corner are laid in turn as any
    /// two are, each prism carried past the corner along its edge's line, so
    /// that the later trims the earlier's face there: two flats or two rounds
    /// meet in a mitre, and the later edge is laid from its wedge on the body
    /// as given, its prism cut from what the earlier cuts left, as
    /// [`Exact::laid_as`] lays it, so that the matter of every edge's prism
    /// goes whatever the order — and an edge bounding the face two cuts laid
    /// together meet across, meeting both at a corner, or one and an edge of a
    /// pointed end with it that meets the other, or one alone, stopping flush
    /// at its other end — a notch's edge, the other left sharp —, the upright
    /// at the point's tip with them, and an upright meeting one of them at a
    /// convex corner
    /// where no third edge of the list ends but one at their end, the edge
    /// across it or a pointed end's at its shoulder, meets
    /// their one prism the same way, at their value, as
    /// [`pairs::at_their_ends`] reads it, the two read on the body as given,
    /// and so does a concave edge bounding the face two fills laid together
    /// meet across and meeting both, its fill joined to theirs in a valley,
    /// and a concave upright meeting one of them, closed there with that edge
    /// or meeting theirs in a valley beside it left sharp, where every edge
    /// ending there meets inwards, a pocket's bottom corner (#919), and the two
    /// concave edges of a pointed or a notched end, each meeting one so (#921).
    /// Two edges of one sense meeting at a
    /// corner beside an edge of the other sense left out of the list, as
    /// [`corners::admit`] admits it — two cuts beside a concave edge, two fills
    /// beside a convex one — each stop flush there, and the later takes with it
    /// what both prisms hold past both faces they stop on, as [`Flush::beside`]
    /// reads it, cut with a cut and joined with a fill: their flats or rounds
    /// run on into a mitre, down to the third edge or outside it, left sharp.
    /// Two fills meeting where the third edge is concave too, at a pocket's
    /// bottom corner, are each trimmed flush on the face the other runs along
    /// and meet in a valley, the third edge left sharp one value short. A
    /// corner three of the edges meet at, all convex or all concave, is closed
    /// once all are laid, as `meeting` closes it by the way they meet, read
    /// where each two's set-backs cross on the face they share at the value
    /// they are laid at — a pair's, where one of them is laid as one — as
    /// [`Exact::closed`] closes it, its face numbered past the edges'. A corner
    /// four or more of them meet at, all convex and every edge ending there
    /// named, is cleared before any edge is laid, as [`Exact::cleared`] clears
    /// it, so that no cut carried past it takes the matter of a face its edge
    /// does not lie on, and closed the same way once all are laid; some of
    /// them named and not all, each is laid in turn where `meeting` opens such
    /// a corner, nothing closing it, and an earlier edge's face may end on a
    /// later one's walls there, which its cut is to take away, the step
    /// declined where it does not (#942, #1083). A corner
    /// three of them meet at, two of one sense and the odd one of the other —
    /// two feet and the upright above them, two top edges and the upright
    /// below them — is gone round its odd edge as `meeting` says, as
    /// [`Exact::round_the_odd`] lays it — the two others following the outline
    /// it leaves, with the edge of its face on the face they share or through
    /// a piece of torus about its round, or, where its round leans on that
    /// face, laid before it and stopping short of it (#944) — what closes it
    /// numbered past the edges'. The wall an edge's
    /// prism lays is numbered where the steps' numbers ended, plus the edge's
    /// rank in the list; a pair is laid at its later edge's turn, so
    /// that every number laid before stands below those a prism lays, as
    /// [`Exact::cut_along`] reads them. A body holding a free form is declined
    /// `FreeForm` before anything is read; then a value shorter than the kernel
    /// can set a cut back from an edge; a list of no edge
    /// `Unsupported`; an edge its name no longer finds `Lost`; an edge that is
    /// not a wedge, one edge two names find, two edges meeting at a corner that
    /// is neither convex — every edge ending there a wedge whose faces meet
    /// outwards — nor two of one sense beside an edge of the other left out of
    /// the list, nor two concave beside a third concave, nor three of mixed
    /// sense, three or more meeting at a corner where another edge ends too,
    /// unless `meeting` opens such a corner, four or more that `meeting`
    /// closes on no one surface, where `meeting` raises two together an edge
    /// meeting two others but in a closed chain, cut down to one cylinder as
    /// [`Exact::closed_round`] cuts it, or one of two laid together that meets another
    /// edge of the list at a corner any other way — a notch's two edges among
    /// them where a third ends at its bottom, meeting inwards, an upright
    /// where a third edge of the list ends but one at their end — a cut
    /// or a fill that left something else than its one face, as
    /// [`Exact::cut_along`] reads it, a face of an overlap no edge covered, and
    /// a corner gone round its odd edge as [`Exact::round_the_odd`] declines
    /// it, are declined `Unsupported`; a prism the tool cannot raise, as the
    /// tool says. A whole circle named alone, between a plane and a cylinder
    /// or a cone about its axis, is cut off or filled in by the tool's
    /// section turned about that axis, as [`Exact::turned_off`] lays it.
    pub(super) fn cut_off(
        &self,
        names: &[EdgeName],
        asked: f64,
        most: impl Fn(&Wedge) -> f64,
        set_back: impl Fn(&Wedge) -> f64,
        tool: impl Fn(&Wedge, f64, Scale, (DVec3, DVec3)) -> Result<Prism, Declined>,
        meeting: Meeting,
    ) -> Result<(Exact, f64, Vec<pairs::Pair>), Declined> {
        self.brep.analytic()?;
        if too_short(asked, self.brep.scale()) {
            return Err(Declined::Distance);
        }
        if names.is_empty() {
            return Err(Declined::Unsupported);
        }
        caught(|| {
            let kind = Kind {
                most: &most,
                set_back: &set_back,
                tool: &tool,
                meeting,
            };
            if let Some(circular) = self.circular(names)? {
                let (laid, taken) = self.turned_off(&circular, asked, &kind)?;
                return Ok((laid.parted_as_one(self), taken, Vec::new()));
            }
            let step = self.step(names, &kind)?;
            let taken = step.bound(&self.brep, asked, &kind);
            let odd = odd::corners(&self.brep, &step)?;
            let (cut, taken, pairs) = if odd.is_empty() {
                self.in_turn(names, step, taken, &kind)
            } else {
                self.round_the_odd(names, &step, &odd, taken, &kind)
            }?;
            Ok((cut.parted_as_one(self), taken, pairs))
        })
    }

    /// The edge a name finds, and its wedge as `read` reads it. Declined
    /// `Lost` where the name no longer finds it, `Unsupported` where it is not
    /// a wedge.
    fn wedge(
        &self,
        name: &EdgeName,
        read: fn(&brep::Body, EdgeId) -> Result<Wedge, Declined>,
    ) -> Result<(EdgeId, Wedge), Declined> {
        let edge = self
            .brep
            .find_rooted(name, |number| root(&self.roots, number))
            .map_err(Declined::Lost)?;
        Ok((edge, read(&self.brep, edge)?))
    }

    /// The body with the edge of `wedge` cut off, or filled in, by the prism
    /// `tool` raises over it for `taken`, its wall numbered where the steps'
    /// numbers ended, declined as [`Exact::cut_off`] says: its ends read where
    /// `flush` says, on the body as given, its prism then cut from, or joined
    /// to, what the earlier edges left — the matter of every edge's prism goes
    /// or comes whatever the order, and an edge whose ends an earlier one moved
    /// is laid all the same (#899). It meets the others as [`Met`] says.
    fn laid_as(
        &self,
        flush: &Flush,
        wedge: &Wedge,
        taken: f64,
        tool: &impl Fn(&Wedge, f64, Scale, (DVec3, DVec3)) -> Result<Prism, Declined>,
        met: Met,
    ) -> Result<Exact, Declined> {
        let cut = self.cut_or_filled(flush, wedge, taken, tool)?;
        let along: Vec<&Wedge> = [wedge]
            .into_iter()
            .chain(met.completed.iter().copied())
            .collect();
        if cut.cut_along(&along, self, 1, met.mitred, met.open, &[]) {
            Ok(cut)
        } else {
            Err(Declined::Unsupported)
        }
    }

    /// The body with the edge of `wedge` cut off, or filled in, by the prism
    /// `tool` raises over it for `taken`, its wall numbered where the steps'
    /// numbers ended, as [`Exact::laid_as`] lays it but for the check, its
    /// ends read as `flush` says, as [`Exact::laid_flush`] lays it, and the
    /// prism carried over the box [`Flush::carried_over`] reads.
    fn cut_or_filled(
        &self,
        flush: &Flush,
        wedge: &Wedge,
        taken: f64,
        tool: &impl Fn(&Wedge, f64, Scale, (DVec3, DVec3)) -> Result<Prism, Declined>,
    ) -> Result<Exact, Declined> {
        let bounds = (self.brep.bounds())
            .and_then(|bounds| flush.carried_over(wedge, bounds))
            .ok_or(Declined::Unsupported)?;
        let prism = tool(wedge, taken, self.brep.scale(), bounds)?;
        self.laid_flush(flush, wedge, &prism, raised_over(&prism)?)
    }

    /// Whether the prism left its face alone on the body, numbered where the
    /// steps' numbers of `before` ended and answering to the `laid` numbers
    /// from there, in one piece, every corner of it on one of the edges' faces
    /// — where the faces met at the edges' ends trim it — or on an edge one of
    /// them crosses where it ends at a convex corner, as its `crossed`
    /// holds them, the face ending there across the faces round it, or a
    /// corner of a face numbered in `mitred`, where a mitre with it ends — at
    /// a corner that is not square, on a face of the other edge, short of the
    /// third — or on the plane of one of `open`, where an edge laid after it
    /// completes it, and every face `before` held but the edges' and those
    /// numbered in `taken` — or a piece an earlier cut parted from one of
    /// them, which the edge takes as it would have taken it unparted — still
    /// there: no face, nor piece of a face, of the prism but that one — but an
    /// overlap's, numbered from [`OVERLAPS`], which an edge laid after it may
    /// cover, and [`Exact::overlaps_covered`] holds once every edge is laid.
    fn cut_along(
        &self,
        wedges: &[&Wedge],
        before: &Exact,
        laid: u32,
        mitred: &[u32],
        open: &[Stop],
        taken: &[u32],
    ) -> bool {
        let on_a_side = (self.off_its_sides(before.next, wedges, mitred, open)).is_empty();
        let consumable: BTreeSet<u32> = (wedges.iter())
            .flat_map(|wedge| wedge.numbers.iter().flatten().copied())
            .chain(taken.iter().copied())
            .collect();
        on_a_side && self.laid_alone(before, laid, &consumable)
    }

    /// Whether the step laid its face alone, as [`Exact::cut_along`] reads it
    /// but for where its corners stand: some face numbered where the steps'
    /// numbers of `before` ended, none past the `laid` numbers from there but
    /// an overlap's, no piece parted from one of them, and every face
    /// `before` held still there but those `consumable` numbers answer to.
    fn laid_alone(&self, before: &Exact, laid: u32, consumable: &BTreeSet<u32>) -> bool {
        let made = before.next;
        let numbers = |body: &brep::Body, face: FaceId| body.numbers(face).to_vec();
        let stray = (self.brep.face_ids())
            .flat_map(|face| numbers(&self.brep, face))
            .any(|number| number >= made + laid && number < OVERLAPS);
        let parted = (self.roots.values()).any(|replaced| (made..PIECES).contains(replaced));
        let may_be_consumed =
            |number: &u32| lineage(&before.roots, *number).any(|up| consumable.contains(&up));
        let kept = before
            .brep
            .face_ids()
            .flat_map(|face| numbers(&before.brep, face))
            .filter(|number| !may_be_consumed(number) && !(OVERLAPS..PIECES).contains(number))
            .all(|number| self.has_face(number as usize));
        !stray && !parted && self.has_face(made as usize) && kept
    }
}

/// The solid a cut or a fill is laid with: the prism raised, its first wall
/// numbered nought, so that it answers to where the steps' numbers ended
/// once combined with the body.
fn raised_over((outline, frame, travel): &Prism) -> Result<Exact, Declined> {
    let raised = Exact::raised(outline, &[], *frame, *travel)?;
    Ok(Exact {
        brep: raised.brep.renumbered_by(|number| match number {
            0 => MADE,
            MADE => 0,
            other => other,
        }),
        ..raised
    })
}

/// The shortest distance a chamfer is set back, in hairs, [`Scale::hair`]:
/// the kernel moves an operand that far to lay it on another, and reads a
/// plane or a corner that near an edge or a corner onto it, so a chamfer
/// within a few such moves of its edge is read back onto it. On
/// every edge of a block, a hexagonal prism and a trapezoid, chamfers of
/// one and a half came back declined or unsound, and from two and a half
/// every edge was cut; four leaves room.
const SHORTEST: f64 = 4.0;

/// Whether a length is none the kernel can set a cut back by, at the scale
/// of the part: not a number, or shorter than [`SHORTEST`] hairs.
pub(super) fn too_short(length: f64, scale: Scale) -> bool {
    length.is_nan() || length < SHORTEST * scale.hair()
}

/// What an edge a step lays meets.
#[derive(Clone, Copy)]
struct Met<'a> {
    /// The numbers of the faces laid before it at a corner it shares, or on an
    /// edge sharing one with an edge laid after it that shares one with it,
    /// which its own face meets in a mitre.
    mitred: &'a [u32],
    /// Where it stops at a corner an edge laid after it completes, as
    /// [`flush::open`] reads them.
    open: &'a [Stop],
    /// The wedges of the listed edges laid after it whose walls its cut may
    /// reach, or take whole, since their own cuts take that away (#822, #942).
    completed: &'a [&'a Wedge],
}

/// The number a raise gives the wall of its profile's first run.
const MADE: u32 = 2;
