//! Reading the part back, which changes nothing.

use larissa_part::Files;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::describing;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

/// Describes a sketch and changes nothing. Answers with its `points` (name, x, y in millimetres, the origin first), `lines` (name, from, to, construction), `circles` (name, center, radius), `arcs` (name, center, start, end, radius, sweep_degrees), `ellipses` (name, center, first_axis and second_axis, which are lines), `areas` (a place `inside` each closed area and its `area` in square millimetres, which an extrusion names the area by), `dimensions` (name, which `dimension` it is, `of` what, value, `driven` when it only reads what the rest settles, `at` where it is written, `formula` when it was typed as one), `patterns` (the `step` each was laid in, which kind of `pattern`, its `elements`, then its `centre`, `count` and `angle_between`, or its `direction`, `along` and `across`), `mirrors` (`step`, `elements`, `axis`), `rules` (name, rule, `of` what) and `degrees_of_freedom` (how much of it can still move). Only what is drawn now is described.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribeSketch {
    /// The number of the sketch to describe.
    sketch: u32,
}

impl Carried for DescribeSketch {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.look(|document| {
            let sketch = names::sketch(document, self.sketch)?;
            Ok(Report::answering(describing::sketch(document, sketch)))
        })
    }
}

/// Lists the part's variables and changes nothing. Answers `variables`, in the order they were made: each with its `name`, its `formula` as it is written ("120" for a plain number), its `value` and `used_by`, what is written from it ("variable half", "dimension 1 of sketch 1", "step 7").
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribeVariables {}

impl Carried for DescribeVariables {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal> {
        session.look(|document| Ok(Report::answering(describing::variables(document))))
    }
}
