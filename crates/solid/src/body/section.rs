//! What is left of a body on one side of a plane: an exact body cut by the
//! exact kernel and closed by a true face on the plane, or, where the kernel
//! declines the cut, the triangles it is drawn with clipped there, and the cut
//! of a free form filled.

use glam::{DVec2, DVec3};

use super::drawn::{DRAWN, Drawn};
use super::exact::Exact;
use super::{Body, Matter};
use crate::brep::Scale;
use crate::profile::{Contour, Frame};

/// The triangles an exact body is drawn with, clipped behind a plane the
/// kernel declined to cut it along, each piece on the face of `whole` it was
/// cut from, which says what that face is and where the steps' numbers end.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Clipped {
    pub(super) whole: Exact,
    pub(super) drawn: Drawn,
}

impl Body {
    /// What is left of the body behind a plane, `normal · p ≤ offset`, a face
    /// lying on the plane with it: a way of looking inside rather than of
    /// taking matter away. An exact body is closed by a face on the plane.
    /// Where the kernel declines the cut, and for a drawing clipped already,
    /// the triangles the body is drawn with are clipped: a drawing, and no
    /// solid, left open where the plane went through, or filled there where the
    /// body holds a free form. A mesh is clipped open, and stays a mesh.
    pub fn behind(&self, normal: DVec3, offset: f64) -> Body {
        let (whole, drawn) = match &self.matter {
            Matter::Exact(exact) => match exact.behind(normal, offset) {
                Some(cut) => return Body::of_exact(cut),
                None => (&**exact, exact.drawn()),
            },
            Matter::Clipped(clipped) => (&clipped.whole, &clipped.drawn),
            Matter::Facets(facets) => {
                return Body {
                    matter: Matter::Facets(Box::new(facets.behind(normal, offset))),
                };
            }
        };
        let brep = whole.brep();
        let drawn = if brep.analytic().is_ok() {
            drawn.behind(normal, offset)
        } else {
            drawn.filled_behind(normal, offset, brep.scale().eps(), whole.faces_end())
        };
        Body {
            matter: Matter::Clipped(Box::new(Clipped {
                whole: whole.clone(),
                drawn,
            })),
        }
    }

    /// What stands strictly in front of a plane, closed as [`Body::behind`]
    /// closes it, cut a drawing tolerance off the plane, so that none of it
    /// lies on a sketch drawn there.
    pub fn in_front(&self, normal: DVec3, offset: f64) -> Body {
        self.behind(-normal, -offset - DRAWN * self.reach())
    }

    /// The body parted by a plane: what [`Body::behind`] leaves, and what
    /// [`Body::in_front`] does.
    pub fn parted(&self, normal: DVec3, offset: f64) -> (Body, Body) {
        (self.behind(normal, offset), self.in_front(normal, offset))
    }

    /// How far in front of a plane a place of the body still lies on it, and
    /// so goes behind it with [`Body::behind`]: the kernel's one tolerance, a
    /// share of how far the body reaches, wherever the plane stands.
    pub fn on_a_plane(&self) -> f64 {
        Scale::of(self.reach()).eps()
    }
}

impl Exact {
    /// The body cut by a slab standing on the plane in front of it, sized to
    /// the body: a box much wider would coarsen the kernel's tolerance, which
    /// follows the larger reach of the two. `None` where the kernel declines
    /// the cut, or cannot read the body's box.
    fn behind(&self, normal: DVec3, offset: f64) -> Option<Exact> {
        let (low, high) = self.bounds()?;
        let centre = (low + high) / 2.0;
        let origin = centre - normal * (centre.dot(normal) - offset);
        let u = normal.any_orthonormal_vector();
        let v = normal.cross(u);
        let corners = (0..8).map(|corner| {
            let at = DVec3::select(
                glam::BVec3::new(corner & 1 != 0, corner & 2 != 0, corner & 4 != 0),
                high,
                low,
            ) - origin;
            DVec3::new(at.dot(u), at.dot(v), at.dot(normal))
        });
        let (near, far) = corners.fold(
            (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
            |(near, far), at| (near.min(at), far.max(at)),
        );
        if far.z <= 0.0 {
            return Some(self.clone());
        }
        let margin = (high - low).length() / 10.0;
        let outline = Contour::rectangle(
            DVec2::new(near.x, near.y) - margin,
            DVec2::new(far.x, far.y) + margin,
        );
        let frame = Frame { origin, u, v };
        let slab = Exact::raised(&outline, &[], frame, normal * (far.z + margin)).ok()?;
        self.cut_by(&slab).ok()
    }
}
