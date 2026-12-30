//! What a hole through a cone takes is read right, near the origin and metres
//! from it, and so is what a fillet of a chamfered key's ridge leaves.
//!
//! Closes #1419.
//! - The table of the issue, drawn again with a fixed seed, is right at 300 mm
//!   and at 3 m to what the coordinates can carry there, a bound the test
//!   derives, [`carried`] —
//!   `a_hole_through_the_cone_of_a_chamfered_corner_takes_what_it_meets`, whose
//!   place is one of the issue's comments' in
//!   `a_hole_through_a_corner_chamfered_at_its_radius_takes_what_it_meets`
//! - So is a plain cone bored beside its axis and through it, away from any
//!   blend — `a_cone_bored_beside_its_axis_or_through_it_loses_what_the_hole_meets`
//! - No volume of a body near the origin moves by more than its last bits —
//!   `the_volumes_near_the_origin_keep_all_but_their_last_bits`
//!
//! Beside the criteria, from the issue's comments: a hole whose rim passes a
//! hair from a cone's point, wrong near the origin too —
//! `a_hole_whose_rim_passes_a_hair_from_a_cone_s_point_takes_what_it_meets` —
//! and whose STEP file was refused for it,
//! `a_key_bored_a_hair_from_its_point_is_read_back_from_step`; and the ridge of a chamfered key rounded,
//! `the_ridge_of_a_chamfered_key_is_rounded_to_its_volume`. The area of the
//! hole's wall, read along the same edges, is held with each volume.

mod step_reader;
mod tangent_runs;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::Random;
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, EdgeName, Loop, step};

use tangent_runs::key::key;
use tangent_runs::{
    Blend, EXACT, Part, carried as placed, circle, ground, rounded_rectangle, tool,
};

/// How many roundings of the reach the kernel takes a place it reads to stand
/// off by (`brep/volume/closing.rs`).
const ROUNDINGS: f64 = 512.0;

/// How far from the origin the parts stand, in millimetres.
const FAR: [f64; 4] = [0.0, 9.0, 300.0, 3000.0];

/// What the coordinates of `body` can carry of its volume: each place of its
/// boundary off by [`ROUNDINGS`] roundings of the furthest coordinate, which
/// sweeps that much over all of its area.
fn carried(body: &Body, area: f64) -> f64 {
    ROUNDINGS * f64::EPSILON * reach(body) * area
}

/// The furthest coordinate of a body.
fn reach(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    low.abs().max(high.abs()).max_element()
}

/// `∫ f` over `[from, to]`, by Simpson's rule on halves until two readings
/// agree.
fn summed(f: &dyn Fn(f64) -> f64, from: f64, to: f64) -> f64 {
    fn halves(f: &dyn Fn(f64) -> f64, at: [f64; 3], read: [f64; 3], whole: f64, deep: u32) -> f64 {
        let [from, middle, to] = at;
        let [low, high] = [(from + middle) / 2.0, (middle + to) / 2.0];
        let [below, above] = [f(low), f(high)];
        let sixth = (to - from) / 12.0;
        let left = sixth * (read[0] + 4.0 * below + read[1]);
        let right = sixth * (read[1] + 4.0 * above + read[2]);
        let gap = left + right - whole;
        if deep == 0 || gap.abs() <= 1e-14 {
            return left + right + gap / 15.0;
        }
        halves(
            f,
            [from, low, middle],
            [read[0], below, read[1]],
            left,
            deep - 1,
        ) + halves(
            f,
            [middle, high, to],
            [read[1], above, read[2]],
            right,
            deep - 1,
        )
    }
    const PARTS: usize = 64;
    let width = (to - from) / PARTS as f64;
    (0..PARTS)
        .map(|part| {
            let at = [0.0, 0.5, 1.0].map(|share| from + width * (part as f64 + share));
            let read = at.map(f);
            let whole = width / 6.0 * (read[0] + 4.0 * read[1] + read[2]);
            halves(f, at, read, whole, 40)
        })
        .sum()
}

/// What the top of a part stands under a point of the plan by, for a place of
/// the plan counted from it: as far as it goes, on a cone, or as far as from
/// the ridge running from there along x, on a key's end.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Top {
    Cone,
    Ridge,
}

