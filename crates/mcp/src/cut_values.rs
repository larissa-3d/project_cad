//! The values of a fillet or a chamfer as a model gives them: which kind of cut
//! they are of, read off which ones are there.

use larissa_part::PartDocument;
use larissa_part::history::{ChamferAsked, CutAsked};
use larissa_sketch::{Chamfer, CutShape};
use serde_json::{Map, Value, json};

use crate::measures::Size;
use crate::refusal::Refusal;

const RADIUS: &str = "radius";
const DISTANCE: &str = "distance";
const FIRST: &str = "first_distance";
const SECOND: &str = "second_distance";
const ALONG: &str = "along";
const ANGLE: &str = "angle";

/// What a cut is, for the sentence that says why it does not take a value.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum CutKind {
    #[error("a fillet, worth a radius")]
    Fillet,
    #[error("an equal chamfer, worth a distance")]
    Equal,
    #[error("a chamfer in two distances, worth first_distance and second_distance")]
    Sided,
    #[error("a chamfer by its angle, worth along and angle")]
    Angled,
}

impl From<CutShape> for CutKind {
    fn from(shape: CutShape) -> Self {
        match shape {
            CutShape::Fillet { .. } => Self::Fillet,
            CutShape::Chamfer(Chamfer::Equal(_)) => Self::Equal,
            CutShape::Chamfer(Chamfer::Sided { .. }) => Self::Sided,
            CutShape::Chamfer(Chamfer::Angled { .. }) => Self::Angled,
        }
    }
}

/// The values given, those left out being nothing.
#[derive(Clone, Copy, Default)]
pub(crate) struct CutValues<'a> {
    pub radius: Option<&'a Size>,
    pub distance: Option<&'a Size>,
    pub first_distance: Option<&'a Size>,
    pub second_distance: Option<&'a Size>,
    pub along: Option<&'a Size>,
    pub angle: Option<&'a Size>,
}

/// A cut as an operation records it, and what it comes to now in millimetres.
pub(crate) struct Asked {
    pub written: CutAsked,
    pub shape: CutShape,
}

impl CutValues<'_> {
    pub fn are_none(&self) -> bool {
        self.given().is_empty()
    }

    fn given(&self) -> Vec<&'static str> {
        [
            (RADIUS, self.radius),
            (DISTANCE, self.distance),
            (FIRST, self.first_distance),
            (SECOND, self.second_distance),
            (ALONG, self.along),
            (ANGLE, self.angle),
        ]
        .into_iter()
        .filter_map(|(name, value)| value.map(|_| name))
        .collect()
    }

    pub fn read(&self, document: &PartDocument) -> Result<Asked, Refusal> {
        let length = |name, size: &Size| {
            let (written, value) = size.read_length(document)?;
            match value > 0.0 {
                true => Ok((written, value)),
                false => Err(Refusal::NoSuchCutValue { name, value }),
            }
        };
        if let Some(radius) = self.radius
            && self.given().len() == 1
        {
            let (written, radius) = length(RADIUS, radius)?;
            return Ok(Asked {
                written: CutAsked::Fillet(written),
                shape: CutShape::Fillet { radius },
            });
        }
        let (mode, chamfer) = match (self.given().as_slice(), self) {
            (
                [DISTANCE],
                Self {
                    distance: Some(reach),
                    ..
                },
            ) => {
                let (written, reach) = length(DISTANCE, reach)?;
                (ChamferAsked::Equal(written), Chamfer::Equal(reach))
            }
            (
                [FIRST, SECOND],
                Self {
                    first_distance: Some(first),
                    second_distance: Some(second),
                    ..
                },
            ) => {
                let (near, first) = length(FIRST, first)?;
                let (far, second) = length(SECOND, second)?;
                (
                    ChamferAsked::Sided {
                        first: near,
                        second: far,
                    },
                    Chamfer::Sided { first, second },
                )
            }
            (
                [ALONG, ANGLE],
                Self {
                    along: Some(along),
                    angle: Some(angle),
                    ..
                },
            ) => {
                let (reach, along) = length(ALONG, along)?;
                let (turn, degrees) = angle.read(document)?;
                if degrees <= 0.0 || degrees >= 180.0 {
                    return Err(Refusal::NoSuchCutAngle(degrees));
                }
                (
                    ChamferAsked::Angled {
                        along: reach,
                        degrees: turn,
                    },
                    Chamfer::Angled { along, degrees },
                )
            }
            ([], _) => return Err(Refusal::NoCutValue),
            ([given], _) => {
                return Err(Refusal::CutValueAlone {
                    given,
                    missing: goes_with(given),
                });
            }
            _ => return Err(Refusal::ValuesOfTwoCuts),
        };
        Ok(Asked {
            written: CutAsked::Chamfer(mode),
            shape: CutShape::Chamfer(chamfer),
        })
    }
}

fn goes_with(given: &str) -> &'static str {
    match given {
        FIRST => SECOND,
        SECOND => FIRST,
        ALONG => ANGLE,
        _ => ALONG,
    }
}

/// The names of the values of a cut, in the order they are written in.
pub(crate) fn in_order(shape: CutShape) -> Vec<&'static str> {
    listed(shape).into_iter().map(|(name, _)| name).collect()
}

/// The values of a cut under the names a command takes them by, in the measure
/// the shape is given in.
pub(crate) fn named(shape: CutShape) -> Map<String, Value> {
    listed(shape)
        .into_iter()
        .map(|(name, value)| (name.to_string(), json!(value)))
        .collect()
}

fn listed(shape: CutShape) -> Vec<(&'static str, f64)> {
    match shape {
        CutShape::Fillet { radius } => vec![(RADIUS, radius)],
        CutShape::Chamfer(Chamfer::Equal(reach)) => vec![(DISTANCE, reach)],
        CutShape::Chamfer(Chamfer::Sided { first, second }) => {
            vec![(FIRST, first), (SECOND, second)]
        }
        CutShape::Chamfer(Chamfer::Angled { along, degrees }) => {
            vec![(ALONG, along), (ANGLE, degrees)]
        }
    }
}
