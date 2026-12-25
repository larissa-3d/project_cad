//! A place of a face some share of the way across a strip of it and up a
//! chord of it, for whoever cannot trust the middle. The middle itself, which
//! every other question asks for, stands where it did before there were shares,
//! to the last bit: a boolean tells a piece from another by it (#1346).

use super::crossing::{heights, stretches};
use super::*;
use crate::profile::Run;
use crate::soundness::Random;

const SHARES: [[f64; 2]; 4] = [[0.29, 0.37], [0.71, 0.61], [0.37, 0.77], [0.61, 0.23]];

fn placed(body: &Body, face: FaceId, shares: [f64; 2]) -> Option<DVec2> {
    body.point_inside_at(face, shares)
        .expect("a raised face is traced")
}

fn middle(body: &Body, face: FaceId) -> DVec2 {
    let at = body.point_inside(face).expect("a raised face is traced");
    at.expect("a face has an inside")
}

fn flat_facing_up(body: &Body) -> FaceId {
    body.face_ids()
        .find(|&face| {
            let Surface::Plane(plane) = body.surface(body.face(face).surface) else {
                return false;
            };
            !body.face(face).flipped && plane.normal.z > 0.5
        })
        .expect("a raised profile has a top")
}

fn slackened(body: Body, slack: f64) -> Body {
    let scale = body.scale.slackened(slack);
    Body { scale, ..body }
}

/// The middle of every chord of a face that stands at the middle of a strip of
/// it, each the half of a sum.
fn halves_of_sums(body: &Body, face: FaceId) -> Vec<DVec2> {
    let loops = body.closed_traces(face).expect("a raised face is traced");
    let periodic = body.unrolled_at(face).periodic();
    let mut abscissae: Vec<f64> = (loops.iter().flatten())
        .flat_map(|trace| stretches(trace, false))
        .flat_map(|stretch| [stretch.start(), stretch.end()])
        .map(|x| if periodic { x.rem_euclid(TAU) } else { x })
        .collect();
    abscissae.sort_by(f64::total_cmp);
    abscissae.dedup();
    let within = abscissae.windows(2).map(|ends| (ends[0] + ends[1]) / 2.0);
    let over_the_seam = (abscissae.first().zip(abscissae.last()))
        .filter(|_| periodic)
        .map(|(first, last)| (last + first + TAU) / 2.0);
    within
        .chain(over_the_seam)
        .flat_map(|x| {
            let chords = heights(&loops, x, periodic);
            let middles = chords.as_chunks::<2>().0.iter();
            let middles = middles.map(|[low, high]| DVec2::new(x, (low + high) / 2.0));
            middles.collect::<Vec<DVec2>>()
        })
        .collect()
}

/// A rectangle and a part of a disc, raised, of sizes no decimal writes short.
fn a_sheet_and_a_sector(random: &mut Random) -> [Body; 2] {
    let [x, y, wide, deep, radius, start, turn, foot, height] = [
        [-30.0, 30.0],
        [-30.0, 30.0],
        [0.1, 30.0],
        [0.1, 30.0],
        [0.1, 30.0],
        [0.0, TAU],
        [0.5, 3.0],
        [-30.0, 30.0],
        [0.1, 30.0],
    ]
    .map(|[low, high]| random.between(low, high));
    let low = DVec2::new(x, y);
    let sheet = Contour::rectangle(low, low + DVec2::new(wide, deep));
    let [from, to] = [start, start + turn].map(|angle| DVec2::from_angle(angle) * radius);
    let round = Run::Round {
        center: DVec2::ZERO,
        turn,
    };
    let sector = Contour {
        corners: vec![DVec2::ZERO, from, to],
        runs: vec![Run::Straight, round, Run::Straight],
    };
    let frame = Frame {
        origin: DVec3::Z * foot,
        ..ground()
    };
    [sheet, sector].map(|outline| {
        Body::raised(&outline, &[], frame, DVec3::Z * height).expect("a profile raises")
    })
}

#[test]
fn the_middle_of_a_face_is_the_half_of_a_sum_to_the_last_bit() {
    let mut random = Random::seeded(1346);
    let mut bodies: Vec<Body> = (0..200)
        .flat_map(|_| a_sheet_and_a_sector(&mut random))
        .collect();
    bodies.extend(raised_bodies());
    bodies.extend([0.0, 3.0, -PI].map(band_cut_open));
    let bits = |at: DVec2| at.to_array().map(f64::to_bits);
    let [mut met, mut over_the_seam] = [0, 0];
    let mut moved = Vec::new();
    for (body, face) in (bodies.iter()).flat_map(|body| body.face_ids().map(move |id| (body, id))) {
        let halves = halves_of_sums(body, face);
        let mut stood = halves[0];
        for &half in &halves {
            if clearance(body, face, half) > clearance(body, face, stood) {
                stood = half;
            }
        }
        met += 1;
        let round = body.unrolled_at(face).periodic();
        over_the_seam += usize::from(round && Some(&stood) == halves.last());
        let at = middle(body, face);
        if bits(at) != bits(stood) {
            moved.push(format!("{at:?} for {stood:?}, round {round}"));
        }
        let shared = placed(body, face, [0.5; 2]).expect("a face has an inside");
        if !halves.iter().any(|&half| bits(half) == bits(shared)) {
            moved.push(format!("{shared:?} at a half each, round {round}"));
        }
    }
    assert!(over_the_seam > 0, "no wall met across the seam");
    assert!(
        moved.is_empty(),
        "{} places moved, two asked of each of {met} faces ({over_the_seam} across the seam):\n{}",
        moved.len(),
        moved.join("\n")
    );
}