impl Top {
    fn under(self, from: DVec2) -> f64 {
        match self {
            Top::Ridge if from.x > 0.0 => from.y.abs(),
            Top::Ridge | Top::Cone => from.length(),
        }
    }
}

/// A part whose top falls away from a point of the plan at one for one, that
/// point `high` over the foot, though the matter may stop short of it; and
/// where its frame stands.
struct Sloped {
    body: Body,
    frame: Frame,
    point: DVec2,
    high: f64,
    top: Top,
}

impl Sloped {
    /// What is wrong of the matter a hole of `radius` through it at `centre`
    /// takes, and of the area of its wall. The top falls in proportion along
    /// every ray from the point, so that what it falls by, summed over the
    /// hole, is a third of its flux along those rays through the rim.
    fn wrong_once_bored(&self, centre: DVec2, radius: f64) -> Vec<String> {
        self.wrong_within(centre, radius, |carried| carried)
    }

    /// The same, held to what `allowed` gives for what the coordinates carry.
    fn wrong_within(
        &self,
        centre: DVec2,
        radius: f64,
        allowed: impl Fn(f64) -> f64,
    ) -> Vec<String> {
        let span = [-1.0, self.high + 1.0];
        let hole = tool(&self.body, self.frame, circle(centre, radius), span);
        let bored = match self.body.difference(&hole) {
            Ok(bored) => bored,
            Err(declined) => return vec![format!("declined, {declined:?}")],
        };
        let rim = |at: f64| {
            let out = DVec2::from_angle(at) * radius;
            (centre - self.point + out, out.perp())
        };
        let fallen = |at: f64| {
            let (from, pace) = rim(at);
            self.top.under(from) * from.perp_dot(pace) / 3.0
        };
        let taken = self.high * PI * radius * radius - summed(&fallen, 0.0, TAU);
        let up = |at: f64| (self.high - self.top.under(rim(at).0)) * radius;
        let wall = summed(&up, 0.0, TAU);

        let area: f64 = numbers(&self.body).map(|face| area(&self.body, face)).sum();
        let slack = allowed(carried(&self.body, area) + carried(&bored, area + wall));
        let mut wrong = Vec::new();
        let read = self.body.volume() - bored.volume();
        if (read - taken).abs() > slack || !read.is_finite() {
            wrong.push(format!(
                "takes {read:.9} for {taken:.9}, off by {:.1e} where {slack:.1e} can be carried",
                (read - taken).abs()
            ));
        }
        let new = self.body.faces_end();
        let read: f64 = (numbers(&bored).filter(|face| *face >= new))
            .map(|face| area_of_new(&bored, face, &self.body))
            .sum();
        if (read - wall).abs() > slack || !read.is_finite() {
            wrong.push(format!("its wall reads {read:.9} of area for {wall:.9}"));
        }
        match wrong.is_empty() {
            true => wrong,
            false => vec![wrong.join("; ")],
        }
    }
}

fn numbers(body: &Body) -> impl Iterator<Item = usize> + '_ {
    (0..body.faces_end())
        .chain(body.pieces())
        .filter(|&face| body.has_face(face))
}

fn area(body: &Body, face: usize) -> f64 {
    body.area_of(face).expect("the face is there")
}

/// The area of a face the hole made, nought for one the part had already.
fn area_of_new(bored: &Body, face: usize, part: &Body) -> f64 {
    if part.has_face(face) {
        0.0
    } else {
        area(bored, face)
    }
}

