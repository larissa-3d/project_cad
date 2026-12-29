//! Starting a sketch, on whatever a sketch is laid on.

use larissa_part::{Files, Operation};
use larissa_sketch::WorkPlane;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Starts an empty sketch on a plane of the origin, and answers with the number the drawing commands name it by.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartSketch {
    /// The plane to draw on. The sketch's x and y run along the two axes it is named after, in that order: on "xz", the sketch's y is the part's z.
    plane: OriginPlane,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum OriginPlane {
    Xy,
    Xz,
    Yz,
}

impl From<OriginPlane> for WorkPlane {
    fn from(plane: OriginPlane) -> Self {
        match plane {
            OriginPlane::Xy => Self::XY,
            OriginPlane::Xz => Self::XZ,
            OriginPlane::Yz => Self::YZ,
        }
    }
}

impl Carried for StartSketch {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            attempt.apply(Operation::CreateSketch {
                plane: self.plane.into(),
                on: None,
            })?;
            let laid = attempt.document().sketches().len() - 1;
            Ok(Report::making(names::of_sketch(attempt.document(), laid)))
        })
    }
}
