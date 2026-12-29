//! The sections a part keeps to be looked through: kept, changed and deleted as
//! the section panel and the part tree do. None of it is a step, nor touches
//! the matter.

use glam::DVec3;
use larissa_part::history::{FaceAnchor, SectionAsked, SideDrawing};
use larissa_part::{
    Files, Operation, PartDocument, SavedSection, middle_of, pivot_kept_on, pivot_of, to_the_middle,
};
use larissa_sketch::WorkPlane;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use super::Carried;
use super::sketch::{OriginPlane, offered_by};
use crate::describing;
use crate::measures::{asked_in_units, same_number};
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::section_names;
use crate::session::Session;

/// How the matter on one side of a section is drawn.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Side {
    Hidden,
    SeeThrough,
    Opaque,
}

impl From<Side> for SideDrawing {
    fn from(side: Side) -> Self {
        match side {
            Side::Hidden => Self::Hidden,
            Side::SeeThrough => Self::SeeThrough,
            Side::Opaque => Self::Opaque,
        }
    }
}

/// Keeps a section of the part: a plane the user looks through it at, and that start_sketch can draw on. It takes no step number and leaves the matter as it was; one undo takes it back. Makes the section, by a number never given again, and answers how its cut lies in the part: its `origin` in millimetres, its `x_axis`, its `y_axis` and its `normal`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SaveSection {
    /// The plane of the origin the cut runs along. Either plane or face.
    plane: Option<OriginPlane>,
    /// The name of a flat face the cut runs along and goes with when the part changes, such as "face 5", as describe_body gives it now. Either plane or face.
    face: Option<String>,
    /// How far the cut stands from the plane or the face, in millimetres along its normal once tilted; the normal of a face is out of the matter. Left out, a plane passes the middle of the part, and a face is cut along where it is.
    distance: Option<f64>,
    /// Degrees the cut is tilted about the x axis of its plane, none when left out.
    tilt_about_x: Option<f64>,
    /// Degrees the cut is tilted about the y axis of its plane, none when left out.
    tilt_about_y: Option<f64>,
    /// How the matter the normal points to is drawn: "hidden" when left out.
    in_front: Option<Side>,
    /// How the matter on the other side is drawn: "opaque" when left out.
    behind: Option<Side>,
}

/// Changes a section the part keeps: what is left out stays as it is. The sketches laid on it go with it, and what is raised from them. A new plane or face with no distance starts again from the middle of the part or on the face. Answers how the cut lies, as save_section does.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeSection {
    /// The number of the section, as describe_part lists it.
    section: usize,
    /// A plane of the origin to cut along, in place of what it lies on.
    plane: Option<OriginPlane>,
    /// The name of a flat face to cut along, in place of what it lies on.
    face: Option<String>,
    /// How far the cut stands from its plane or its face, in millimetres along its normal.
    distance: Option<f64>,
    /// Degrees the cut is tilted about the x axis of its plane.
    tilt_about_x: Option<f64>,
    /// Degrees the cut is tilted about the y axis of its plane.
    tilt_about_y: Option<f64>,
    /// How the matter the normal points to is drawn.
    in_front: Option<Side>,
    /// How the matter on the other side is drawn.
    behind: Option<Side>,
}

/// Deletes a section the part keeps. Its number is not given to another. Refused while a sketch lies on it, unless leave_sketches is true.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteSection {
    /// The number of the section, as describe_part lists it.
    section: usize,
    /// True to delete it though sketches lie on it: they stay where they are and follow nothing more.
    leave_sketches: Option<bool>,
}

/// What a section is laid on, where its cut starts from it, and the point it is
/// tilted about.
struct Start {
    plane: WorkPlane,
    on: Option<FaceAnchor>,
    offset: f64,
    pivot: DVec3,
}

/// What the panel starts from once a plane or a face is chosen; nothing when
/// neither is. `pivot` is the point a section already kept is tilted about,
/// which a face chosen brings onto itself.
fn started(
    document: &PartDocument,
    plane: Option<OriginPlane>,
    face: Option<&str>,
    pivot: Option<DVec3>,
) -> Result<Option<Start>, Refusal> {
    let middle = |plane| middle_of(document.body().bounds(), plane);
    Ok(match (plane, face) {
        (None, None) => None,
        (Some(_), Some(_)) => return Err(Refusal::PlaneOrFace),
        (Some(plane), None) => {
            let plane = WorkPlane::from(plane);
            let middle = middle(plane);
            Some(Start {
                plane,
                on: None,
                offset: to_the_middle(plane, middle),
                pivot: middle,
            })
        }
        (None, Some(name)) => {
            let (plane, anchor) = offered_by(document, name)?;
            let about = pivot.unwrap_or_else(|| middle(WorkPlane::XY));
            Some(Start {
                plane,
                on: Some(anchor),
                offset: 0.0,
                pivot: pivot_of(plane, true, about),
            })
        }
    })
}