fn assert_none(wrong: &[String], of: usize) {
    assert!(
        wrong.is_empty(),
        "{} wrong of {of} bodies:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The way the parts are carried off, along no axis, and the same ways round
/// each time: lying flat, and leaning.
fn standing(far: f64) -> [(&'static str, Frame); 2] {
    let to = DVec3::new(0.62, -0.55, 0.56) * far;
    [
        (
            "flat",
            Frame {
                origin: to,
                ..ground()
            },
        ),
        ("tilted", placed(DVec3::new(1.0, -2.0, 0.5), 38.0, to)),
    ]
}

/// A plate 20 by 16 on `frame`, `high`, its corners of `corner`, chamfered at
/// `value` all round its top: the cone of the corner by the origin.
fn plate(frame: Frame, [corner, high, value]: [f64; 3]) -> Sloped {
    let part = Part::block(frame, rounded_rectangle([20.0, 16.0], corner), high);
    let laid = Blend::Chamfer.on(&part.body, &[part.edge(0)], value);
    Sloped {
        body: laid.expect("the plate is chamfered").body,
        frame,
        point: DVec2::splat(corner),
        high: high - value + corner,
        top: Top::Cone,
    }
}

/// The issue's plate, its corners of 1.818 chamfered at nine tenths of it, and
/// a hole wholly within a corner's cone.
#[test]
fn a_hole_through_the_cone_of_a_chamfered_corner_takes_what_it_meets() {
    const CORNER: f64 = 1.818;
    const HOLES: usize = 40;
    let mut wrong = Vec::new();
    for far in FAR {
        let plates = standing(far).map(|(way, frame)| {
            let plate = plate(frame, [CORNER, 6.0, 0.9 * CORNER]);
            (way, plate)
        });
        let mut random = Random::seeded(1419);
        for hole in 0..HOLES {
            let (centre, radius) = std::iter::repeat_with(|| {
                let out = DVec2::from_angle(random.between(PI, 1.5 * PI));
                let from = out * random.between(0.1, 1.0) * CORNER;
                (from, random.between(0.05, 0.4) * CORNER)
            })
            .find(|(from, radius)| {
                let (near, wide) = (from.length() - radius, from.length() + radius);
                let beside = from.max_element() + radius;
                near > 0.12 * CORNER && wide < 0.98 * CORNER && beside < -0.02 * CORNER
            })
            .expect("a hole within the cone");
            let (way, plate) = &plates[hole % 2];
            let found = plate.wrong_once_bored(plate.point + centre, radius);
            wrong.extend(found.iter().map(|wrong| {
                format!("{far} mm off, {way}, a hole of {radius:.3} at {centre:.3}: {wrong}")
            }));
        }
    }
    assert_none(&wrong, FAR.len() * HOLES);
}

/// The first comment's plate, chamfered until its corners' cones end at their
/// points, and its hole.
#[test]
fn a_hole_through_a_corner_chamfered_at_its_radius_takes_what_it_meets() {
    let mut wrong = Vec::new();
    for far in FAR {
        for (way, frame) in standing(far) {
            let found = plate(frame, [3.0, 8.0, 3.0]).wrong_once_bored(DVec2::splat(1.4), 0.5);
            wrong.extend(
                found
                    .iter()
                    .map(|wrong| format!("{far} mm off, {way}: {wrong}")),
            );
        }
    }
    assert_none(&wrong, 2 * FAR.len());
}

/// A cone of 3 on its foot and 3 high, or cut off at 2 where it is `blunt`,
/// its axis over the origin of `frame`.
fn cone(frame: Frame, blunt: bool) -> Sloped {
    let mut corners = vec![DVec2::ZERO, DVec2::new(3.0, 0.0)];
    match blunt {
        true => corners.extend([DVec2::new(1.0, 2.0), DVec2::new(0.0, 2.0)]),
        false => corners.push(DVec2::new(0.0, 3.0)),
    }
    Sloped {
        body: turned(frame, corners),
        frame,
        point: DVec2::ZERO,
        high: 3.0,
        top: Top::Cone,
    }
}

/// The outline of `corners`, each its distance from the axis and its height,
/// turned about the normal of `frame`.
fn turned(frame: Frame, corners: Vec<DVec2>) -> Body {
    let profile = Profile {
        exact: Some((Contour::straight(corners.clone()), Vec::new())),
        sampled: Loop::straight(&corners),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let upright = Frame {
        origin: frame.origin,
        u: frame.u,
        v: frame.normal(),
    };
    let about = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let empty = Body::default();
    let turn = Turn::of(about, TAU, 0.0, &profile);
    let solid = empty.tool_turned(&profile, upright, &turn);
    empty
        .union(&solid.expect("the outline is turned"))
        .expect("the body is built")
}

#[test]
fn a_cone_bored_beside_its_axis_or_through_it_loses_what_the_hole_meets() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for far in FAR {
        for (way, frame) in standing(far) {
            for (what, blunt, centre, radius) in [
                ("cut off, beside its axis", true, [1.6, 0.9], 0.4),
                ("pointed, beside its axis", false, [0.9, 0.5], 0.4),
                ("pointed, well beside its axis", false, [-1.2, 1.7], 0.6),
                ("pointed, through its point", false, [0.1, 0.2], 0.7),
                ("pointed, its point near the rim", false, [-0.4, 0.2], 0.7),
            ] {
                count += 1;
                let found = cone(frame, blunt).wrong_once_bored(centre.into(), radius);
                wrong.extend(
                    (found.iter()).map(|wrong| format!("{far} mm off, {way}, {what}: {wrong}")),
                );
            }
        }
    }
    assert_none(&wrong, count);
}

/// A key `long` between its ends' centres and 2.18 high, chamfered at half its
/// width, 2.18: a roof whose ridge ends at the points of two half cones. The
/// one the ridge leaves along x stands at (0, 2.18).
fn roofed_key(frame: Frame, long: f64) -> Sloped {
    let part = Part::block(frame, key(long, HALF), HALF);
    let laid = Blend::Chamfer.on(&part.body, &[part.edge(0)], HALF);
    Sloped {
        body: laid.expect("the key is chamfered").body,
        frame,
        point: DVec2::new(0.0, HALF),
        high: HALF,
        top: Top::Ridge,
    }
}

const HALF: f64 = 2.18;

/// The rim passes the point by a hair, within the hole or without it, on either
/// side of the cone, along its edge and between: a whole cone, and the end of
/// the second comment's key.
///
/// Far from the origin the angle about the axis of a place a hair from it is
/// told that hair over the hole's radius times worse than the place itself, and
/// so is where the edge ends that turns there: a bound that much wider. Near it
/// the quadrature is what is held, to the kernel's billionth.
#[test]
fn a_hole_whose_rim_passes_a_hair_from_a_cone_s_point_takes_what_it_meets() {
    const RADIUS: f64 = 0.82;
    let mut wrong = Vec::new();
    let mut count = 0;
    for far in [0.0, 24.0, 300.0, 3000.0] {
        for (way, frame) in standing(far) {
            for (what, part) in [
                ("a cone", cone(frame, false)),
                ("a key", roofed_key(frame, 20.0)),
            ] {
                for within in [1e-2, 1e-3, 1e-4, -1e-2, -1e-3] {
                    for towards in [[-1.0, 0.0], [-0.8, 0.6], [0.0, 1.0], [1.0, 0.0]] {
                        count += 1;
                        let centre = part.point + DVec2::from(towards) * (RADIUS - within);
                        let found =
                            part.wrong_within(centre, RADIUS, |carried| match far < 100.0 {
                                true => carried + EXACT * part.high * PI * RADIUS * RADIUS,
                                false => carried * RADIUS / within.abs(),
                            });
                        wrong.extend(found.iter().map(|wrong| {
                            format!(
                                "{far} mm off, {way}, {what}'s point {within} within the rim of \
                                 a hole towards {towards:?}: {wrong}"
                            )
                        }));
                    }
                }
            }
        }
    }
    assert_none(&wrong, count);
}

#[test]
fn a_key_bored_a_hair_from_its_point_is_read_back_from_step() {
    const RADIUS: f64 = 0.82;
    let mut refused = Vec::new();
    let mut count = 0;
    for far in [24.0, 300.0, 3000.0] {
        for (way, frame) in standing(far) {
            let key = roofed_key(frame, 20.0);
            for within in [1e-2, 1e-3, 1e-4] {
                for towards in [[-1.0, 0.0], [-0.8, 0.6], [0.0, 1.0], [1.0, 0.0]] {
                    count += 1;
                    let centre = key.point + DVec2::from(towards) * (RADIUS - within);
                    let bored = drilled(&key.body, frame, centre, RADIUS);
                    let text = step::of(&bored, 1.0).expect("the key is written");
                    let what = match step::read(&text, 1.0) {
                        Ok(read) if read.len() == 1 && read[0].is_exact() => continue,
                        Ok(read) => format!("read as {} bodies, or not exact", read.len()),
                        Err(unread) => format!("{unread:?}"),
                    };
                    refused.push(format!(
                        "{far} mm off, {way}, the point {within} within the rim of a hole \
                         towards {towards:?}: {what}"
                    ));
                }
            }
        }
    }
    assert_none(&refused, count);
}

/// The ridge's edge: between the points of the key's two ends.
fn ridge(key: &Sloped, long: f64) -> EdgeName {
    let place = |x: f64| key.frame.at(DVec2::new(x, HALF)) + key.frame.normal() * HALF;
    let ends = [0.0, long].map(place);
    (key.body.drawn_edges().into_iter())
        .find(|edge| {
            let [first, last] = [edge.points[0], edge.points[edge.points.len() - 1]];
            let runs =
                |from: DVec3, to: DVec3| first.distance(from) < 1e-6 && last.distance(to) < 1e-6;
            runs(ends[0], ends[1]) || runs(ends[1], ends[0])
        })
        .expect("the key has a ridge")
        .name
}

/// The second comment's key, 2 long, its ridge rounded at 0.218. The roof falls
/// at one for one either side, so the round's axis runs `√2 r` under the ridge
/// and it takes, `y` off the middle and up to `r/√2`, what stands over
/// `√2 r − √(r² − y²)` under the ridge's height: all along the ridge, and past
/// each end as far as the cone stands over it. The round touches the roof, and
/// where two faces touch a place is told to the kernel's tolerance only: it may
/// stand off by that much over the area of the round, no more than it covers.
#[test]
fn the_ridge_of_a_chamfered_key_is_rounded_to_its_volume() {
    const LONG: f64 = 2.0;
    const ROUND: f64 = 0.218;
    let under = |y: f64| ROUND * 2f64.sqrt() - (ROUND * ROUND - y * y).sqrt();
    let along = |y: f64| (under(y) - y) * LONG;
    // Past an end the cone falls by the distance to its point.
    let past = |y: f64| {
        let (deep, y) = (under(y), y.max(1e-300));
        let out = (deep * deep - y * y).max(0.0).sqrt();
        (deep * out - y * y * ((out + deep) / y).ln()) / 2.0
    };
    let edge = ROUND / 2f64.sqrt();
    let taken = 2.0 * summed(&along, 0.0, edge) + 4.0 * summed(&past, 0.0, edge);
    let whole = HALF * HALF * LONG + PI * HALF.powi(3) / 3.0;
    let area =
        2f64.sqrt() * (2.0 * LONG * HALF + PI * HALF * HALF) + 2.0 * LONG * HALF + PI * HALF * HALF;

    let mut wrong = Vec::new();
    for far in FAR {
        for (way, frame) in standing(far) {
            let key = roofed_key(frame, LONG);
            let rounded = key.body.fillet_edges(&[ridge(&key, LONG)], ROUND);
            let body = rounded.expect("the ridge is rounded").body;
            let tolerance = Scale::of(reach(&body)).eps();
            let laid = PI / 2.0 * ROUND * (LONG + 2.0 * ROUND);
            let (read, slack) = (body.volume(), carried(&body, area) + tolerance * laid);
            if (read - whole + taken).abs() > slack || !read.is_finite() {
                wrong.push(format!(
                    "{far} mm off, {way}: it holds {read:.9} for {:.9}, off by {:.1e} where \
                     {slack:.1e} can be carried",
                    whole - taken,
                    (read - whole + taken).abs()
                ));
            }
        }
    }
    assert_none(&wrong, 2 * FAR.len());
}

/// `part` less a hole of `radius` along the normal of `frame` at `centre`.
fn drilled(part: &Body, frame: Frame, centre: DVec2, radius: f64) -> Body {
    let drill = tool(part, frame, circle(centre, radius), [-40.0, 40.0]);
    part.difference(&drill).expect("the hole is drilled")
}

/// Parts a few tens across, on `frame` near the origin: the kinds of face, and
/// the kinds of edge two of them meet along. None is bored through a cone: what is
/// read of those is to move for the better, by less than a billionth here, and
/// is held to its closed form above.
fn near_the_origin(frame: Frame) -> Vec<(&'static str, Body)> {
    let block = || Part::block(frame, rounded_rectangle([20.0, 16.0], 3.0), 6.0);
    let blended = |blend: Blend, value: f64| {
        let block = block();
        let laid = blend.on(&block.body, &[block.edge(0)], value);
        laid.expect("the block is blended").body
    };
    let turned_to = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let [u, v, up] = [frame.u, frame.v, frame.normal()];
        Frame {
            origin: frame.origin + up * 3.0,
            u,
            v: v * cos + up * sin,
        }
    };
    let shaft = Part::block(frame, circle(DVec2::new(8.0, 5.0), 5.0), 12.0).body;
    let half = tool(
        &shaft,
        turned_to(25.0),
        Contour::rectangle(DVec2::splat(-60.0), DVec2::splat(60.0)),
        [2.0, 90.0],
    );
    let across = turned_to(90.0);
    vec![
        ("a block", block().body),
        ("chamfered", blended(Blend::Chamfer, 0.8)),
        ("rounded", blended(Blend::Fillet, 0.8)),
        ("rounded to its corners", blended(Blend::Fillet, 3.0)),
        (
            "a shaft cut at a slant",
            (shaft.difference(&half)).expect("it is cut"),
        ),
        (
            "a shaft bored across",
            drilled(&shaft, across, DVec2::new(8.5, 2.0), 2.0),
        ),
        (
            "a shaft bored at a slant",
            drilled(&shaft, turned_to(55.0), DVec2::new(8.5, 6.0), 2.0),
        ),
        ("a cone", cone(frame, true).body),
    ]
}

/// What `near_the_origin` holds, on the ground and leaning: the volume, and the
/// area of all the faces.
const HELD: [[[f64; 2]; 8]; 2] = [
    [
        [1_873.646_003_293_848_5, 1_025.646_003_293_849],
        [1_852.790_310_545_169, 993.485_526_935_55],
        [1_864.618_746_313_064_3, 1_002.407_654_409_120_6],
        [1_752.663_675_999_238_2, 935.566_340_470_005_8],
        [592.056_236_383_073, 402.021_410_001_618_1],
        [820.052_823_964_036_5, 628.003_191_722_262_2],
        [793.618_505_056_480_3, 645.650_578_322_790_6],
        [27.227_136_331_111_538, 66.958_990_041_164_87],
    ],
    [
        [1_873.646_003_293_850_3, 1_025.646_003_293_849],
        [1_852.790_310_545_169_6, 993.485_526_935_550_2],
        [1_864.618_746_313_064_3, 1_002.407_654_409_120_8],
        [1_752.663_675_999_239, 935.566_340_470_006_3],
        [592.056_236_383_072_8, 402.021_410_001_617_65],
        [820.052_823_964_036_5, 628.003_191_722_262_7],
        [793.618_505_056_481, 645.650_578_322_790_6],
        [27.227_136_331_111_566, 66.958_990_041_164_87],
    ],
];

#[test]
fn the_volumes_near_the_origin_keep_all_but_their_last_bits() {
    /// Of the reach times the area, what a sum over the faces of the moments of
    /// their places rounds to: a few bits of each, on any machine.
    const LAST_BITS: f64 = 16.0 * f64::EPSILON;
    let near = placed(DVec3::new(1.0, -2.0, 0.5), 38.0, DVec3::new(4.0, -5.0, 6.0));
    let mut moved = Vec::new();
    for (frame, held) in [ground(), near].into_iter().zip(HELD) {
        for ((what, body), [volume, area]) in near_the_origin(frame).into_iter().zip(held) {
            let read = [
                body.volume(),
                numbers(&body).map(|face| self::area(&body, face)).sum(),
            ];
            if (read[0] - volume).abs() > LAST_BITS * reach(&body) * area
                || (read[1] - area).abs() > LAST_BITS * area
            {
                moved.push(format!("{what}: {read:?} for {volume:?} and {area:?}"));
            }
        }
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}
