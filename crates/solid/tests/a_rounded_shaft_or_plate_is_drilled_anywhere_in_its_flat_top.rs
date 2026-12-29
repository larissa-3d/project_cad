//! A shaft or a plate whose top edge was rounded, drilled or joined to a post
//! in the flat its round leaves. Until #1402 a hole standing further from the
//! axis than the inner side of the round's whole tube was declined
//! `Unsupported`, though the part has no face there: on a shaft of radius 3
//! rounded by 0.8 the flat reaches 2.2, and a hole was built only where it
//! stood wholly within 1.4.
//!
//! Closes #1402.
//! - An upright hole of radius 0.3, 0.5 and 1 wholly inside the flat top of
//!   that shaft is built at the volume the arithmetic gives, wherever it
//!   stands in it —
//!   `an_upright_hole_wholly_inside_the_flat_top_of_a_rounded_shaft_is_built_wherever_it_stands`.
//!   Read as: the shaft 10 high, every hole on a grid of places from the axis
//!   out to 0.1 short of the round and of turns about it, through and blind,
//!   the shaft's matter by Pappus less the hole's. And the same shaft turned
//!   and moved away from the origin, or read from a STEP file, its round in
//!   one, two or four arcs —
//!   `a_rounded_shaft_turned_and_moved_away_from_the_origin_is_drilled_and_joined_in_its_flat_top`
//!   and
//!   `a_rounded_shaft_read_from_step_is_drilled_and_joined_in_its_flat_top_however_its_round_was_parted`.
//!   And drilled again beside a first hole, or cut by a square pocket —
//!   `a_second_hole_is_drilled_beside_a_first_in_the_flat_top_of_a_rounded_shaft`
//!   and
//!   `a_square_pocket_is_cut_in_the_flat_top_of_a_rounded_shaft`. And past
//!   the issue's round, where the round is as large as the flat top or larger,
//!   1.5, 2 and 2.5, and its whole tube reaches the axis: holes of 0.1 and 0.3
//!   and posts short of it, built, and the same reaching it, declined or built
//!   right —
//!   `a_shaft_whose_round_is_as_large_as_its_flat_top_or_larger_is_drilled_and_joined_in_it`
//! - A post joined in the same places is built alike —
//!   `a_post_is_joined_wherever_it_stands_in_the_flat_top_of_a_rounded_shaft`
//! - A plate with rounded corners and a rounded top edge is drilled in its
//!   flat top near a corner —
//!   `a_plate_with_rounded_corners_and_a_rounded_top_edge_is_drilled_near_each_corner_and_in_its_middle`.
//!   Read as: a plate 20 by 16 and 6 high, its corners rounded by 3 and its
//!   whole top edge by 0.8, so that each corner of the round is a quarter of
//!   the shaft's, bounded by two arcs of its tube. Read from a STEP file: the
//!   kernel declines the round of such an edge itself, `Unsupported`, which
//!   is not this issue's
//! - Each body is exact, closed and uncrossed, and is written to STEP and read
//!   back — `held`, which every test here calls, for the first half, and
//!   `each_rounded_part_drilled_or_joined_in_its_flat_top_is_written_to_step_and_read_back_at_its_volume`.
//!   Read as: by our own reader and by one that knows nothing of the kernel,
//!   one place in three of the grid, through, blind and as a post, and the
//!   plate drilled near a corner
//!
//! What must not break, never a wrong body:
//! - A hole that touches the face of the round, or comes within the tolerance
//!   of it, is declined or built as today —
//!   `a_hole_within_a_few_tolerances_of_the_round_is_declined_or_built_right`.
//!   Read as: declined `Unsupported`, or built at the arithmetic's volume; and
//!   so is one that reaches the round, at the volume a quadrature gives —
//!   `a_hole_or_a_post_that_reaches_the_round_is_declined_or_built_right`
//! - The holes through a ring that are built today (#624), and what the kernel
//!   says of two whole surfaces —
//!   `a_hole_in_the_hollow_of_a_ring_is_built_and_one_that_reaches_its_inner_side_is_declined_or_built_right`.
//!   Read as: an upright hole through the hollow of a ring; and, past the
//!   issue, one that reaches the ring between the circles or the arcs that
//!   bound its face, where those stand further off than the face bulges. The
//!   relation of two whole surfaces is held in `relation/tests/round.rs`