#[test]
fn the_shares_are_those_of_the_way_across_a_face_and_up_it() {
    let sheet = Contour::rectangle(DVec2::new(-20.0, -10.0), DVec2::new(20.0, 10.0));
    let sheet = Body::raised(&sheet, &[], ground(), DVec3::Z * 10.0).expect("a sheet raises");
    let top = flat_facing_up(&sheet);
    let corners: Vec<DVec2> = (sheet.traces(top).expect("the top is traced").iter())
        .flatten()
        .map(Trace::start)
        .collect();
    let low = corners.iter().copied().reduce(DVec2::min).expect("corners");
    let high = corners.iter().copied().reduce(DVec2::max).expect("corners");
    assert_eq!(placed(&sheet, top, [0.5; 2]), Some(middle(&sheet, top)));
    for [across, up] in SHARES {
        let expected = low + (high - low) * DVec2::new(across, up);
        let found = placed(&sheet, top, [across, up]).expect("the top has an inside");
        assert!(close(found, expected), "{found} against {expected}");
    }

    let slot = Body::raised(&slot(), &[], ground(), DVec3::Z * 10.0).expect("a slot raises");
    for wall in walls_of(&slot) {
        let Surface::Cylinder(cylinder) = *slot.surface(slot.face(wall).surface) else {
            unreachable!()
        };
        let side = cylinder.origin.x.signum();
        let starts = if side > 0.0 { -PI / 2.0 } else { PI / 2.0 };
        for [across, up] in SHARES {
            let found = placed(&slot, wall, [across, up]).expect("a wall has an inside");
            let out = DVec2::from_angle(starts + PI * across) * 5.0;
            let expected = DVec3::new(10.0 * side + out.x, out.y, 10.0 * up);
            let found = cylinder.point(found);
            assert!(
                found.distance(expected) <= 1e-9,
                "{found} against {expected}"
            );
        }
    }
}

#[test]
fn every_share_of_the_way_is_a_place_inside_the_face_and_away_from_its_middle() {
    let mut bodies = raised_bodies();
    bodies.extend([0.0, 3.0, -PI].map(band_cut_open));
    for body in bodies {
        for face in body.face_ids() {
            for shares in SHARES {
                let at = placed(&body, face, shares).expect("a face has an inside");
                assert_located(&body, face, &[(at, Location::Inside)]);
                assert!(!close(at, middle(&body, face)), "{shares:?} of {face:?}");
            }
        }
    }
}

#[test]
fn a_strip_narrower_than_the_tolerance_down_the_middle_of_a_face_is_passed_over() {
    let hair = 1e-3;
    let kite = Contour::straight(vec![
        DVec2::new(-20.0, 0.0),
        DVec2::new(0.0, -20.0),
        DVec2::new(20.0, 0.0),
        DVec2::new(hair, 20.0),
    ]);
    let kite = Body::raised(&kite, &[], ground(), DVec3::Z * 10.0).expect("a kite raises");
    let top = flat_facing_up(&kite);
    let stands = |body: &Body, at: DVec2| body.surface(body.face(top).surface).point(at).x;
    assert!((0.0..=hair).contains(&stands(&kite, middle(&kite, top))));
    for (slack, across) in [(0.5 * hair, true), (2.0 * hair, false)] {
        let kite = slackened(kite.clone(), slack);
        for shares in SHARES {
            let at = placed(&kite, top, shares).expect("the kite has an inside");
            let x = stands(&kite, at);
            assert_eq!((0.0..=hair).contains(&x), across, "{x}, given {slack}");
        }
        let still = stands(&kite, middle(&kite, top));
        assert!((0.0..=hair).contains(&still), "the middle moved to {still}");
    }
}

#[test]
fn a_face_narrower_than_the_tolerance_all_along_has_no_such_place_its_wall_measured_round() {
    let thin = Contour::rectangle(DVec2::ZERO, DVec2::new(0.1, 40.0));
    let thin = Body::raised(&thin, &[], ground(), DVec3::Z * 10.0).expect("a sheet raises");
    let radius = 0.1;
    let post = Contour {
        corners: vec![DVec2::ZERO, DVec2::X * radius, DVec2::Y * radius],
        runs: vec![
            Run::Straight,
            Run::Round {
                center: DVec2::ZERO,
                turn: PI / 2.0,
            },
            Run::Straight,
        ],
    };
    let post = Body::raised(&post, &[], ground(), DVec3::Z * 10.0).expect("a post raises");
    let wall = walls_of(&post)[0];
    let narrow = [(&thin, flat_facing_up(&thin), 0.1), (&post, wall, 0.157)];
    for (body, face, width) in narrow {
        for (slack, found) in [(0.9 * width, true), (1.1 * width, false)] {
            let body = slackened(body.clone(), slack);
            for shares in SHARES {
                assert_eq!(
                    placed(&body, face, shares).is_some(),
                    found,
                    "{face:?}, {width} wide, given {slack}"
                );
            }
        }
    }
}