/// How the cut of a section lies, once the command is done.
fn lies(document: &PartDocument, section: usize) -> Option<Value> {
    let sections = document.sections();
    let kept = sections.iter().find(|kept| kept.id == section)?;
    Some(describing::cut_of(document, kept))
}

impl Carried for SaveSection {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let start = started(document, self.plane, self.face.as_deref(), None)?
                .ok_or(Refusal::PlaneOrFace)?;
            let distance = self.distance.map(|it| asked_in_units(document, it));
            let distance = distance.transpose()?;
            attempt.apply(Operation::SaveSection(SectionAsked {
                plane: start.plane,
                on: start.on,
                offset: distance.unwrap_or(start.offset),
                behind: self.behind.map_or(SideDrawing::Opaque, Into::into),
                in_front: self.in_front.map_or(SideDrawing::Hidden, Into::into),
                tilt_about_u_degrees: self.tilt_about_x.unwrap_or_default(),
                tilt_about_v_degrees: self.tilt_about_y.unwrap_or_default(),
                pivot: pivot_kept_on(start.plane, start.pivot),
            }))?;
            let document = attempt.document();
            let made = document.sections().last().map(|kept| kept.id);
            let section = made.ok_or(Refusal::NotTaken)?;
            Ok(Report {
                made: vec![section_names::of_section(section)],
                answer: lies(document, section),
                ..Report::default()
            })
        })
    }
}

impl ChangeSection {
    fn gives_nothing(&self) -> bool {
        self.plane.is_none()
            && self.face.is_none()
            && self.distance.is_none()
            && self.tilt_about_x.is_none()
            && self.tilt_about_y.is_none()
            && self.in_front.is_none()
            && self.behind.is_none()
    }

    fn asked(&self, document: &PartDocument, kept: &SavedSection) -> Result<SectionAsked, Refusal> {
        let start = started(document, self.plane, self.face.as_deref(), Some(kept.pivot))?
            .unwrap_or(Start {
                plane: kept.plane,
                on: kept.on,
                offset: kept.offset,
                pivot: kept.pivot,
            });
        let given = |asked: Option<f64>, standing: f64| match asked {
            Some(asked) if !same_number(asked, standing) => asked,
            _ => standing,
        };
        let distance = self.distance.map(|it| asked_in_units(document, it));
        let distance = distance.transpose()?;
        Ok(SectionAsked {
            plane: start.plane,
            on: start.on,
            offset: given(distance, start.offset),
            behind: self.behind.map_or(kept.behind, Into::into),
            in_front: self.in_front.map_or(kept.in_front, Into::into),
            tilt_about_u_degrees: given(self.tilt_about_x, kept.tilt_about_u_degrees),
            tilt_about_v_degrees: given(self.tilt_about_y, kept.tilt_about_v_degrees),
            pivot: pivot_kept_on(start.plane, start.pivot),
        })
    }
}

/// A section as it stands, written as an operation asks for it.
fn as_it_stands(kept: &SavedSection) -> SectionAsked {
    SectionAsked {
        plane: kept.plane,
        on: kept.on,
        offset: kept.offset,
        behind: kept.behind,
        in_front: kept.in_front,
        tilt_about_u_degrees: kept.tilt_about_u_degrees,
        tilt_about_v_degrees: kept.tilt_about_v_degrees,
        pivot: pivot_kept_on(kept.plane, kept.pivot),
    }
}

impl Carried for ChangeSection {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let kept = section_names::section(document, self.section)?;
            if self.gives_nothing() {
                return Err(Refusal::NoSectionValue);
            }
            let to = self.asked(document, &kept)?;
            if to == as_it_stands(&kept) {
                return Err(Refusal::SectionAlreadySo(self.section));
            }
            attempt.apply(Operation::EditSection {
                section: kept.id,
                to,
            })?;
            Ok(Report {
                answer: lies(attempt.document(), kept.id),
                ..Report::default()
            })
        })
    }
}

impl Carried for DeleteSection {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.change(|attempt| {
            let document = attempt.document();
            let section = section_names::section(document, self.section)?.id;
            if document.is_stood_on(section) && self.leave_sketches != Some(true) {
                let sketches: Vec<String> = document
                    .drawings_on_sections()
                    .filter(|(_, under)| *under == section)
                    .flat_map(|(sketch, _)| names::of_sketch(document, sketch))
                    .collect();
                return Err(Refusal::SectionStoodOn {
                    section: self.section,
                    sketches: sketches.join(", "),
                });
            }
            attempt.apply(Operation::DeleteSection { section })?;
            Ok(Report::default())
        })
    }
}