mod step_reader;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{Random, closed, enclosed, uncrossed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop, step};
use step_reader::hand_written::{Head, a_shaft_in_parts};
use step_reader::rounded_plates::a_plate_rounded_along_its_top;

/// How near the arithmetic an exact volume comes, as a fraction of it: the
/// kernel's billionth.
const EXACT: f64 = 1e-9;

/// The drawing's tolerance, as a share of the reach of a body's own box, over
/// the area of its curved faces: `body/drawn.rs`'s, which no public constant
/// gives.
const DRAWN: f64 = 2e-4;

/// The radius of the shaft, and of the plate's corners.
const RADIUS: f64 = 3.0;

/// The radius the top edge is rounded at.
const ROUND: f64 = 0.8;

/// How far from the axis the flat top reaches.
const FLAT: f64 = RADIUS - ROUND;

/// How high the shaft stands.
const TALL: f64 = 10.0;

/// The length, the breadth and the height of the plate.
const PLATE: [f64; 3] = [20.0, 16.0, 6.0];

/// The radii the issue drills.
const RADII: [f64; 3] = [0.3, 0.5, 1.0];

/// How deep a blind hole goes, and how high a post stands.
const DEEP: f64 = 2.5;

/// The number the top of a raised part answers to.
const TOP: u32 = 1;

/// Where a part stands: turned, then moved.
#[derive(Clone, Copy, Debug)]
struct Stand {
    turn: DQuat,
    at: DVec3,
}

const AS_DRAWN: Stand = Stand {
    turn: DQuat::IDENTITY,
    at: DVec3::ZERO,
};

impl Stand {
    /// `outline` drawn `from` above the part's foot and raised by `height`, a
    /// tool of `part`.
    fn raised(self, part: &Body, outline: Contour, [from, height]: [f64; 2]) -> Body {
        let up = self.turn * DVec3::Z;
        let frame = Frame {
            origin: self.at + up * from,
            u: self.turn * DVec3::X,
            v: self.turn * DVec3::Y,
        };
        part.tool_raised(&profile(outline, &[]), frame, up * height)
            .expect("the tool raises")
    }
}

