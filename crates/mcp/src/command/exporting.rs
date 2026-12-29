//! The part written out for another program, which leaves it as it is.

use std::path::PathBuf;

use larissa_part::{Fineness, is_a_step, is_an_stl};
use larissa_solid::{Body, step, stl};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Carried;
use crate::not_exported::NotExported;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::workplace::{Export, Workplace};

/// Writes the part, every body of it, as a STEP file, its exact surfaces in millimetres, for another program to open. It is no step of the history: the part stays as it is. Answers the `path` written.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportStep {
    /// The absolute path of the file to write, ending in .step or .stp.
    path: PathBuf,
    /// Whether to write over a file already there. Left out, it is refused.
    #[serde(default)]
    overwrite: bool,
}

/// Writes the part, every body of it, as an STL file, triangles in millimetres, for a 3D printer say. It is no step of the history: the part stays as it is. Answers the `path` written. A mesh read from an STL file is written with its own triangles, whatever the fineness.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportStl {
    /// The absolute path of the file to write, ending in .stl.
    path: PathBuf,
    /// How near the part the triangles stand: "coarse" within 0.1 mm, "normal" within 0.02, "fine" within 0.005. Normal when left out.
    #[serde(default)]
    fineness: Level,
    /// Whether to write over a file already there. Left out, it is refused.
    #[serde(default)]
    overwrite: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Level {
    Coarse,
    #[default]
    Normal,
    Fine,
}

impl From<Level> for Fineness {
    fn from(level: Level) -> Self {
        match level {
            Level::Coarse => Self::Coarse,
            Level::Normal => Self::Normal,
            Level::Fine => Self::Fine,
        }
    }
}

fn of_fineness(fineness: Fineness) -> &'static str {
    match fineness {
        Fineness::Coarse => "coarse",
        Fineness::Normal => "normal",
        Fineness::Fine => "fine",
    }
}

impl ExportStep {
    fn written_to(&self) -> Export<'_> {
        Export {
            path: &self.path,
            overwrite: self.overwrite,
        }
    }
}

impl Carried for ExportStep {
    fn exports(&self) -> Option<Export<'_>> {
        Some(self.written_to())
    }

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        if !is_a_step(&self.path) {
            return Err(NotExported::NotAStepPath(self.path).into());
        }
        workplace.export(self.written_to(), |document| {
            step::of_bodies(document.bodies(), document.scale())
                .map(String::into_bytes)
                .map_err(Into::into)
        })
    }
}

impl ExportStl {
    fn written_to(&self) -> Export<'_> {
        Export {
            path: &self.path,
            overwrite: self.overwrite,
        }
    }
}

impl Carried for ExportStl {
    fn exports(&self) -> Option<Export<'_>> {
        Some(self.written_to())
    }

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        if !is_an_stl(&self.path) {
            return Err(NotExported::NotAnStlPath(self.path).into());
        }
        let fineness = Fineness::from(self.fineness);
        workplace.export(self.written_to(), |document| {
            let (bodies, scale) = (document.bodies(), document.scale());
            if bodies.iter().all(Body::is_empty) {
                return Err(NotExported::NoMatter);
            }
            stl::of_bodies(bodies, fineness.gap(), scale).map_err(|_| {
                match fineness.covering_instead(bodies, scale) {
                    Some(fits) => NotExported::NotCovered {
                        asked: of_fineness(fineness),
                        fits: of_fineness(fits),
                    },
                    None => NotExported::NeverCovered,
                }
            })
        })
    }
}
