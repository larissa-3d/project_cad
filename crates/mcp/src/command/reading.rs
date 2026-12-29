//! Reading the part back, which changes nothing.

use larissa_part::Operation;
use schemars::JsonSchema;
use serde::Deserialize;

use super::Carried;
use crate::describing;
use crate::names;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::steps;
use crate::workplace::Workplace;

/// Describes a sketch and changes nothing. Answers with its `plane` (how it lies in the part: `origin` in millimetres, `x_axis`, `y_axis` and `normal`), its `points` (name, x, y in millimetres, the origin first), `lines` (name, from, to, construction), `circles` (name, center, radius), `arcs` (name, center, start, end, radius, sweep_degrees), `ellipses` (name, center, first_axis and second_axis, which are lines), `areas` (a place `inside` each closed area and its `area` in square millimetres, which an extrusion names the area by), `dimensions` (name, which `dimension` it is, `of` what, value, `driven` when it only reads what the rest settles, `at` where it is written, `formula` when it was typed as one), `patterns` (the `step` each was laid in, which kind of `pattern`, its `elements`, then its `centre`, `count` and `angle_between`, or its `direction`, `along` and `across`), `mirrors` (`step`, `elements`, `axis`), `rules` (name, rule, `of` what) and `degrees_of_freedom` (how much of it can still move), `of_which_grips` counting those that are only a point held on the rim of a circle and by nothing else, there to grab it by: it slides round and shifts nothing drawn, so a sketch is settled once the two are equal. Only what is drawn now is described.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribeSketch {
    /// The number of the sketch to describe.
    sketch: u32,
}

impl Carried for DescribeSketch {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|read| {
            // A drawing is what it is wherever the part is read.
            let document = read.whole;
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
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|read| Ok(Report::answering(describing::variables(read.whole))))
    }
}

/// Describes the matter of the part and changes nothing, in millimetres and in the part's own axes. Answers its `volume`; `bodies`, how many it is made of, more than one only in a STEP file of several, whose measures and names are of all of them; `closed`, false for a mesh with a hole, whose volume means nothing; `from` and `to`, the lowest and highest corners of the box round it, and its `size`, null when there is no matter; `faces`, each with its `name`, its `kind` (flat, cylinder, cone, sphere, torus or elliptic), a `point` on it, its `normal` there, out of the matter, its `area` and the `step` that made it; `edges`, each with its `name`, `from`, `to` (the same place for a closed one), `length` and the two `faces` it lies between; and `corners`, each with its `name` and where it stands, `at`. A mesh, read from an STL file, has no face, edge nor corner to name. The names are those of the part as it stands now: after any change, read them again.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribeBody {
    /// The number of a step of matter in effect: describes the part as it stood just before that step instead, whose edges are those change_edge_blend names. Left out, the part as it stands.
    before_step: Option<usize>,
}

impl Carried for DescribeBody {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|read| {
            let document = &*read.here;
            let Some(step) = self.before_step else {
                return Ok(Report::answering(describing::body(document)));
            };
            let number = steps::operation(document, step)?;
            match document.raised_as(number) {
                Some(
                    Operation::Extrude { .. } | Operation::Revolve { .. } | Operation::Blend { .. },
                ) => {
                    let reopened = document.step_reopened(number);
                    Ok(Report::answering(describing::body_before(
                        document, &reopened,
                    )))
                }
                _ => Err(Refusal::NotAStepOfMatter(step)),
            }
        })
    }
}

/// Describes the part and its history and changes nothing. Answers its `name`, `reference`, true for a STEP or an STL file another program wrote, which has no step and which nothing changes, its `millimeters_per_unit`, null until the part has a scale, and its `steps` in order: each with its number, `step`, its `kind`, and `undone`, true for one taken back that redo would do again, and `later`, true for one that comes after the step held. One started or drawn in a sketch has the `sketch`, and one starting it what it lies `on` (xy, xz, yz, face, section or plane). One of matter has its `sketch`, `mode` and `distance`, or `angle` and `axis`, or how many `edges` and their `size`, with the `taken` one when the faces gave less; its `formula` when it was written as one; `built`, false when its matter cannot be computed, and `broken`, true when a size or an area of it no longer holds. Then its `sections`, which are no steps: each with its number, `section`, what it lies `on` (xy, xz, yz, face or plane), its `distance`, `tilt_about_x`, `tilt_about_y`, `in_front` and `behind`, the numbers of the `sketches` laid on it, `broken`, true when the face it lay on is gone, and otherwise how its cut lies, `origin`, `x_axis`, `y_axis` and `normal`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribePart {}

impl Carried for DescribePart {
    const ONLY_LOOKS: bool = true;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal> {
        workplace.look(|read| Ok(Report::answering(describing::part(read))))
    }
}
