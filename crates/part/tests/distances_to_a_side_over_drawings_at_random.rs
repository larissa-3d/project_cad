//! A distance to a side retyped over drawings at random, held to what it did
//! before #1439: what landed cleanly lands in the same places, nothing taken
//! is refused, and over the whole of them no more size nobody typed changes,
//! and no more turns, than did.
//!
//! Each drawing is a plate, a stepped outline or four free traits, flat or
//! leant, free or hung on the origin or a fixed point, a hole in it, often
//! something standing on its top, and one or two lengths typed. The distance
//! goes from the hole to a side, or from an end of the top to the bottom.
//!
//! - what went whole, square to the side, goes to the same places —
//!   `what_a_distance_to_a_side_landed_cleanly_lands_in_the_same_places`
//! - and so does what a distance between two points moved —
//!   `what_a_distance_between_two_points_landed_lands_in_the_same_places`
//! - the sizes changed, the traits turned and the values refused —
//!   `a_distance_to_a_side_drifts_no_more_than_it_did`

mod distances_to_a_side;

use distances_to_a_side::{
    LANDED, a_circle, a_fixed_point, a_trait, an_outline, blank, moved, sketch, to_the, typed,
};
use glam::DVec2;
use larissa_part::PartDocument;
use larissa_part::history::{Operation, PointRef};
use larissa_sketch::{
    CircleId, Constraint, DimensionTarget, EllipseId, LaidFrom, SegmentId, Sketch, Support,
};
use larissa_solid::soundness::Random;

/// What `main` did before #1439, a line a drawing: how the value is measured,
/// the seed, and which points went and by how much, `1,2:3.5:-4` where points 1
/// and 2 went by (3.5, -4). Of the first 600 seeds, all that a distance to a
/// side landed cleanly, what moved going by one and the same shift; and the
/// first 200 that a distance between two points landed. The last line holds the
/// seeds, of the first `DRAWN`, in which a distance to a side was refused.
const BEFORE: &str = include_str!("fixtures/distances_landed_before_1439.txt");
const DRAWN: u64 = 6000;
/// A nanometre. The sines of two machines differ by their last bit, and what the
/// solver lands by a ten thousandth of this: no digest of a landing holds from
/// one to the other. The shifts are written to a tenth of it.
const SAME_PLACE: f64 = 1e-6;
/// What the sizes nobody typed changed by over the same drawings, in shares of
/// each one's reach, and what their traits turned by, in radians.
const DRIFTED: [f64; 2] = [771.844, 464.742];
/// What another machine's last bits may add to it, and far more.
const ROUNDED: f64 = 1.001;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Measured {
    ToASide,
    BetweenPoints,
}

struct Drawing {
    document: PartDocument,
    target: DimensionTarget,
    /// The value as it is drawn, and the one it is given.
    values: [f64; 2],
    lengths: Vec<DimensionTarget>,
}

/// The ways a drawing may lean, their sine and cosine written out: a seed draws
/// the same on every machine.
const LEANS: [DVec2; 5] = [
    DVec2::new(1.0, 0.0),
    DVec2::new(1.0, 0.0),
    DVec2::new(0.8, 0.6),
    DVec2::new(0.96, -0.28),
    DVec2::new(0.8, -0.6),
];

