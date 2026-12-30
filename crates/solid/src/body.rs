//! The matter, as the rest of the workspace is allowed to see it.

pub(crate) mod caught;
pub(crate) mod chamfer;
pub(crate) mod distance;
mod drawn;
mod exact;
pub(crate) mod fillet;
pub(crate) mod listed_whole;
pub(crate) mod names;
mod section;
mod turned;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::brep::{self, Declined, Scale, Unstable};
use crate::profile::{Frame, Profile};
use crate::turning::{Lie, Straight, Turn};
use caught::quietly;
use drawn::Drawn;
use exact::Exact;
pub use exact::FIRST_PIECE;
use section::Clipped;
use turned::{numbers_turned, numbers_turned_whole};

/// A solid: one closed surface, its faces numbered.
///
/// What it is made of is this crate's own business. Everything above raises
/// it, joins it, cuts it, draws it and points at its faces through what is
/// here, and nothing above can reach inside it (#499).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body {
    matter: Matter,
}

/// What the body is made of: the solid the exact kernel computed, which
/// every step makes (#579); behind a plane the kernel declines to cut it
/// along, the triangles that solid is drawn with clipped there, a drawing
/// to look inside rather than a solid, which no step takes and no file
/// holds; or the triangles a mesh file holds, as they stand, with no exact
/// solid behind them, which no step takes either. Each is boxed, being
/// several times the size of a pointer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Matter {
    Exact(Box<Exact>),
    #[serde(skip)]
    Clipped(Box<Clipped>),
    #[serde(skip)]
    Facets(Box<Drawn>),
}

impl Default for Body {
    fn default() -> Self {
        Body {
            matter: Matter::Exact(Box::default()),
        }
    }
}

/// A face of the body a ray met: how far along the ray, which face, and which
/// way the face is facing where the ray met it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceHit {
    pub distance: f64,
    pub face: usize,
    pub normal: DVec3,
}

/// What a face offers a drawing laid on it: which way it faces, and every
/// corner of every piece of it.
#[derive(Clone, Debug, PartialEq)]
pub struct FacePlane {
    pub normal: DVec3,
    pub corners: Vec<DVec3>,
}

impl Body {
    /// A profile raised into a prism along `travel`, square to its frame, by
    /// the exact kernel. Declined for a profile handed without its runs, and
    /// where the kernel cannot build it: an ellipse it cannot build with is a
    /// broken step (#571).
    pub fn tool_raised(
        &self,
        profile: &Profile,
        frame: Frame,
        travel: DVec3,
    ) -> Result<Body, Declined> {
        let (outline, holes) = profile.exact.as_ref().ok_or(Declined::Profile)?;
        Ok(Body::of_exact(Exact::raised(
            outline, holes, frame, travel,
        )?))
    }

    /// A profile turned about an axis lying in its plane by the exact kernel,
    /// arcs and all (#576). A turn that makes nothing is an empty body; an
    /// area across its axis is declined, since each side of it is turned
    /// apart. A profile the exact kernel cannot lay against its axis, one
    /// holding an ellipse, or one handed without its runs, is declined as no
    /// profile it reads: a broken step (#632). Declined otherwise only by the
    /// exact kernel.
    pub fn tool_turned(
        &self,
        profile: &Profile,
        frame: Frame,
        turn: &Turn,
    ) -> Result<Body, Declined> {
        match turn.lie(profile) {
            Lie::Nothing => return Ok(Body::default()),
            Lie::Across => return Err(Declined::Profile),
            Lie::Side(_) => {}
        }
        let straight = self
            .straight(profile, frame, turn)
            .ok_or(Declined::Profile)?;
        let numbers = numbers_turned_whole(profile, frame, turn)
            .unwrap_or_else(|| straight.numbers(turn.is_whole()));
        Ok(Body::of_exact(Exact::turned(
            &straight, frame, turn, numbers,
        )?))
    }

    /// Everything that is in either body.
    pub fn union(&self, other: &Body) -> Result<Body, Declined> {
        let (first, second) = self.solids(other)?;
        Ok(Body::of_exact(first.joined(second)?))
    }

    /// Everything that is in this body and not in the other.
    pub fn difference(&self, other: &Body) -> Result<Body, Declined> {
        let (first, second) = self.solids(other)?;
        Ok(Body::of_exact(first.cut_by(second)?))
    }

    /// Whether the step that made the body is one the exact kernel built
    /// though it reads it unstably, and how (#552).
    pub fn unstable(&self) -> Option<Unstable> {
        self.exact()?.unstable()
    }

    pub fn is_empty(&self) -> bool {
        match &self.matter {
            Matter::Exact(exact) => exact.is_empty(),
            Matter::Clipped(clipped) => clipped.drawn.triangles.is_empty(),
            Matter::Facets(facets) => facets.triangles.is_empty(),
        }
    }

