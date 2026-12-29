//! Starting a sketch, on whatever a sketch is laid on.

use larissa_part::history::FaceAnchor;
use larissa_part::{Files, Operation, PartDocument};
use larissa_sketch::WorkPlane;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::body_names;
use crate::describing;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::section_names;
use crate::session::Session;

/// Starts an empty sketch on a plane of the origin, on a flat face of the part or on a section it keeps, one of the three. Makes the sketch, by the number the drawing commands name it by, and answers how it lies in the part: its `origin` in millimetres, its `x_axis` and `y_axis`, and its `normal`. A sketch on a face goes with the face when the part changes; its normal is out of the matter, and its origin the corner of the face nearest its lower left.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartSketch {
    /// The plane to draw on. How the sketch lies in the part on each: "xy": x along +x, y along +y, normal along +z; "xz": x along +x, y along +z, normal along -y; "yz": x along +y, y along +z, normal along +x. What is raised from it goes along the normal, and a negative distance the other way: on "xz", towards +y.
    plane: Option<OriginPlane>,
    /// The name of a flat face, such as "face 5", as describe_body gives it now. On a face standing or leaning, the sketch's y goes up it and x to the right as one looks at it; on one lying flat, x is the part's x and y the part's y, or minus it on an underneath.
    face: Option<String>,
    /// The number of a section the part keeps, as describe_part lists it. The sketch lies as the cut of the section does, and goes with it when it changes.
    section: Option<usize>,
}

impl StartSketch {
    fn laid_on(&self, document: &PartDocument) -> Result<Operation, Refusal> {
        match (self.plane, &self.face, self.section) {
            (Some(plane), None, None) => Ok(Operation::CreateSketch {
                plane: plane.into(),
                on: None,
            }),
            (None, Some(name), None) => {
                let (plane, anchor) = offered_by(document, name)?;
                Ok(Operation::CreateSketch {
                    plane,
                    on: Some(anchor),
                })
            }
            (None, None, Some(number)) => {
                let kept = section_names::section(document, number)?;
                let plane = kept
                    .cutting_plane()
                    .ok_or(Refusal::SectionCutsNothing(number))?;
                Ok(Operation::CreateSketchOnSection {
                    section: kept.id,
                    plane,
                })
            }
            _ => Err(Refusal::PlaneFaceOrSection),
        }
    }
}

/// What a click on a flat face records: the plane it offers, and the face to
/// follow.
pub(super) fn offered_by(
    document: &PartDocument,
    name: &str,
) -> Result<(WorkPlane, FaceAnchor), Refusal> {
    let body = document.body();
    let face = body_names::face(body, name)?;
    let offered = body
        .plane_of(face)
        .filter(|_| body.is_flat(face))
        .ok_or_else(|| Refusal::CurvedFace(name.to_string()))?;
    let up = WorkPlane::up_facing(offered.normal);
    let plane = WorkPlane::from_face(&offered.corners, offered.normal, up);
    Ok((plane, FaceAnchor { face, up }))
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum OriginPlane {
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
            let laid = self.laid_on(attempt.document())?;
            attempt.apply(laid)?;
            let document = attempt.document();
            let sketch = document.sketches().len() - 1;
            Ok(Report {
                made: names::of_sketch(document, sketch),
                answer: Some(describing::plane(document, sketch)),
                ..Report::default()
            })
        })
    }
}