/// An outline as the drawing hands it to the exact kernel.
fn profile(outline: Contour, sampled: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn circle(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

/// A square of `half` its side about `center`, turned by `turn`.
fn square(center: DVec2, half: f64, turn: f64) -> Contour {
    let corners = (0..4).map(|quarter| {
        let way = DVec2::from_angle(turn + FRAC_PI_2 * f64::from(quarter));
        center + way.rotate(DVec2::splat(half))
    });
    Contour::straight(corners.collect())
}

/// A part of the arithmetic: the body, the matter it holds, and no less than
/// the area of its curved faces.
#[derive(Clone)]
struct Known {
    body: Body,
    volume: f64,
    curved: f64,
}

/// The matter under a top edge rounded by `round`, the area of the part `t` further
/// out than its flat top being `c0 + c1·t + c2·t²`.
fn under_the_round(round: f64, [c0, c1, c2]: [f64; 3]) -> f64 {
    c0 * round + c1 * PI * round.powi(2) / 4.0 + c2 * 2.0 * round.powi(3) / 3.0
}

/// `body`, a shaft whose top is rounded by `round`.
fn shaft_of(body: Body, round: f64) -> Known {
    let (low, flat) = (TALL - round, RADIUS - round);
    let under = under_the_round(round, [flat * flat, 2.0 * flat, 1.0].map(|part| part * PI));
    Known {
        body,
        volume: PI * RADIUS * RADIUS * low + under,
        curved: TAU * RADIUS * TALL,
    }
}

fn shaft(stand: Stand) -> Known {
    shaft_rounded(stand, ROUND)
}

/// The shaft, its top rounded by `round`.
fn shaft_rounded(stand: Stand, round: f64) -> Known {
    let part = Body::default();
    let raised = part
        .union(&stand.raised(&part, circle(DVec2::ZERO, RADIUS), [0.0, TALL]))
        .expect("the shaft is built");
    let rim = (raised.edge_names().into_iter())
        .find(|name| name.between.contains(&vec![TOP]))
        .expect("the shaft has a top rim");
    let laid = raised.fillet(&rim, round).expect("the rim is rounded");
    assert_eq!(laid.taken, round, "the round asked is the round laid");
    shaft_of(laid.body, round)
}

fn alone(text: &str, what: &str) -> Body {
    let mut bodies =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// The plate, one corner of its box at the origin.
fn plate() -> Known {
    let [long, wide, high] = PLATE;
    let (flat_long, flat_wide) = (long - 2.0 * ROUND, wide - 2.0 * ROUND);
    let corners = 4.0 - PI;
    let area =
        |t: f64| (flat_long + 2.0 * t) * (flat_wide + 2.0 * t) - corners * (FLAT + t) * (FLAT + t);
    let under = under_the_round(
        ROUND,
        [
            area(0.0),
            2.0 * (flat_long + flat_wide) - corners * 2.0 * FLAT,
            4.0 - corners,
        ],
    );
    let text = a_plate_rounded_along_its_top(PLATE, RADIUS, ROUND);
    Known {
        body: alone(&text, "the plate"),
        volume: area(ROUND) * (high - ROUND) + under,
        curved: TAU * RADIUS * high + 2.0 * (long + wide) * ROUND * FRAC_PI_2,
    }
}

/// What is done in the flat top of a part.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Work {
    Through,
    Blind,
    Post,
}

/// Holds that a body is exact, its surface closed, no face through another,
/// the matter it holds what the arithmetic promised and the matter its
/// triangles enclose that within the drawing's tolerance; or says what is
/// wrong with it.
fn held(body: &Body, volume: f64, curved: f64) -> Result<(), String> {
    if !body.is_exact() {
        return Err("not exact".to_owned());
    }
    let apart = (body.volume() - volume).abs();
    if apart > EXACT * volume {
        return Err(format!(
            "holds {}, where arithmetic promised {volume}, {apart:e} apart",
            body.volume()
        ));
    }
    let triangles = body.triangles();
    closed(&triangles).map_err(|flaw| format!("drawn open, {flaw:?}"))?;
    uncrossed(&triangles).map_err(|flaw| format!("drawn crossed, {flaw:?}"))?;
    let (low, high) = body.bounds().expect("a body has a box");
    let reach = Scale::of(low.abs().max(high.abs()).max_element()).reach();
    let drawn = enclosed(&triangles);
    if (drawn - volume).abs() > DRAWN * reach * curved {
        return Err(format!("its triangles enclose {drawn}, not {volume}"));
    }
    Ok(())
}

/// What was tried and what it answered.
#[derive(Default)]
struct Tally {
    tried: usize,
    declined: Vec<String>,
    wrong: Vec<String>,
}

impl Tally {
    /// Notes what came of `what`, and gives the body back where it was built
    /// right.
    fn note(&mut self, what: String, made: Result<Known, Declined>) -> Option<Known> {
        self.tried += 1;
        match made {
            Err(declined) => self.declined.push(format!("{what}: {declined:?}")),
            Ok(known) => match held(&known.body, known.volume, known.curved) {
                Ok(()) => return Some(known),
                Err(fault) => self.wrong.push(format!("{what}: {fault}")),
            },
        }
        None
    }

    fn never_wrong(&self) {
        assert!(self.tried > 0, "nothing was tried");
        assert!(
            self.wrong.is_empty(),
            "{} of {} built wrong:\n{}",
            self.wrong.len(),
            self.tried,
            self.wrong.join("\n")
        );
    }

    fn all_built(&self) {
        self.never_wrong();
        assert!(
            self.declined.is_empty(),
            "{} of {} declined:\n{}",
            self.declined.len(),
            self.tried,
            self.declined.join("\n")
        );
    }

    /// Holds that nothing was built wrong, and that whatever was declined was
    /// declined as a pair the kernel builds no curve for.
    fn declined_or_built_right(&self) {
        self.never_wrong();
        let otherwise: Vec<&String> = (self.declined.iter())
            .filter(|declined| !declined.ends_with(": Unsupported"))
            .collect();
        assert!(
            otherwise.is_empty(),
            "declined for another reason: {otherwise:#?}"
        );
    }
}

/// `part`, `high` where it stands, worked at `center` with a tool of `radius`
/// that takes or adds all its own matter.
fn worked(
    part: &Known,
    (stand, high): (Stand, f64),
    work: Work,
    center: DVec2,
    radius: f64,
) -> Result<Known, Declined> {
    let disc = PI * radius * radius;
    let (span, depth) = match work {
        Work::Through => ([-1.0, high + 2.0], high),
        Work::Blind => ([high - DEEP, DEEP + 1.0], DEEP),
        Work::Post => ([high, DEEP], DEEP),
    };
    let tool = stand.raised(&part.body, circle(center, radius), span);
    let (body, volume) = match work {
        Work::Post => (part.body.union(&tool)?, part.volume + disc * depth),
        _ => (part.body.difference(&tool)?, part.volume - disc * depth),
    };
    Ok(Known {
        body,
        volume,
        curved: part.curved + TAU * radius * depth,
    })
}

/// Every place of the grid: a radius, and a centre whose hole stands wholly in
/// the flat top, 0.1 short of the round at the furthest.
fn places() -> Vec<(f64, DVec2)> {
    let mut places = Vec::new();
    for radius in RADII {
        let furthest = FLAT - 0.1 - radius;
        for step in 0..=5 {
            let off = furthest * f64::from(step) / 5.0;
            for degrees in [0.0, 37.0, 135.0, 262.0] {
                places.push((radius, DVec2::from_angle(f64::to_radians(degrees)) * off));
                if step == 0 {
                    break;
                }
            }
        }
    }
    places
}

/// The shaft worked at every place of the grid, each body held.
fn over_the_grid(works: &[Work]) -> Tally {
    let part = shaft(AS_DRAWN);
    let mut tally = Tally::default();
    for (radius, center) in places() {
        for &work in works {
            tally.note(
                format!("{work:?} of {radius} at {center}"),
                worked(&part, (AS_DRAWN, TALL), work, center, radius),
            );
        }
    }
    tally
}

/// Three places between the axis and the round, one a radius, each past the
/// inner side of the round's whole tube.
fn three_places(random: &mut Random) -> [(f64, DVec2); 3] {
    RADII.map(|radius| {
        let off = random.between(FLAT - ROUND, FLAT - 0.1) - radius;
        let around = DVec2::from_angle(random.between(0.0, TAU));
        (radius, around * off)
    })
}

/// The largest tolerance the kernel reads a part of the shaft's size at.
fn tolerance() -> f64 {
    Scale::of(TALL + 1.0).eps()
}

/// What an upright hole of `radius`, `off` from an axis, its own aside,
/// takes out of a part `high(ρ)` thick at `ρ` from that axis: `2ρ·acos(…)` of
/// each circle about the axis stands in the hole. Summed between `kinks` by
/// Simpson's rule, in an angle that takes the square roots at their ends.
fn taken(off: f64, radius: f64, kinks: &[f64], high: impl Fn(f64) -> f64) -> f64 {
    const STEPS: usize = 1 << 12;
    let (near, far) = (off - radius, off + radius);
    let mut ends = vec![near.max(0.0), near.abs(), far];
    ends.extend(
        kinks
            .iter()
            .filter(|&&kink| near.max(0.0) < kink && kink < far),
    );
    ends.sort_by(f64::total_cmp);
    let across = |rho: f64| {
        if rho <= 0.0 {
            return 0.0;
        }
        let cosine = (rho * rho + off * off - radius * radius) / (2.0 * rho * off);
        2.0 * rho * cosine.clamp(-1.0, 1.0).acos()
    };
    let piece = |from: f64, to: f64| {
        let (middle, half) = (from.midpoint(to), (to - from) / 2.0);
        let step = PI / STEPS as f64;
        let sum: f64 = (0..=STEPS)
            .map(|index| {
                let angle = step * index as f64;
                let rho = middle - half * angle.cos();
                let weight = match index {
                    0 | STEPS => 1.0,
                    _ if index % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                weight * across(rho) * high(rho) * half * angle.sin()
            })
            .sum();
        sum * step / 3.0
    };
    ends.windows(2).map(|ends| piece(ends[0], ends[1])).sum()
}

/// How high the shaft stands at `rho` from its axis, its top rounded by
/// `round`.
fn top_of(round: f64, rho: f64) -> f64 {
    if rho > RADIUS {
        return 0.0;
    }
    let past = (rho - (RADIUS - round)).max(0.0);
    TALL - round + (round * round - past * past).max(0.0).sqrt()
}

/// The radius the circle turned into the ring is centred at, and its own.
const RING: [f64; 2] = [5.0, 1.5];

/// The ring about the vertical through the origin, turned by `angle`.
fn ring(angle: f64) -> Known {
    let [major, minor] = RING;
    let center = DVec2::X * major;
    let sampled: Vec<DVec2> = (0..32)
        .map(|step| center + DVec2::from_angle(TAU * f64::from(step) / 32.0) * minor)
        .collect();
    let profile = profile(circle(center, minor), &sampled);
    let frame = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let part = Body::default();
    let turned = part
        .tool_turned(&profile, frame, &Turn::of(along_v, angle, 0.0, &profile))
        .expect("the ring turns");
    Known {
        body: part.union(&turned).expect("the ring is a part"),
        volume: angle * major * PI * minor * minor,
        curved: angle * major * TAU * minor,
    }
}

/// The ring less all that stands past 1 above or below its middle: its inner
/// side is bounded by two circles 3.88 from the axis, and bulges to 3.5.
fn tyre() -> Known {
    let [major, minor] = RING;
    let whole = ring(TAU);
    let slab = Contour::rectangle(DVec2::splat(-10.0), DVec2::splat(10.0));
    let body = [1.0, -4.0].into_iter().fold(whole.body, |body, from| {
        let slab = AS_DRAWN.raised(&body, slab.clone(), [from, 3.0]);
        body.difference(&slab).expect("the ring is cut level")
    });
    let section = 2.0 * ((minor * minor - 1.0).sqrt() + minor * minor * (1.0 / minor).asin());
    Known {
        body,
        volume: TAU * major * section,
        curved: whole.curved,
    }
}

#[test]
fn an_upright_hole_wholly_inside_the_flat_top_of_a_rounded_shaft_is_built_wherever_it_stands() {
    over_the_grid(&[Work::Through, Work::Blind]).all_built();
}

#[test]
fn a_post_is_joined_wherever_it_stands_in_the_flat_top_of_a_rounded_shaft() {
    over_the_grid(&[Work::Post]).all_built();
}

#[test]
fn a_plate_with_rounded_corners_and_a_rounded_top_edge_is_drilled_near_each_corner_and_in_its_middle()
 {
    let part = plate();
    held(&part.body, part.volume, part.curved).expect("the plate is the arithmetic's");
    let [long, wide, high] = PLATE;
    let middle = DVec2::new(long, wide) / 2.0;
    let corner = middle - DVec2::splat(RADIUS);
    let mut tally = Tally::default();
    for radius in RADII {
        let mut centers = vec![middle];
        for side in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let side = DVec2::from(side);
            for degrees in [-30.0, 0.0, 20.0] {
                let out = DVec2::from_angle(f64::to_radians(degrees)).rotate(side.normalize());
                centers.push(middle + side * corner + out * (FLAT - 0.1 - radius));
            }
        }
        for center in centers {
            for work in [Work::Through, Work::Blind] {
                tally.note(
                    format!("{work:?} of {radius} at {center}"),
                    worked(&part, (AS_DRAWN, high), work, center, radius),
                );
            }
        }
    }
    tally.all_built();
}

#[test]
fn a_rounded_shaft_turned_and_moved_away_from_the_origin_is_drilled_and_joined_in_its_flat_top() {
    let mut tally = Tally::default();
    for seed in 0..6 {
        let mut random = Random::seeded(seed);
        let mut number = |reach: f64| random.between(-reach, reach);
        let axis = DVec3::new(number(1.0), number(1.0), number(1.0)).normalize();
        let stand = Stand {
            turn: DQuat::from_axis_angle(axis, number(PI)),
            at: DVec3::new(number(200.0), number(200.0), number(200.0)),
        };
        let part = shaft(stand);
        for (radius, center) in three_places(&mut random) {
            for work in [Work::Through, Work::Blind, Work::Post] {
                tally.note(
                    format!("seed {seed}, {work:?} of {radius} at {center}"),
                    worked(&part, (stand, TALL), work, center, radius),
                );
            }
        }
    }
    tally.all_built();
}

#[test]
fn a_rounded_shaft_read_from_step_is_drilled_and_joined_in_its_flat_top_however_its_round_was_parted()
 {
    let ours = step::of(&shaft(AS_DRAWN).body, 1.0).expect("the shaft is written");
    let files = [
        ("one arc", a_shaft_in_parts(Head::Rounded, &[0.0; 1])),
        ("two arcs", a_shaft_in_parts(Head::Rounded, &[0.0; 2])),
        ("four arcs", a_shaft_in_parts(Head::Rounded, &[0.0; 4])),
        ("our own file", ours),
    ];
    let mut random = Random::seeded(1402);
    let mut tally = Tally::default();
    for (what, text) in &files {
        let part = shaft_of(alone(text, what), ROUND);
        for (radius, center) in three_places(&mut random) {
            for work in [Work::Through, Work::Blind, Work::Post] {
                tally.note(
                    format!("{what}, {work:?} of {radius} at {center}"),
                    worked(&part, (AS_DRAWN, TALL), work, center, radius),
                );
            }
        }
    }
    tally.all_built();
}

/// Holds that `known`, written to STEP, reads back at its volume: by our
/// reader, as one exact body, and by the tests' own, its loops on its faces
/// within the tolerance the file declares, the kernel's or finer.
fn reads_back(known: &Known, what: &str) {
    let text = step::of(&known.body, 1.0)
        .unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"));
    let back = alone(&text, what);
    if let Err(fault) = held(&back, known.volume, known.curved) {
        panic!("{what}, read back: {fault}");
    }
    let solid = step_reader::read(&text)
        .unwrap_or_else(|fault| panic!("{what}: the file does not read back, {fault}"));
    let (low, high) = known.body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    let tolerance = Scale::HAIR * Scale::of(reach).eps() * (1.0 + 1e-12);
    assert!(
        solid.uncertainty <= tolerance,
        "{what}: the file declares {}",
        solid.uncertainty
    );
    assert!(
        solid.worst <= solid.uncertainty,
        "{what}: a loop stands {} off its face or its edge",
        solid.worst
    );
    assert!(
        (solid.volume - known.volume).abs() <= tolerance * solid.area,
        "{what}: the file encloses {}, not {}",
        solid.volume,
        known.volume
    );
}

#[test]
fn each_rounded_part_drilled_or_joined_in_its_flat_top_is_written_to_step_and_read_back_at_its_volume()
 {
    let part = shaft(AS_DRAWN);
    let mut tally = Tally::default();
    let mut built = Vec::new();
    for (radius, center) in places().into_iter().step_by(3) {
        for work in [Work::Through, Work::Blind, Work::Post] {
            let what = format!("{work:?} of {radius} at {center}");
            let made = worked(&part, (AS_DRAWN, TALL), work, center, radius);
            built.extend(tally.note(what.clone(), made).map(|known| (what, known)));
        }
    }
    let part = plate();
    let center = DVec2::splat(RADIUS - 1.0);
    let what = "the plate drilled near a corner".to_owned();
    let made = worked(&part, (AS_DRAWN, PLATE[2]), Work::Through, center, 0.5);
    built.extend(tally.note(what.clone(), made).map(|known| (what, known)));
    for (what, known) in &built {
        reads_back(known, what);
    }
    tally.all_built();
}

#[test]
fn a_second_hole_is_drilled_beside_a_first_in_the_flat_top_of_a_rounded_shaft() {
    let part = shaft(AS_DRAWN);
    let mut tally = Tally::default();
    for (first, second) in [
        ((0.5, DVec2::new(1.5, 0.3)), (0.5, DVec2::new(-1.4, 0.2))),
        ((1.0, DVec2::new(0.0, 1.1)), (0.3, DVec2::new(0.4, -1.6))),
        ((0.3, DVec2::ZERO), (0.5, DVec2::new(1.1, 1.1))),
    ] {
        for work in [Work::Through, Work::Blind, Work::Post] {
            let stands = (AS_DRAWN, TALL);
            let made = worked(&part, stands, Work::Through, first.1, first.0)
                .and_then(|drilled| worked(&drilled, stands, work, second.1, second.0));
            tally.note(format!("{first:?}, then {work:?} {second:?}"), made);
        }
    }
    tally.all_built();
}

#[test]
fn a_square_pocket_is_cut_in_the_flat_top_of_a_rounded_shaft() {
    let part = shaft(AS_DRAWN);
    let mut tally = Tally::default();
    for (half, off) in [(0.4, 0.0), (0.4, 1.4), (0.7, 1.0), (1.45, 0.0)] {
        for degrees in [0.0, 25.0, 45.0] {
            let turn = f64::to_radians(degrees);
            let outline = square(DVec2::X * off, half, turn);
            let pocket = AS_DRAWN.raised(&part.body, outline, [TALL - DEEP, DEEP + 1.0]);
            let made = part.body.difference(&pocket).map(|body| Known {
                body,
                volume: part.volume - 4.0 * half * half * DEEP,
                curved: part.curved,
            });
            tally.note(format!("{half} either side, {off} off, {degrees}°"), made);
        }
    }
    tally.all_built();
}

#[test]
fn a_hole_within_a_few_tolerances_of_the_round_is_declined_or_built_right() {
    let part = shaft(AS_DRAWN);
    let mut tally = Tally::default();
    for radius in RADII {
        for tolerances in [
            -30.0, -10.0, -5.0, -4.0, -3.0, -1.0, -0.5, 0.0, 0.5, 1.0, 3.0,
        ] {
            let off = FLAT - radius + tolerances * tolerance();
            for degrees in [0.0, 37.0] {
                let center = DVec2::from_angle(f64::to_radians(degrees)) * off;
                for work in [Work::Through, Work::Blind, Work::Post] {
                    tally.note(
                        format!("{work:?} of {radius} at {degrees}°, {tolerances} tolerances past"),
                        worked(&part, (AS_DRAWN, TALL), work, center, radius),
                    );
                }
            }
        }
    }
    tally.declined_or_built_right();
}

#[test]
fn a_hole_or_a_post_that_reaches_the_round_is_declined_or_built_right() {
    for off in [1.5, 0.2] {
        let clear = taken(off, 0.5, &[], |rho| top_of(ROUND, rho));
        let promised = PI * 0.25 * TALL;
        assert!(
            (clear - promised).abs() < 1e-11 * promised,
            "the quadrature takes {clear} of a hole that takes {promised}"
        );
    }
    reaching(ROUND, &RADII, &[2.201, 2.3, 2.6, 2.99, 3.0, 3.2]).declined_or_built_right();
}

/// Holes and posts of `radii` on a shaft rounded by `round`, each reaching as
/// far from its axis as one of `reaches`: a hole through, and a post sunk to
/// half the shaft where it stays inside its side.
fn reaching(round: f64, radii: &[f64], reaches: &[f64]) -> Tally {
    let part = shaft_rounded(AS_DRAWN, round);
    let top = |rho: f64| top_of(round, rho);
    let kinks = [RADIUS - round, RADIUS];
    let mut tally = Tally::default();
    for &radius in radii {
        for &reached in reaches {
            let off = reached - radius;
            let center = DVec2::from_angle(0.6) * off;
            let hole = AS_DRAWN.raised(&part.body, circle(center, radius), [-1.0, TALL + 2.0]);
            let made = part.body.difference(&hole).map(|body| Known {
                body,
                volume: part.volume - taken(off, radius, &kinks, top),
                curved: part.curved + TAU * radius * TALL,
            });
            tally.note(
                format!("rounded by {round}, a hole of {radius} reaching {reached}"),
                made,
            );
            if reached > RADIUS {
                continue;
            }
            let high = TALL + 2.0;
            let post = AS_DRAWN.raised(&part.body, circle(center, radius), [5.0, high - 5.0]);
            let made = part.body.union(&post).map(|body| Known {
                body,
                volume: part.volume + taken(off, radius, &kinks, |rho| high - top(rho)),
                curved: part.curved + TAU * radius * high,
            });
            tally.note(
                format!("rounded by {round}, a post of {radius} reaching {reached}"),
                made,
            );
        }
    }
    tally
}

#[test]
fn a_shaft_whose_round_is_as_large_as_its_flat_top_or_larger_is_drilled_and_joined_in_it() {
    let mut inside = Tally::default();
    for round in [1.5, 2.0, 2.5] {
        let part = shaft_rounded(AS_DRAWN, round);
        held(&part.body, part.volume, part.curved).expect("the shaft is the arithmetic's");
        let flat = RADIUS - round;
        for radius in [0.1, 0.3] {
            for share in [0.0, 0.5, 1.0] {
                let center = DVec2::from_angle(2.1) * (flat - 0.02 - radius) * share;
                for work in [Work::Through, Work::Blind, Work::Post] {
                    inside.note(
                        format!("rounded by {round}, {work:?} of {radius} at {center}"),
                        worked(&part, (AS_DRAWN, TALL), work, center, radius),
                    );
                }
            }
        }
        let reaches = [0.001, 0.05, 0.3].map(|past| flat + past);
        reaching(round, &[0.1, 0.3], &reaches).declined_or_built_right();
    }
    inside.all_built();
}

#[test]
fn a_hole_in_the_hollow_of_a_ring_is_built_and_one_that_reaches_its_inner_side_is_declined_or_built_right()
 {
    let [major, minor] = RING;
    let round = |rho: f64| 2.0 * (minor * minor - (rho - major).powi(2)).max(0.0).sqrt();
    let level = major - (minor * minor - 1.0).sqrt();
    let inner = major - minor;
    let radius = 0.5;
    let mut hollow = Tally::default();
    let mut reaching = Tally::default();
    for (what, part, most) in [
        ("the ring", ring(TAU), f64::INFINITY),
        ("a quarter of the ring", ring(FRAC_PI_2), f64::INFINITY),
        ("the ring cut level", tyre(), 2.0),
    ] {
        held(&part.body, part.volume, part.curved)
            .unwrap_or_else(|fault| panic!("{what}: {fault}"));
        for reached in [3.3, 3.45, 3.55, 3.7, 3.85, 4.1] {
            let off = reached - radius;
            let center = DVec2::from_angle(PI / 4.0) * off;
            let hole = AS_DRAWN.raised(&part.body, circle(center, radius), [-3.0, 6.0]);
            let made = part.body.difference(&hole).map(|body| Known {
                body,
                volume: part.volume
                    - taken(off, radius, &[inner, level], |rho| round(rho).min(most)),
                curved: part.curved + TAU * radius * 2.0 * minor,
            });
            let tally = if reached < inner {
                &mut hollow
            } else {
                &mut reaching
            };
            tally.note(format!("{what}, a hole reaching {reached}"), made);
        }
    }
    hollow.all_built();
    reaching.declined_or_built_right();
}