/// The drawing of a seed, its value typed as it stands. None where a value
/// typed as it is drawn moves something already.
fn drawn(seed: u64, measured: Measured) -> Option<Drawing> {
    let mut random = Random::seeded(seed);
    let mut document = blank();
    let lean = *random.pick(&LEANS);
    let quarter = DVec2::from([0, 1].map(|_| if random.chance(0.5) { 1.0 } else { -1.0 }));
    let away = DVec2::new(random.between(8.0, 40.0), random.between(8.0, 40.0)) * quarter;
    let (at, corner) = match random.below(3) {
        0 => (away, PointRef::New(away)),
        1 => (DVec2::ZERO, PointRef::Existing(Sketch::ORIGIN)),
        _ => (away, PointRef::Existing(a_fixed_point(&mut document, away))),
    };
    let place = |x: f64, y: f64| at + lean.rotate(DVec2::new(x, y) * quarter);
    let (wide, high) = (random.between(30.0, 90.0), random.between(24.0, 60.0));
    let kind = random.below(5);
    // The corners past the first, those that are square, the top, and how far
    // along something may stand on it.
    let (corners, square, top, stand) = match kind {
        0..=2 => (
            vec![(wide, 0.0), (wide, high), (0.0, high)],
            vec![1, 2, 3],
            2,
            [0.12, 0.84],
        ),
        3 => (
            vec![
                (wide, 0.0),
                (wide, high * 0.5),
                (wide * 0.6, high * 0.5),
                (wide * 0.6, high),
                (0.0, high),
            ],
            vec![1, 2, 3, 4, 5],
            4,
            [0.0, 0.6],
        ),
        _ => (
            vec![(wide, 0.0), (wide * 0.85, high), (wide * 0.1, high * 0.9)],
            Vec::new(),
            2,
            [0.0; 2],
        ),
    };
    let new = |(x, y): (f64, f64)| PointRef::New(place(x, y));
    let corners: Vec<PointRef> = [corner]
        .into_iter()
        .chain(corners.into_iter().map(new))
        .collect();
    let sides = an_outline(&mut document, &corners, true, &square);
    let hole = place(
        wide * random.between(0.2, 0.45),
        high * random.between(0.2, 0.42),
    );
    let hole = a_circle(&mut document, hole, 2.0);
    if kind != 4 && random.chance(0.6) {
        let [from, to] = stand.map(|share| share * wide);
        let along = |share: f64| from + (to - from) * share;
        stand_on(&mut document, sides[top], &mut random, along, high, place);
    }
    let mut lengths = Vec::new();
    for (side, odds) in [(sides[0], 0.3), (sides[1], 0.15)] {
        if random.chance(odds) {
            let target = DimensionTarget::Length(side);
            let long = sketch(&document).segment_length(side);
            typed(&mut document, target, long)?;
            lengths.push(target);
        }
    }
    let line = |side: SegmentId| {
        let line = sketch(&document).segments()[side.0];
        [line.start, line.end]
    };
    let (point, side) = match random.below(3) {
        2 => (*random.pick(&line(sides[top])), sides[0]),
        _ => (hole, *random.pick(&sides)),
    };
    let target = match measured {
        Measured::ToASide => to_the(side, point),
        Measured::BetweenPoints => DimensionTarget::Distance {
            from: point,
            to: *random.pick(&line(side)),
        },
    };
    let factor = match random.chance(0.5) {
        true => random.between(0.4, 0.95),
        false => random.between(1.05, 1.7),
    };
    let stands = document.measured(0, target)?;
    let before = sketch(&document).clone();
    typed(&mut document, target, stands)?;
    (moved(&before, sketch(&document)) < 1e-6).then_some(Drawing {
        document,
        target,
        values: [stands, stands * factor],
        lengths,
    })
}

fn held_on(at: DVec2, side: SegmentId) -> PointRef {
    PointRef::Held {
        at,
        on: vec![Support::Segment(side)],
    }
}

/// A tab, a trait, a circle or an ellipse on the top, `along` it.
fn stand_on(
    document: &mut PartDocument,
    top: SegmentId,
    random: &mut Random,
    along: impl Fn(f64) -> f64,
    high: f64,
    place: impl Fn(f64, f64) -> DVec2,
) {
    let new = |x: f64, y: f64| PointRef::New(place(x, high + y));
    let foot = |x: f64| held_on(place(x, high), top);
    let middle = along(0.5);
    let touching = match random.below(4) {
        0 => {
            let rise = random.between(6.0, 20.0);
            let [left, right] = [along(0.3), along(0.7)];
            let tab = [foot(left), new(left, rise), new(right, rise), foot(right)];
            an_outline(document, &tab, false, &[1, 2]);
            return;
        }
        1 => {
            let leaning = middle + random.between(-8.0, 8.0);
            a_trait(document, foot(middle), new(leaning, 15.0));
            return;
        }
        2 => {
            let radius = random.between(3.0, 12.0);
            a_circle(document, place(middle, high + radius), radius);
            Constraint::Tangent {
                circle: CircleId(1),
                segment: top,
                at: None,
                from: LaidFrom::Curve,
            }
        }
        _ => {
            let (long, short) = (random.between(5.0, 12.0), random.between(3.0, 8.0));
            document.apply(Operation::AddEllipse {
                sketch: 0,
                center: new(middle, short),
                first: [new(middle - long, short), new(middle + long, short)],
                second: [new(middle, 0.0), new(middle, 2.0 * short)],
                construction: false,
                drawn: None,
            });
            Constraint::EllipseTangent {
                ellipse: EllipseId(0),
                segment: top,
                at: None,
                from: LaidFrom::Curve,
            }
        }
    };
    document.apply(Operation::Constrain {
        sketch: 0,
        constraint: touching,
    });
}

