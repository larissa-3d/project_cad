//! The volumes: a sketch area raised into a prism or turned about an axis, and
//! the boolean operations that add or take away matter, computed by the exact
//! kernel on its own surfaces. No rendering and no interface, like
//! `larissa_sketch`.
//!
//! What leaves the crate is a [`Body`] and what it answers, its faces named by
//! their numbers and its edges and vertices by their faces' ([`EdgeName`],
//! [`VertexName`]), what a name no longer finds ([`Lost`]), and the
//! [`Declined`] reason when the exact kernel gives no answer. The kernel stays
//! inside: the rest of the workspace has only the body to keep (#499, #526).

mod body;
pub mod brep;
mod orientation;
pub mod profile;
#[cfg(any(test, feature = "test-support"))]
pub mod soundness;
pub mod step;
pub mod stl;
pub mod turning;

pub use body::chamfer::Chamfered;
pub use body::distance::Element;
pub use body::fillet::Filleted;
pub use body::listed_whole::{EdgeLaid, FaceKind, FacePoint};
pub use body::names::{DrawnEdge, DrawnVertex};
pub use body::{Body, FIRST_PIECE, FaceHit, FacePlane};
pub use brep::{Declined, EdgeName, Lean, Lost, Unstable, VertexName};
pub use profile::Loop;