    /// Whether the body's surface leaves no hole: an exact solid's always, a
    /// drawing clipped behind a plane's never, and a mesh's when every edge
    /// of it is run by as many triangles one way as the other.
    pub fn is_closed(&self) -> bool {
        match &self.matter {
            Matter::Exact(_) => true,
            Matter::Clipped(_) => false,
            Matter::Facets(facets) => facets.is_closed(),
        }
    }

    /// Whether the body is the triangles a mesh file held, which name no
    /// face, edge or vertex to point at.
    pub fn is_mesh(&self) -> bool {
        matches!(self.matter, Matter::Facets(_))
    }

    /// The triangles the body is drawn with.
    pub fn triangles(&self) -> Vec<[DVec3; 3]> {
        self.drawing().triangles.clone()
    }

    /// The triangles within `tolerance` of the true surfaces, or nothing when
    /// some face cannot be cut, or some round held, at it, or the body is a
    /// drawing clipped behind a plane, which has no true surfaces of its own.
    /// A mesh's triangles are its surfaces, whatever the tolerance.
    pub(crate) fn triangles_within(&self, tolerance: f64) -> Option<Vec<[DVec3; 3]>> {
        match &self.matter {
            Matter::Facets(facets) => Some(facets.triangles.clone()),
            _ => self.exact()?.triangles_within(tolerance),
        }
    }

    /// The face a ray meets first, if any. A mesh has no face to name.
    pub fn ray_hit(&self, origin: DVec3, direction: DVec3) -> Option<FaceHit> {
        quietly(|| {
            self.drawing()
                .ray_hit(self.whole()?.brep(), origin, direction)
        })
        .flatten()
    }

    /// Where the steps' numbers end: a face a step numbered from it on is one
    /// made since it was read.
    pub fn faces_end(&self) -> usize {
        self.whole().map_or(0, Exact::faces_end)
    }

    /// Where the numbers of the parted pieces end, as [`Body::faces_end`]: the
    /// next piece a cut parts from a face is given it.
    pub fn pieces_end(&self) -> usize {
        self.whole().map_or(FIRST_PIECE, Exact::pieces_end)
    }

    /// Moves the faces' count past the numbers a raise of `profile` would
    /// have named, for a step the kernel declined: the steps after it then
    /// number their faces as if it had not been, and a drawing laid on one of
    /// them keeps its face once the step is mended.
    pub fn count_past(&mut self, profile: &Profile) {
        if let (Matter::Exact(exact), Some((outline, holes))) = (&mut self.matter, &profile.exact) {
            exact.count_past(outline, holes);
        }
    }

    /// Moves the faces' count past the numbers a turn of `profile` would have
    /// named, for a step the kernel declined, as [`Body::count_past`] does
    /// for a raise.
    pub fn count_past_turned(&mut self, profile: &Profile, frame: Frame, turn: &Turn) {
        if !matches!(self.matter, Matter::Exact(_)) || !matches!(turn.lie(profile), Lie::Side(_)) {
            return;
        }
        let numbers = numbers_turned_whole(profile, frame, turn).unwrap_or_else(|| {
            self.straight(profile, frame, turn).map_or_else(
                || numbers_turned(profile, frame, turn),
                |straight| straight.numbers(turn.is_whole()),
            )
        });
        if let Matter::Exact(exact) = &mut self.matter {
            exact.count_past_turned(numbers);
        }
    }