/// How much the sizes nobody typed changed, in shares of the drawing's reach,
/// and how much its traits turned, in radians.
fn drift(drawing: &Drawing, after: &Sketch) -> [f64; 2] {
    let before = sketch(&drawing.document);
    let reach = before
        .bounds()
        .map_or(1.0, |(low, high)| low.distance(high));
    let mut changed: f64 = (before.circles().iter().zip(after.circles()))
        .map(|(was, is)| (was.radius - is.radius).abs())
        .sum();
    let mut turned = 0.0;
    for (side, _) in before.live_segments() {
        let [was, is] = [before, after].map(|sketch| {
            let (start, end) = sketch.endpoints(side);
            end - start
        });
        if !drawing.lengths.contains(&DimensionTarget::Length(side)) {
            changed += (was.length() - is.length()).abs();
        }
        turned += was.angle_to(is).abs();
    }
    [changed / reach, turned]
}

fn retyped(drawing: &Drawing) -> Option<PartDocument> {
    let mut document = drawing.document.clone();
    (typed(&mut document, drawing.target, drawing.values[1]) == LANDED).then_some(document)
}

/// Where a line of `BEFORE` says the points of a drawing went, from where they
/// were drawn.
fn landed_before(drawing: &Drawing, shifts: &str) -> Vec<DVec2> {
    let mut places = sketch(&drawing.document).points().to_vec();
    for shift in shifts.split(' ') {
        let [points, x, y] = shift.split(':').collect::<Vec<_>>()[..] else {
            panic!("{shift} is points and how far they went");
        };
        let far = DVec2::from([x, y].map(|far| far.parse::<f64>().expect("a length")));
        for point in points.split(',') {
            places[point.parse::<usize>().expect("a point")] += far;
        }
    }
    places
}

/// The lines of `BEFORE` measured so whose drawing no longer lands there.
fn landed_otherwise(measured: Measured) -> (Vec<String>, usize) {
    let name = format!("{measured:?} ");
    let mut otherwise = Vec::new();
    let mut read = 0;
    for line in BEFORE.lines().filter_map(|line| line.strip_prefix(&name)) {
        read += 1;
        let (seed, shifts) = line.split_once(' ').expect("a seed, then shifts");
        let drawing = drawn(seed.parse().expect("a seed"), measured).expect("it was drawn");
        let Some(after) = retyped(&drawing) else {
            otherwise.push(format!("seed {seed}: refused"));
            continue;
        };
        let far = (sketch(&after).points().iter())
            .zip(landed_before(&drawing, shifts))
            .map(|(is, was)| is.distance(was))
            .fold(0.0, f64::max);
        if far > SAME_PLACE {
            otherwise.push(format!("seed {seed}: a point stands {far:.3e} off"));
        }
    }
    (otherwise, read)
}

#[test]
fn what_a_distance_to_a_side_landed_cleanly_lands_in_the_same_places() {
    let (otherwise, read) = landed_otherwise(Measured::ToASide);
    assert!(read > 300, "{read} drawings are held");
    assert!(otherwise.is_empty(), "of {read}:\n{}", otherwise.join("\n"));
}

#[test]
fn what_a_distance_between_two_points_landed_lands_in_the_same_places() {
    let (otherwise, read) = landed_otherwise(Measured::BetweenPoints);
    assert!(read == 200, "{read} drawings are held");
    assert!(otherwise.is_empty(), "of {read}:\n{}", otherwise.join("\n"));
}

#[test]
fn a_distance_to_a_side_drifts_no_more_than_it_did() {
    let mut drifted = [0.0; 2];
    let mut refused = Vec::new();
    for seed in 0..DRAWN {
        let Some(drawing) = drawn(seed, Measured::ToASide) else {
            continue;
        };
        match retyped(&drawing) {
            Some(after) => {
                let [changed, turned] = drift(&drawing, sketch(&after));
                drifted[0] += changed;
                drifted[1] += turned;
            }
            None => refused.push(seed),
        }
    }
    let refused_before: Vec<u64> = BEFORE
        .lines()
        .filter_map(|line| line.strip_prefix("Refused "))
        .flat_map(|seeds| seeds.split(' '))
        .map(|seed| seed.parse().expect("a seed"))
        .collect();
    assert!(!refused_before.is_empty(), "the seeds refused are read");
    refused.retain(|seed| !refused_before.contains(seed));
    assert!(refused.is_empty(), "taken before, refused: {refused:?}");
    assert!(
        drifted
            .iter()
            .zip(DRIFTED)
            .all(|(now, before)| *now <= before * ROUNDED),
        "sizes changed and traits turned by {drifted:?} for {DRIFTED:?}"
    );
}