    /// Whether the exact kernel computed the body, for the tests that hold a
    /// part to it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn is_exact(&self) -> bool {
        matches!(self.matter, Matter::Exact(_))
    }

    /// The face `face` was parted from, when a cut left that face in pieces
    /// and this one took a number of its own, past every number a step gives.
    pub fn parted_from(&self, face: usize) -> Option<usize> {
        self.exact()?.parted_from(face)
    }

    /// The faces of the body a cut parted from another, each answering to a
    /// number past every step's and to [`Body::parted_from`].
    pub fn pieces(&self) -> Vec<usize> {
        self.exact().map(Exact::pieces).unwrap_or_default()
    }

    /// Whether some face of the body answers to `face`.
    pub fn has_face(&self, face: usize) -> bool {
        match &self.matter {
            Matter::Exact(exact) => exact.has_face(face),
            Matter::Clipped(_) => self.triangles_of(face).next().is_some(),
            Matter::Facets(_) => false,
        }
    }

    /// The triangles one face is drawn with, which is what lighting it whole
    /// under the cursor needs: at least one for every face the body holds, and
    /// none when it has no such face.
    pub fn triangles_of(&self, face: usize) -> Box<dyn Iterator<Item = [DVec3; 3]> + '_> {
        Box::new(
            self.whole()
                .into_iter()
                .flat_map(move |whole| self.drawing().of_face(whole.brep(), face)),
        )
    }

    /// Whether a face is flat, which is whether a drawing can be laid on it.
    /// A drawing clipped behind a plane answers for a face it still shows as
    /// the solid it was clipped from does.
    pub fn is_flat(&self, face: usize) -> bool {
        match &self.matter {
            Matter::Exact(exact) => exact.is_flat(face),
            Matter::Clipped(clipped) => self.has_face(face) && clipped.whole.is_flat(face),
            Matter::Facets(_) => false,
        }
    }

    /// The plane a face offers a drawing, or `None` when the body has no such
    /// face or [`Body::is_flat`] says it is not flat: curved, or one number
    /// for several flats, none of them the one to draw on (#1403). A drawing
    /// clipped behind a plane offers, for a face it still shows, the plane the
    /// solid it was clipped from offers.
    pub fn plane_of(&self, face: usize) -> Option<FacePlane> {
        match &self.matter {
            Matter::Exact(exact) => exact.plane_of(face),
            Matter::Clipped(clipped) => self
                .has_face(face)
                .then(|| clipped.whole.plane_of(face))
                .flatten(),
            Matter::Facets(_) => None,
        }
    }

    /// The area of a face, worked out on its true surface, never off the
    /// triangles it is drawn with; or `None` when the body has no such face,
    /// or no true surface to work it out on: a mesh has none, and a drawing
    /// clipped behind a plane shows a face only in part.
    pub fn area_of(&self, face: usize) -> Option<f64> {
        self.exact()?.area_of(face)
    }

    /// The lowest and the highest corner of the box the body fits in.
    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        match &self.matter {
            Matter::Exact(exact) => exact.bounds(),
            Matter::Clipped(_) | Matter::Facets(_) => self.drawing().bounds(),
        }
    }

    /// The matter the body encloses; for a drawing clipped behind a plane,
    /// which is open, or a mesh, what its triangles sweep from the origin.
    pub fn volume(&self) -> f64 {
        match &self.matter {
            Matter::Exact(exact) => exact.volume(),
            Matter::Clipped(_) | Matter::Facets(_) => self.drawing().volume(),
        }
    }

    pub(crate) fn brep(&self) -> Option<&brep::Body> {
        self.exact().map(Exact::brep)
    }

    /// The profile laid against the axis of `turn`, when the drawing handed
    /// its runs and the exact kernel can turn it.
    fn straight(&self, profile: &Profile, frame: Frame, turn: &Turn) -> Option<Straight> {
        let (outline, holes) = profile.exact.as_ref()?;
        Straight::of(outline, holes, frame, turn, self.reach())
    }

    fn of_exact(exact: Exact) -> Body {
        Body {
            matter: Matter::Exact(Box::new(exact)),
        }
    }

    /// The triangles a mesh file holds, as they stand and in their order.
    pub(crate) fn of_facets(triangles: Vec<[DVec3; 3]>) -> Body {
        Body {
            matter: Matter::Facets(Box::new(Drawn::of_triangles(triangles))),
        }
    }

    /// The solid the exact kernel computed, unless the body is a drawing
    /// clipped behind a plane or a mesh.
    fn exact(&self) -> Option<&Exact> {
        match &self.matter {
            Matter::Exact(exact) => Some(exact),
            Matter::Clipped(_) | Matter::Facets(_) => None,
        }
    }

    /// How far the body reaches from the origin, never less than one: a
    /// mesh as far as its triangles do.
    fn reach(&self) -> f64 {
        if let Some(whole) = self.whole() {
            return whole.reach();
        }
        let (low, high) = self.drawing().bounds().unwrap_or_default();
        Scale::of(low.abs().max(high.abs()).max_element()).reach()
    }

    /// The two bodies as solids, declined `Unsupported` when either is a
    /// drawing clipped behind a plane or a mesh, which no operation takes.
    fn solids<'a>(&'a self, other: &'a Body) -> Result<(&'a Exact, &'a Exact), Declined> {
        self.exact().zip(other.exact()).ok_or(Declined::Unsupported)
    }

    /// The solid the exact kernel computed: the body's own, or the one a
    /// drawing clipped behind a plane was clipped from, which numbers its
    /// faces; none behind a mesh.
    fn whole(&self) -> Option<&Exact> {
        match &self.matter {
            Matter::Exact(exact) => Some(exact),
            Matter::Clipped(clipped) => Some(&clipped.whole),
            Matter::Facets(_) => None,
        }
    }

    /// The triangles the body is drawn with, each on a face of
    /// [`Body::whole`], or a face of its own in a mesh.
    fn drawing(&self) -> &Drawn {
        match &self.matter {
            Matter::Exact(exact) => exact.drawn(),
            Matter::Clipped(clipped) => &clipped.drawn,
            Matter::Facets(facets) => facets,
        }
    }
}

#[cfg(test)]
mod tests;
