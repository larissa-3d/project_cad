//! A part read from a STEP file has each of its faces looked at: whether matter
//! stands behind it, or the file wrote it facing into the solid. The answer is
//! the same wherever the part stands, and where something else of the part
//! touches the face at the very point it is looked at from.
//!
//! Closes #1346.
//! - FTC-06 is asked at a hundred random turns, 20,000 inches away: it opens
//!   exact each time with the volume it has where NIST wrote it, or the refusal
//!   names what is really wrong — nothing is wrong of it, and it opens at every
//!   one of them —
//!   `the_bracket_nist_published_as_ftc_06_opens_exact_at_a_hundred_turns_20_000_inches_away`
//! - The same is asked of a plate 1 mm thick — square, bored, and bored with
//!   round corners —
//!   `a_plate_a_millimetre_thick_opens_exact_at_a_hundred_turns_20_000_inches_away`,
//!   and further still, the one with round corners as far as its volume reads
//!   above nought at each of these turns —
//!   `a_plate_a_millimetre_thick_opens_at_a_hundred_turns_200_000_inches_away_and_with_round_corners_100_000`
//! - What must not break: A face really written facing into its solid is still
//!   refused, near the origin and far from it —
//!   `a_face_of_ftc_06_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it`,
//!   `a_face_of_a_plate_a_millimetre_thick_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it`,
//!   and a whole shell facing in by its first face, as before —
//!   `a_part_whose_every_face_is_reversed_is_refused_by_its_first_face`
//! - found in review: a body enclosing no matter is refused, whatever its faces
//!   were told —
//!   `no_part_opens_at_a_volume_of_nought_or_less_however_far_away_it_stands`
//! - found in review: a right wall is not refused for its own far side, two
//!   ten-millionths behind it —
//!   `a_block_and_a_fin_two_ten_millionths_across_read_back_as_they_were_built`
//! - found in review: nor for an angle round it a rounding far from the origin
//!   throws off, the wall being as thin as that rounding —
//!   `a_slit_a_few_millionths_across_opens_at_a_hundred_turns_far_from_the_origin`,
//!   which asks what is read and not what is drawn: so far away the slit is drawn
//!   crossing itself, as it was before;
//!   an elliptic wall of ordinary proportions turned over is still refused —
//!   `an_elliptic_wall_of_ordinary_proportions_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it`
//! - found in review: nor for one place of it alone, from which the two sides of
//!   a wall so thin are miscounted, where others of its places read it right —
//!   `a_part_slit_less_than_a_millionth_across_opens_however_it_is_turned_about_the_origin`
//!
//! Closes #1350.
//! - The plate and the shaft above are written to STEP and read back at their
//!   volume, exact, closed and uncrossed — a plate with a round pocket, and a
//!   hollow ball touching the pocket's floor at its middle, and a shaft with a
//!   hollow ball touching its end at its middle —
//!   `a_plate_and_a_shaft_whose_flat_a_hollow_ball_touches_at_its_middle_read_back_as_they_were_built`;
//!   the other ways a flat is touched there —
//!   `a_flat_touched_at_its_middle_by_a_ball_a_cone_or_a_ring_reads_back_as_it_was_built`;
//!   one of them where the part stands far away —
//!   `a_shaft_whose_end_is_touched_at_its_middle_opens_20_000_inches_away`;
//!   and a line touched along through the middle of a face, which a file writes
//!   as two edges —
//!   `a_part_touching_itself_along_a_line_written_as_two_edges_opens_as_it_was_built`
//! - The same files with the touched face turned over are refused by that face —
//!   `a_touched_face_turned_over_is_refused_by_its_own_number`
//! - What must not break: A face really written facing into its solid is still
//!   refused, on these parts too — the touched ones by the test above, the
//!   hollow ball that touches them by
//!   `the_hollow_ball_that_touches_a_flat_turned_over_is_refused_by_its_own_number`,
//!   and one that touches nothing by
//!   `a_hollow_ball_clear_of_every_face_turned_over_is_refused_by_its_own_number`.
//!   The round nose of a hole is the one that is not: turned over, it is the
//!   other part of the same ball, and the file describes another solid, whole —
//!   `the_round_nose_of_a_hole_turned_over_opens_as_the_other_solid_its_file_describes`
//! - found in review: where that ball, or that ring, has several faces on the
//!   part, the other part of it lies on top of them and the solid runs through
//!   itself: one of them turned over is refused, whichever is named —
//!   `a_face_of_a_ball_or_a_ring_that_has_several_on_the_part_turned_over_is_refused`,
//!   `either_face_of_a_ball_let_into_both_sides_of_a_slot_turned_over_is_refused`,
//!   far from the origin too —
//!   `a_plate_with_a_ball_out_of_both_sides_one_face_of_it_turned_over_never_opens_20_000_inches_away`,
//!   and so are all of them at once —
//!   `every_face_of_a_ball_or_a_ring_turned_over_at_once_is_refused`;
//!   the same parts as they were built still open —
//!   `a_part_with_several_faces_of_one_ball_or_ring_opens_as_it_was_built_near_the_origin_and_far_from_it`,
//!   so does one whose faces another merely touches at a point —
//!   `a_part_whose_round_hollows_touch_each_other_or_a_flat_at_a_point_reads_back_as_it_was_built`,
//!   and so does one whose two balls, or two rings, stand closer than the kernel
//!   tells apart so far away, neither side lying on the other —
//!   `a_round_gap_or_dome_a_ten_thousandth_across_opens_near_the_origin_and_far_from_it`,
//!   which asks far away what is read and not what is drawn: the two sides are
//!   drawn there crossing each other
//! - found in review: nor does the file have to write that ball about one axis
//!   for every face of it: one turned over is refused where their axes lean
//!   from each other too, near and far —
//!   `a_face_of_a_ball_with_several_turned_over_is_refused_whichever_axis_its_ball_is_written_about`,
//!   and the part so written still opens as it was built, as does a ball in two
//!   halves —
//!   `a_part_whose_faces_of_one_ball_are_written_about_axes_that_lean_opens_near_the_origin_and_far_from_it`
//!
//! A body far from the origin does not hold its volume to the last digits, and
//! the volume under a round wall drifts there more than that under a flat: that
//! is #1353. Until it is answered a volume read 20,000 inches away is held to a
//! hundred-thousandth, that of the plate with round corners to a hundredth, and
//! none is asked further away. A part some of whose faces are pieces of a cone
//! may even read there a volume below nought, and so may the plate with round
//! corners ten times as far. No part is opened with such a volume; once #1353 is
//! answered none will read one. What is held of these parts is that each file
//! opens at a volume above nought or is refused, which is true before and after.

mod step_reader;

use std::f64::consts::{PI, TAU};
use std::thread;

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{Random, closed, uncrossed};
use larissa_solid::step::{self, Unread};
use larissa_solid::{Body, Declined, Loop};
use step_reader::half_balls::{
    HALF_BALL, bored_out_of_the_half_ball, half_ball_cut, half_ball_turned,
    half_ball_turned_about_z, level_rod,
};
use step_reader::hand_written::half_a_ball;
use step_reader::held::{
    alone, encloses, faces, instance_of, instances, is_sound, the_last_of, told,
};
use step_reader::rewritten::{face_on, line_of, named_by, rewritten, turned_over};
use step_reader::thin_features::{cuboid, post, raised};
use step_reader::turned_features::{ball, ring, turned_about};
use step_reader::{carried, fixtures, turned, way};

/// How far away the parts are carried, in inches.
const FAR: f64 = 20_000.0;

/// Three of the turns FTC-06 was refused at, `FAR` away.
const REFUSED_AT: [u64; 3] = [3, 9, 18];

/// A plate 40 by 40 and 20 thick, and a shaft of radius 10 as high, both about
/// the Z axis.
const PLATE: f64 = 40.0 * 40.0 * 20.0;
const SHAFT: f64 = 2000.0 * PI;

/// What a pocket of radius 3 takes out of the plate, 5 deep.
const POCKET: f64 = 45.0 * PI;

/// A file, and what the body read from it is to be.
struct Part {
    what: &'static str,
    text: String,
    /// An inch, in the unit of the file.
    inch: f64,
    faces: usize,
    volume: f64,
    /// The share of its volume it may be off by `FAR` away.
    within: f64,
}

/// The file our export writes of a body, in millimetres.
fn part(what: &'static str, built: &Body, volume: f64) -> Part {
    encloses(&format!("{what}, as built"), built, volume);
    Part {
        what,
        text: written(what, built),
        inch: 25.4,
        faces: faces(what, built),
        volume,
        within: 1e-5,
    }
}

fn written(what: &str, body: &Body) -> String {
    let written = step::of(body, 1.0);
    written.unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"))
}

fn ftc_06() -> Part {
    let name = "nist_ftc_06_asme1_rd.stp";
    let kept = fixtures::OPEN.iter().find(|fixture| fixture.name == name);
    let kept = kept.unwrap_or_else(|| panic!("no fixture is named {name}"));
    Part {
        what: name,
        text: kept.text.to_owned(),
        inch: 1.0,
        faces: kept.counts[0],
        volume: kept.volume,
        within: 1e-5,
    }
}

/// A turn, and the way a part so turned is carried.
fn place(seed: u64) -> (DQuat, DVec3) {
    let mut random = Random::seeded(seed);
    let turn = DQuat::from_axis_angle(way(&mut random), random.between(0.0, TAU));
    (turn, way(&mut random))
}

impl Part {
    fn moved(&self, seed: u64, inches: f64) -> String {
        let (turn, aside) = place(seed);
        carried(&turned(&self.text, turn), aside * inches * self.inch)
    }

    /// The part read from `text`, or what is wrong of it before it is drawn,
    /// its volume asked `within` a share of it or not at all.
    fn read_of(&self, text: &str, within: Option<f64>) -> Result<Body, String> {
        let read = step::read(text, 1.0);
        let Ok([body]) = read.as_deref() else {
            return Err(told(&read));
        };
        let faces = faces(self.what, body);
        let off = (body.volume() / self.volume - 1.0).abs();
        if !body.is_exact() {
            Err("not exact".to_owned())
        } else if faces != self.faces {
            Err(format!("{faces} faces, not {}", self.faces))
        } else if !within.is_none_or(|within| off <= within) {
            Err(format!("{off:.1e} of its volume off"))
        } else {
            Ok(body.clone())
        }
    }

    /// What is wrong of the part read from `text`, if anything, as `read_of`
    /// asks its volume.
    fn wrong_of(&self, text: &str, within: Option<f64>) -> Option<String> {
        let triangles = match self.read_of(text, within) {
            Ok(body) => body.triangles(),
            Err(wrong) => return Some(wrong),
        };
        if let Err(open) = closed(&triangles) {
            Some(format!("drawn open, {open:?}"))
        } else {
            uncrossed(&triangles)
                .err()
                .map(|crossed| format!("drawn crossed, {crossed:?}"))
        }
    }

    fn opens_at_a_hundred_turns(&self, inches: f64, within: Option<f64>) {
        let seeds: Vec<u64> = (0..100).collect();
        let wrong = wrong_at(&seeds, |seed| {
            self.wrong_of(&self.moved(seed, inches), within)
        });
        assert!(
            wrong.is_empty(),
            "{}, {inches} inches away, at {} of {} turns:\n{}",
            self.what,
            wrong.len(),
            seeds.len(),
            wrong.join("\n")
        );
    }

    /// What each of `faces` turned over is answered by, where the file wrote the
    /// part and `FAR` away, when that is not the face's own number.
    fn faces_turned_over_unnamed(&self, faces: &[usize]) -> Vec<String> {
        let near = (faces.iter())
            .filter_map(|&face| not_refused_by(&self.text, face))
            .map(|said| format!("{} where it was written, {said}", self.what));
        let mut unnamed: Vec<String> = near.collect();
        let far = wrong_at(&REFUSED_AT, |seed| {
            let moved = self.moved(seed, FAR);
            let said = faces
                .iter()
                .filter_map(|&face| not_refused_by(&moved, face));
            let said: Vec<String> = said.collect();
            (!said.is_empty()).then(|| said.join("; "))
        });
        unnamed.extend((far.iter()).map(|said| format!("{} {FAR} inches away, {said}", self.what)));
        unnamed
    }
}

/// What is wrong at each turn, the turns shared out among the machine's threads.
fn wrong_at(seeds: &[u64], asked: impl Fn(u64) -> Option<String> + Sync) -> Vec<String> {
    let threads = thread::available_parallelism().map_or(1, |threads| threads.get());
    let ask = |seeds: &[u64]| -> Vec<String> {
        (seeds.iter())
            .filter_map(|&seed| asked(seed).map(|said| format!("turn {seed}: {said}")))
            .collect()
    };
    thread::scope(|scope| {
        let shares: Vec<_> = (seeds.chunks(seeds.len().div_ceil(threads)))
            .map(|share| scope.spawn(|| ask(share)))
            .collect();
        (shares.into_iter())
            .flat_map(|share| share.join().expect("no turn panics"))
            .collect()
    })
}

/// What the file is answered by with `face` turned over, when that is not the
/// face's own number.
fn not_refused_by(text: &str, face: usize) -> Option<String> {
    let answered = step::read(&turned_over(text, face), 1.0);
    let named = matches!(answered, Err(Unread::FaceInsideOut { face: named }) if named == face);
    (!named).then(|| format!("#{face} turned over: {}", told(&answered)))
}

/// The three plates 40 by 30 and one millimetre thick: square, bored, and bored
/// with corners rounded at 5.
fn plates_a_millimetre_thick() -> [Part; 3] {
    let (wide, long) = (DVec2::X * 40.0, DVec2::Y * 30.0);
    let square = || Contour::rectangle(DVec2::ZERO, wide + long);
    let bore = |x, y| Contour::circle(DVec2::new(x, y), 3.0);
    let bored_out = 9.0 * PI;
    [
        part(
            "a plate 1 mm thick",
            &a_millimetre_up(square(), vec![]),
            1200.0,
        ),
        part(
            "a plate 1 mm thick, bored",
            &a_millimetre_up(square(), vec![bore(20.0, 15.0)]),
            1200.0 - bored_out,
        ),
        Part {
            within: 1e-2,
            ..part(
                "a plate 1 mm thick with round corners, bored",
                &a_millimetre_up(with_round_corners(wide + long, 5.0), vec![bore(12.0, 11.0)]),
                1200.0 - (4.0 - PI) * 25.0 - bored_out,
            )
        },
    ]
}

fn a_millimetre_up(outline: Contour, holes: Vec<Contour>) -> Body {
    let profile = Profile {
        exact: Some((outline, holes)),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let ground = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Y,
    };
    Body::default()
        .tool_raised(&profile, ground, DVec3::Z)
        .expect("the exact kernel raises a plate")
}

fn with_round_corners(size: DVec2, radius: f64) -> Contour {
    let (x, y) = (DVec2::X * radius, DVec2::Y * radius);
    let (right, back) = (DVec2::X * size.x, DVec2::Y * size.y);
    let round = |center| Run::Round {
        center,
        turn: TAU / 4.0,
    };
    Contour {
        corners: vec![
            x,
            right - x,
            right + y,
            size - y,
            size - x,
            back + x,
            back - y,
            y,
        ],
        runs: vec![
            Run::Straight,
            round(right - x + y),
            Run::Straight,
            round(size - x - y),
            Run::Straight,
            round(back + x - y),
            Run::Straight,
            round(x + y),
        ],
    }
}

/// A part with a flat face something hollow touches from below, and how high
/// the flats so touched stand.
struct Touched {
    part: Part,
    heights: &'static [f64],
}

fn hollowed(
    what: &'static str,
    from: &Body,
    hollows: &[Body],
    volume: f64,
    heights: &'static [f64],
) -> Touched {
    let built = hollows.iter().fold(from.clone(), |body, hollow| {
        let left = body.difference(hollow);
        left.unwrap_or_else(|declined| panic!("{what}: not built, {declined:?}"))
    });
    Touched {
        part: part(what, &built, volume),
        heights,
    }
}

fn plate() -> Body {
    cuboid([-20.0, -20.0, 0.0], [20.0, 20.0, 20.0])
}

fn pocket() -> Body {
    post([0.0; 2], 3.0, 15.0, 21.0)
}

fn shaft() -> Body {
    post([0.0; 2], 10.0, 0.0, 20.0)
}

fn ball_at(height: f64, radius: f64) -> Body {
    ball(DVec3::Z * height, radius)
}

/// The two parts of #1350.
fn a_plate_and_a_shaft_a_ball_touches() -> [Touched; 2] {
    [
        hollowed(
            "a plate with a pocket, a hollow ball touching its floor",
            &plate(),
            &[pocket(), ball_at(13.0, 2.0)],
            PLATE - POCKET - 32.0 / 3.0 * PI,
            &[15.0],
        ),
        hollowed(
            "a shaft, a hollow ball touching its end",
            &shaft(),
            &[ball_at(17.0, 3.0)],
            SHAFT - 36.0 * PI,
            &[20.0],
        ),
    ]
}

/// A hole of radius 2 up through the plate, its round nose touching the floor
/// of the pocket.
fn a_round_nosed_hole() -> Touched {
    hollowed(
        "a plate with a pocket, a round-nosed hole touching its floor",
        &plate(),
        &[
            pocket(),
            ball_at(13.0, 2.0),
            post([0.0; 2], 2.0, -1.0, 13.0),
        ],
        PLATE - POCKET - 52.0 * PI - 16.0 / 3.0 * PI,
        &[15.0],
    )
}

fn other_flats_touched_at_their_middle() -> [Touched; 6] {
    let corners = [
        DVec2::new(0.0, 10.0),
        DVec2::new(4.0, 10.0),
        DVec2::new(0.0, 20.0),
    ];
    let upright = Frame {
        origin: DVec3::ZERO,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let pointed = Contour {
        corners: corners.to_vec(),
        runs: vec![Run::Straight; 3],
    };
    let pointed = turned_about(upright, pointed, &corners);
    [
        hollowed(
            "a plate with a pocket, a hollow ball a millionth under its floor",
            &plate(),
            &[pocket(), ball_at(13.0 - 1e-6, 2.0)],
            PLATE - POCKET - 32.0 / 3.0 * PI,
            &[15.0],
        ),
        hollowed(
            "a square plate, a hollow ball touching its top",
            &plate(),
            &[ball_at(17.0, 3.0)],
            PLATE - 36.0 * PI,
            &[20.0],
        ),
        hollowed(
            "a shaft, a hollow ball touching both its ends",
            &post([0.0; 2], 12.0, 0.0, 20.0),
            &[ball_at(10.0, 10.0)],
            2880.0 * PI - 4000.0 / 3.0 * PI,
            &[0.0, 20.0],
        ),
        hollowed(
            "a shaft, a hollow cone whose tip touches its end",
            &shaft(),
            &[pointed],
            SHAFT - 160.0 / 3.0 * PI,
            &[20.0],
        ),
        a_round_nosed_hole(),
        hollowed(
            "a tube, a hollow ring touching its end half way across",
            &post([0.0; 2], 12.0, 0.0, 20.0),
            &[
                post([0.0; 2], 4.0, -1.0, 21.0),
                ring(DVec3::Z * 18.0, 8.0, 2.0),
            ],
            2560.0 * PI - 64.0 * PI * PI,
            &[20.0],
        ),
    ]
}

/// The one level flat face of a file standing at `height`.
fn level_face_at(text: &str, height: f64) -> usize {
    let faces: Vec<usize> = (instances(text, "ADVANCED_FACE").into_iter())
        .filter(|&face| {
            let surface = surface_of(text, face);
            if !line_of(text, surface).contains("=PLANE(") {
                return false;
            }
            let [point, normal, _] = named_by(text, named_by(text, surface)[0])[..] else {
                panic!("#{surface} is placed by a point and two directions");
            };
            line_of(text, point).ends_with(&format!(",{height:?}));"))
                && line_of(text, normal).ends_with("1.0));")
        })
        .collect();
    assert_eq!(faces.len(), 1, "the level faces at {height}: {faces:?}");
    faces[0]
}

/// The file with the edge four faces meet along written as two of the same
/// line, the two flats either side of it sharing one with nothing else, and the
/// wall that touches them the other.
fn with_its_touching_line_as_two_edges(text: &str) -> String {
    let uses = |edge: usize| -> Vec<usize> {
        let along = format!("=ORIENTED_EDGE('',*,*,#{edge},");
        (text.lines())
            .filter(|line| line.contains(&along))
            .map(instance_of)
            .collect()
    };
    let shared: Vec<(usize, Vec<usize>)> = (instances(text, "EDGE_CURVE").into_iter())
        .map(|edge| (edge, uses(edge)))
        .filter(|(_, uses)| uses.len() == 4)
        .collect();
    let [(edge, uses)] = &shared[..] else {
        panic!("one edge is run along by four faces: {shared:?}");
    };
    let line = line_of(text, *edge);
    let twin = 1 + the_last_of(text);
    let twinned = line.replacen(&format!("#{edge}="), &format!("#{twin}="), 1);
    let text = text.replacen(line, &format!("{line}\n{twinned}"), 1);
    (uses[..2].iter()).fold(text, |text, &oriented| {
        rewritten(&text, oriented, &format!("#{edge},"), &format!("#{twin},"))
    })
}

/// The file with every face of it, and every loop of each, run the other way.
fn reversed(text: &str) -> String {
    (instances(text, "ADVANCED_FACE").into_iter())
        .flat_map(|face| {
            let mut named = named_by(text, face);
            named.pop();
            named.push(face);
            named
        })
        .fold(text.to_owned(), |text, number| turned_over(&text, number))
}

fn each_reads_back(parts: &[Touched]) {
    let refused: Vec<String> = (parts.iter())
        .map(|Touched { part, .. }| (part.what, step::read(&part.text, 1.0)))
        .filter(|(_, read)| read.is_err())
        .map(|(what, read)| format!("{what}: {}", told(&read)))
        .collect();
    assert!(
        refused.is_empty(),
        "{} of {} parts not read back:\n{}",
        refused.len(),
        parts.len(),
        refused.join("\n")
    );
    for Touched { part, .. } in parts {
        let read = alone(part.what, &part.text);
        is_sound(part.what, &read, part.faces, part.volume);
    }
}

fn built(what: &str, body: Result<Body, Declined>) -> Body {
    body.unwrap_or_else(|declined| panic!("{what}: not built, {declined:?}"))
}

/// A block with the wide half and the wide quarter of a blunt countersink let
/// into its side and into its corner, and a quarter of a blunt cone.
fn parts_with_a_piece_of_a_cone() -> [Part; 3] {
    let blunt = |[x, y]: [f64; 2], [low, high]: [f64; 2], [narrow, wide]: [f64; 2]| {
        let corners = [[0.0, low], [narrow, low], [wide, high], [0.0, high]].map(DVec2::from);
        let upright = Frame {
            origin: DVec3::new(x, y, 0.0),
            u: DVec3::X,
            v: DVec3::Z,
        };
        let outline = Contour {
            corners: corners.to_vec(),
            runs: vec![Run::Straight; 4],
        };
        turned_about(upright, outline, &corners)
    };
    let block = || cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 8.0]);
    let sink = 52.0 / 3.0 * PI;
    let countersunk = |what, at, taken| {
        let left = block().difference(&blunt(at, [4.0, 8.0], [1.0, 3.0]));
        part(what, &built(what, left), 800.0 - taken)
    };
    let what = "a quarter of a blunt cone";
    let quarter = [
        cuboid([-9.0, -9.0, -1.0], [9.0, 0.0, 9.0]),
        cuboid([-9.0, -9.0, -1.0], [0.0, 9.0, 9.0]),
    ]
    .iter()
    .fold(blunt([0.0; 2], [0.0, 6.0], [5.0, 3.0]), |left, away| {
        built(what, left.difference(away))
    });
    [
        countersunk(
            "a block with half a countersink in its side",
            [5.0, 0.0],
            sink / 2.0,
        ),
        countersunk(
            "a block with a quarter of a countersink in its corner",
            [5.0, 5.0],
            sink / 4.0,
        ),
        part(what, &quarter, 24.5 * PI),
    ]
}

/// What is raised upright of an ellipse, its two half axes along X and Y.
fn oval(center: [f64; 2], [major, minor]: [f64; 2], [low, high]: [f64; 2]) -> Body {
    let center = DVec2::from(center);
    let first = DVec2::X * major;
    let outline = Contour {
        corners: vec![center + first],
        runs: vec![Run::Oval {
            center,
            first,
            second: minor,
            turn: TAU,
        }],
    };
    let ground = Frame {
        origin: DVec3::Z * low,
        u: DVec3::X,
        v: DVec3::Y,
    };
    raised(outline, ground, high - low)
}

/// The fin is one face all the way round, no edge between its two sides.
fn blocks_with_a_fin() -> [Touched; 2] {
    let with_a_fin = |what, block: Body, fin: &Body, volume| Touched {
        part: part(what, &built(what, block.union(fin)), volume),
        heights: &[],
    };
    let half_axes = [5.0, 1e-7];
    let across = 5e-7 * PI;
    [
        with_a_fin(
            "a block and a fin beside it",
            cuboid([5.0, 13.5, 7.0], [25.0, 30.0, 19.5]),
            &oval([5.0, 1.0], half_axes, [14.0, 25.5]),
            4125.0 + 11.5 * across,
        ),
        with_a_fin(
            "a block and a fin standing on it",
            cuboid([0.0; 3], [20.0, 20.0, 10.0]),
            &oval([10.0; 2], half_axes, [9.0, 15.0]),
            4000.0 + 5.0 * across,
        ),
    ]
}

/// A part slit by an ellipse, and the turns it is asked at.
fn parts_with_a_slit() -> [(Part, Vec<u64>); 4] {
    let through = [-1.0, 16.0];
    let slit = |what, from: Body, half_axes: [f64; 2], center, run, volume| {
        hollowed(what, &from, &[oval(center, half_axes, run)], volume, &[]).part
    };
    let square = || cuboid([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0]);
    let what = "a block and half a ball standing on it, slit through";
    let bossed = built(what, square().union(&ball(DVec3::new(5.0, 5.0, 10.0), 3.0)));
    [
        (
            slit(
                "a block slit half way down",
                square(),
                [3.0, 1e-7],
                [0.0; 2],
                [5.0, 16.0],
                4000.0 - 1.5e-6 * PI,
            ),
            (0..100).collect(),
        ),
        (
            slit(
                "a shaft slit through",
                post([0.0; 2], 10.0, 0.0, 15.0),
                [3.0, 1.5e-7],
                [0.0; 2],
                through,
                1500.0 * PI - 6.75e-6 * PI,
            ),
            (0..100).collect(),
        ),
        (
            slit(
                "a long block slit through",
                cuboid([-15.0, -10.0, 0.0], [15.0, 10.0, 15.0]),
                [5.0, 4e-8],
                [0.0; 2],
                through,
                9000.0 - 3e-6 * PI,
            ),
            vec![1, 4, 8, 26, 33, 36, 37, 39, 57, 62, 74, 88, 95],
        ),
        (
            slit(
                what,
                bossed,
                [3.0, 1e-7],
                [0.0, -3.0],
                through,
                4000.0 + 18.0 * PI - 3e-6 * PI,
            ),
            vec![56, 89],
        ),
    ]
}

/// What stands out of one side of a flat `out` from the middle of a ball of
/// radius 5.
fn cap(out: f64) -> f64 {
    let high = 5.0 - out;
    PI * high * high * (15.0 - high) / 3.0
}

/// Parts a ball or a ring stands out of on two sides at least, in as many faces
/// of it.
fn parts_with_several_faces_of_one_ball_or_ring() -> [Part; 7] {
    let joined = |what, body: Body, round: &Body, volume| {
        part(what, &built(what, body.union(round)), volume)
    };
    let middle = || ball(DVec3::ZERO, 5.0);
    let half_a_tube_out = 4.0 * PI / 3.0 - 3.0_f64.sqrt();
    let groove = post([0.0; 2], 9.0, -1.0, 1.0).difference(&post([0.0; 2], 2.0, -2.0, 2.0));
    let slot = |low, high| cuboid([-6.0, -11.0, low], [11.0, 11.0, high]);
    let shelf = "a block with a slot either side of a shelf";
    let slotted = [slot(3.0, 5.0), slot(-5.0, -3.0)]
        .iter()
        .fold(cuboid([-10.0; 3], [10.0; 3]), |left, slot| {
            built(shelf, left.difference(slot))
        });
    [
        joined(
            "a plate, a ball out of both its sides",
            cuboid([-10.0, -10.0, -3.0], [10.0, 10.0, 3.0]),
            &middle(),
            2400.0 + 2.0 * cap(3.0),
        ),
        joined(
            "a shaft, a ball out of both its ends",
            post([0.0; 2], 6.0, -3.0, 3.0),
            &middle(),
            216.0 * PI + 2.0 * cap(3.0),
        ),
        joined(
            "a plate, a ball out of both its sides, further out of one",
            cuboid([-10.0, -10.0, -4.0], [10.0, 10.0, 1.0]),
            &middle(),
            2000.0 + cap(4.0) + cap(1.0),
        ),
        joined(
            "a plate, a ring out of both its sides",
            cuboid([-10.0, -10.0, -1.0], [10.0, 10.0, 1.0]),
            &ring(DVec3::ZERO, 6.0, 2.0),
            800.0 + 2.0 * TAU * 6.0 * half_a_tube_out,
        ),
        joined(
            "a shaft, a ball out of both its ends and all round it",
            post([0.0; 2], 4.0, -4.0, 4.0),
            &middle(),
            128.0 * PI + 2.0 * cap(4.0) + 36.0 * PI,
        ),
        hollowed(
            "a ball split by a slab but for a pin through its middle",
            &middle(),
            &[built("a slab about a pin", groove)],
            2.0 * cap(1.0) + 8.0 * PI,
            &[],
        )
        .part,
        joined(
            "a shelf, a ball out of both its sides touching a flat over each",
            slotted,
            &middle(),
            6720.0 + 2.0 * cap(3.0),
        ),
    ]
}

/// A block with a slot across it, and one ball let into its floor and its ceiling.
fn a_slot_a_ball_is_let_into_both_sides_of() -> Part {
    let block = cuboid([-10.0; 3], [10.0; 3]);
    let slot = cuboid([-6.0, -11.0, -3.0], [11.0, 11.0, 3.0]);
    let what = "a block with a slot, a ball let into its floor and its ceiling";
    let volume = 6080.0 - 2.0 * cap(3.0);
    hollowed(what, &block, &[slot, ball(DVec3::ZERO, 5.0)], volume, &[]).part
}

/// Parts with a gap or a wall a ten-thousandth of a millimetre across between
/// two balls of one middle, or two rings of one.
fn parts_with_two_balls_or_rings_a_hair_apart() -> [Part; 3] {
    let inner = 5.0 - 1e-4;
    let shell = |what, outer: Body, inner: &Body| built(what, outer.difference(inner));
    let gap = |what, shell: Body, bridge: &Body, volume| {
        let gap = built(what, shell.difference(bridge));
        hollowed(what, &cuboid([-10.0; 3], [10.0; 3]), &[gap], volume, &[]).part
    };
    let below = cuboid([-10.0; 3], [10.0, 10.0, 0.0]);
    let on_a_pin = "a block, a round gap about a ball on a pin";
    let on_a_quarter = "a block, a round gap about a ring held by a quarter of it";
    let domed = "a block with a dome, a hollow ball under it";
    let ball_in = |radius: f64| 4.0 / 3.0 * PI * radius.powi(3);
    // A pin of radius 1 leaves out of a ball the cap it stands in, down to where
    // it meets the ball.
    let off_the_pin = |radius: f64| {
        let met = (radius * radius - 1.0).sqrt();
        ball_in(radius) - TAU / 3.0 * (radius.powi(3) - met.powi(3))
    };
    let ring_in = |tube: f64| 2.0 * PI * PI * 6.0 * tube * tube;
    [
        gap(
            on_a_pin,
            shell(on_a_pin, ball(DVec3::ZERO, 5.0), &ball(DVec3::ZERO, inner)),
            &post([0.0; 2], 1.0, -20.0, 0.0),
            8000.0 - (off_the_pin(5.0) - off_the_pin(inner)),
        ),
        gap(
            on_a_quarter,
            shell(
                on_a_quarter,
                ring(DVec3::ZERO, 6.0, 2.0),
                &ring(DVec3::ZERO, 6.0, 2.0 - 1e-4),
            ),
            &cuboid([-20.0; 3], [0.0, 0.0, 20.0]),
            8000.0 - 0.75 * (ring_in(2.0) - ring_in(2.0 - 1e-4)),
        ),
        hollowed(
            domed,
            &built(domed, below.union(&ball(DVec3::ZERO, 5.0))),
            &[ball(DVec3::ZERO, inner)],
            4000.0 + ball_in(5.0) / 2.0 - ball_in(inner),
            &[],
        )
        .part,
    ]
}

/// The faces of a file on a ball or a ring.
fn round_faces(text: &str) -> Vec<usize> {
    (instances(text, "ADVANCED_FACE").into_iter())
        .filter(|&face| {
            let surface = line_of(text, surface_of(text, face));
            ["=SPHERICAL_SURFACE(", "=TOROIDAL_SURFACE("]
                .iter()
                .any(|keyword| surface.contains(keyword))
        })
        .collect()
}

/// The surface a face of the file lies on.
fn surface_of(text: &str, face: usize) -> usize {
    *named_by(text, face).last().expect("it names its surface")
}

/// The file with the ball numbered `ball` placed about `axis`, on the centre it
/// had.
fn about(text: &str, ball: usize, axis: DVec3) -> String {
    let placed = named_by(text, ball)[0];
    let center = named_by(text, placed)[0];
    let (axis, across) = (axis.normalize(), axis.normalize().any_orthonormal_vector());
    let first = 1 + the_last_of(text);
    let direction = |number, way: DVec3| {
        let [x, y, z] = way.to_array();
        format!("#{number}=DIRECTION('',({x:?},{y:?},{z:?}));").replace('e', "E")
    };
    let line = line_of(text, ball);
    let anew = [
        direction(first, axis),
        direction(first + 1, across),
        format!(
            "#{}=AXIS2_PLACEMENT_3D('',#{center},#{first},#{});",
            first + 2,
            first + 1
        ),
        line.replacen(&format!("#{placed},"), &format!("#{},", first + 2), 1),
    ];
    text.replacen(line, &anew.join("\n"), 1)
}

/// The ways the axis of one ball is written leaning from that of the other.
const LEANING: [[f64; 3]; 4] = [
    [1.0, 2.0, 3.0],
    [1.0, 0.0, 0.0],
    [3.0, -1.0, -2.0],
    [0.01, 0.0, 1.0],
];

/// The plate with a ball out of both sides and the shaft with one all round it,
/// the axis of one face's ball leaning, each in turn, or of two, each its own
/// way.
fn parts_with_the_axes_of_one_ball_leaning() -> Vec<Part> {
    let [plate, _, _, _, shaft, ..] = parts_with_several_faces_of_one_ball_or_ring();
    let lean = |text: &str, ball, axis: [f64; 3]| about(text, ball, DVec3::from(axis));
    [
        (
            plate,
            "a plate, a ball out of both its sides written about leaning axes",
        ),
        (
            shaft,
            "a shaft, a ball out of it all round written about leaning axes",
        ),
    ]
    .into_iter()
    .flat_map(|(part, what)| {
        let balls: Vec<usize> = (round_faces(&part.text).into_iter())
            .map(|face| surface_of(&part.text, face))
            .collect();
        assert_ne!(balls[0], balls[1], "{what}: two faces written on one ball");
        let two = lean(
            &lean(&part.text, balls[0], LEANING[0]),
            balls[1],
            LEANING[2],
        );
        (LEANING.iter())
            .flat_map(|&axis| (balls.iter()).map(move |&ball| (ball, axis)))
            .map(|(ball, axis)| lean(&part.text, ball, axis))
            .chain([two])
            .map(|text| Part { text, what, ..part })
            .collect::<Vec<Part>>()
    })
    .collect()
}

/// A ball in two halves that meet along one rim, the axis of the second leaning:
/// it reads as one face.
fn balls_in_two_halves_whose_axes_lean() -> Vec<Part> {
    let half = half_a_ball(DVec3::Z);
    let ball = instances(&half, "SPHERICAL_SURFACE")[0];
    let flat = face_on(&half, "PLANE");
    let second = 1 + the_last_of(&half);
    let line = line_of(&half, ball);
    let twin = line.replacen(&format!("#{ball}="), &format!("#{second}="), 1);
    let twinned = half.replacen(line, &format!("{line}\n{twin}"), 1);
    let plane = surface_of(&half, flat);
    let whole = rewritten(
        &twinned,
        flat,
        &format!("#{plane},"),
        &format!("#{second},"),
    );
    (LEANING.iter())
        .map(|&axis| Part {
            what: "a ball in two halves, the axis of one leaning",
            text: about(&whole, second, DVec3::from(axis)),
            inch: 25.4,
            faces: 1,
            volume: 2.0 * HALF_BALL,
            within: 1e-5,
        })
        .collect()
}

/// What the file is answered by, when that is not that a face of it, whichever
/// it is, faces in.
fn not_inside_out(text: &str) -> Option<String> {
    let answered = step::read(text, 1.0);
    (!matches!(answered, Err(Unread::FaceInsideOut { .. }))).then(|| told(&answered))
}

fn round_faces_turned_over_that_open(part: &Part) -> Vec<String> {
    let faces = round_faces(&part.text);
    assert!(faces.len() > 1, "{}: one round face alone", part.what);
    (faces.into_iter())
        .filter_map(|face| {
            let said = not_inside_out(&turned_over(&part.text, face))?;
            Some(format!("{}, #{face} turned over: {said}", part.what))
        })
        .collect()
}

/// Parts two hollows of which touch each other, or a hollow of which touches a
/// flat, at a point no other matter stands round.
fn parts_round_faces_touch_in() -> [Touched; 5] {
    let block = |low, high| cuboid([-10.0, -10.0, low], [10.0, 10.0, high]);
    [
        hollowed(
            "a block, two hollow balls touching each other",
            &block(0.0, 14.0),
            &[ball_at(4.0, 3.0), ball_at(10.0, 3.0)],
            5600.0 - 72.0 * PI,
            &[],
        ),
        hollowed(
            "a block, two hollow balls of two sizes touching each other",
            &block(0.0, 14.0),
            &[ball_at(4.0, 3.0), ball_at(9.0, 2.0)],
            5600.0 - 36.0 * PI - 32.0 / 3.0 * PI,
            &[],
        ),
        hollowed(
            "a plate, a dimple in each side, the two touching",
            &block(-3.0, 3.0),
            &[ball_at(5.0, 5.0), ball_at(-5.0, 5.0)],
            2400.0 - 2.0 * cap(2.0),
            &[],
        ),
        hollowed(
            "a plate, a dimple as deep as it is thick",
            &block(0.0, 3.0),
            &[ball_at(5.0, 5.0)],
            1200.0 - cap(2.0),
            &[0.0],
        ),
        hollowed(
            "a block, a hollow ball touching a dimple",
            &block(-9.0, 3.0),
            &[ball_at(5.0, 5.0), ball_at(-3.0, 3.0)],
            4800.0 - cap(2.0) - 36.0 * PI,
            &[],
        ),
    ]
}

#[test]
fn the_bracket_nist_published_as_ftc_06_opens_exact_at_a_hundred_turns_20_000_inches_away() {
    let bracket = ftc_06();

    bracket.opens_at_a_hundred_turns(FAR, Some(bracket.within));
}

#[test]
fn a_plate_a_millimetre_thick_opens_exact_at_a_hundred_turns_20_000_inches_away() {
    for plate in plates_a_millimetre_thick() {
        plate.opens_at_a_hundred_turns(FAR, Some(plate.within));
    }
}

#[test]
fn a_plate_a_millimetre_thick_opens_at_a_hundred_turns_200_000_inches_away_and_with_round_corners_100_000()
 {
    let [square, bored, rounded] = plates_a_millimetre_thick();
    square.opens_at_a_hundred_turns(10.0 * FAR, None);
    bored.opens_at_a_hundred_turns(10.0 * FAR, None);
    rounded.opens_at_a_hundred_turns(5.0 * FAR, None);
}

#[test]
fn a_face_of_ftc_06_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it() {
    let bracket = ftc_06();
    let faces = ["PLANE", "CYLINDRICAL_SURFACE", "CONICAL_SURFACE"]
        .map(|keyword| face_on(&bracket.text, keyword));

    let unnamed = bracket.faces_turned_over_unnamed(&faces);

    assert!(unnamed.is_empty(), "{}", unnamed.join("\n"));
}

#[test]
fn a_face_of_a_plate_a_millimetre_thick_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it()
 {
    let [.., plate] = plates_a_millimetre_thick();
    let faces = instances(&plate.text, "ADVANCED_FACE");

    let unnamed = plate.faces_turned_over_unnamed(&faces);

    assert!(unnamed.is_empty(), "{}", unnamed.join("\n"));
}

#[test]
fn a_part_whose_every_face_is_reversed_is_refused_by_its_first_face() {
    let touched = a_plate_and_a_shaft_a_ball_touches().map(|touched| touched.part);

    for part in plates_a_millimetre_thick().iter().chain(&touched) {
        let first = instances(&part.text, "ADVANCED_FACE")[0];
        let answered = step::read(&reversed(&part.text), 1.0);
        assert!(
            matches!(answered, Err(Unread::FaceInsideOut { face }) if face == first),
            "{}, its first face #{first}: {}",
            part.what,
            told(&answered)
        );
    }
}

#[test]
fn no_part_opens_at_a_volume_of_nought_or_less_however_far_away_it_stands() {
    let seeds: Vec<u64> = (0..300).collect();
    let [.., rounded] = plates_a_millimetre_thick();
    let parts = (parts_with_a_piece_of_a_cone()
        .into_iter()
        .map(|part| (part, FAR)))
    .chain([(rounded, 10.0 * FAR)]);

    let empty: Vec<String> = parts
        .flat_map(|(part, inches)| {
            let what = part.what;
            is_sound(what, &alone(what, &part.text), part.faces, part.volume);
            let opened = wrong_at(&seeds, |seed| {
                let read = step::read(&part.moved(seed, inches), 1.0).ok()?;
                let volume = (read.iter().map(Body::volume)).find(|&volume| volume <= 0.0)?;
                Some(format!("opened at {volume:.1} mm³, not {:.1}", part.volume))
            });
            (opened.into_iter())
                .map(|said| format!("{what}, {inches} inches away, {said}"))
                .collect::<Vec<String>>()
        })
        .collect();

    assert!(
        empty.is_empty(),
        "{} parts of no matter opened:\n{}",
        empty.len(),
        empty.join("\n")
    );
}

#[test]
fn a_block_and_a_fin_two_ten_millionths_across_read_back_as_they_were_built() {
    each_reads_back(&blocks_with_a_fin());
}

#[test]
fn a_slit_a_few_millionths_across_opens_at_a_hundred_turns_far_from_the_origin() {
    let slit = |what, from: Body, volume, inches: f64, slit: Body| {
        let Touched { part, .. } = hollowed(what, &from, &[slit], volume, &[]);
        let wrong = wrong_at(&(0..100).collect::<Vec<u64>>(), |seed| {
            (part.read_of(&part.moved(seed, inches), Some(part.within))).err()
        });
        (wrong.into_iter())
            .map(|said| format!("{what}, {inches} inches away, {said}"))
            .collect::<Vec<String>>()
    };

    let wrong = [
        slit(
            "a shaft slit 5 deep",
            post([0.0; 2], 10.5, 0.0, 18.0),
            1984.5 * PI - 5e-7 * PI,
            FAR,
            oval([-5.0, 3.5], [1.0, 1e-7], [-1.0, 5.0]),
        ),
        slit(
            "a block slit a thousandth deep",
            cuboid([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0]),
            4000.0 - 1.1e-8 * PI,
            FAR / 10.0,
            oval([0.0; 2], [5.5, 2e-6], [-1.0, 1e-3]),
        ),
    ]
    .concat();

    assert!(
        wrong.is_empty(),
        "{} of 200 turns wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_part_slit_less_than_a_millionth_across_opens_however_it_is_turned_about_the_origin() {
    let wrong: Vec<String> = (parts_with_a_slit().iter())
        .flat_map(|(part, turns)| {
            let wrong = wrong_at(turns, |seed| {
                part.wrong_of(&part.moved(seed, 0.0), Some(1e-9))
            });
            (wrong.into_iter())
                .map(|said| format!("{}, {said}", part.what))
                .collect::<Vec<String>>()
        })
        .collect();

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_elliptic_wall_of_ordinary_proportions_turned_over_is_refused_by_its_own_number_near_the_origin_and_far_from_it()
 {
    let half_axes = [3.5, 1.5];
    let what = "a block and an oval post standing on it";
    let post_on_a_block = cuboid([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0]).union(&oval(
        [0.0; 2],
        half_axes,
        [9.0, 15.0],
    ));
    let parts = [
        part(what, &built(what, post_on_a_block), 4000.0 + 26.25 * PI),
        hollowed(
            "a shaft with an oval pocket",
            &post([0.0; 2], 10.5, 0.0, 18.0),
            &[oval([-5.0, 3.5], half_axes, [-1.0, 5.0])],
            1984.5 * PI - 26.25 * PI,
            &[],
        )
        .part,
    ];

    let unnamed: Vec<String> = (parts.iter())
        .flat_map(|part| {
            let wall = face_on(&part.text, "SURFACE_OF_LINEAR_EXTRUSION");
            part.faces_turned_over_unnamed(&[wall])
        })
        .collect();

    assert!(unnamed.is_empty(), "{}", unnamed.join("\n"));
}

#[test]
fn a_plate_and_a_shaft_whose_flat_a_hollow_ball_touches_at_its_middle_read_back_as_they_were_built()
{
    each_reads_back(&a_plate_and_a_shaft_a_ball_touches());
}

#[test]
fn a_flat_touched_at_its_middle_by_a_ball_a_cone_or_a_ring_reads_back_as_it_was_built() {
    each_reads_back(&other_flats_touched_at_their_middle());
}

#[test]
fn a_shaft_whose_end_is_touched_at_its_middle_opens_20_000_inches_away() {
    let [_, Touched { part: shaft, .. }] = a_plate_and_a_shaft_a_ball_touches();

    shaft.opens_at_a_hundred_turns(FAR, Some(shaft.within));
}

#[test]
fn a_part_touching_itself_along_a_line_written_as_two_edges_opens_as_it_was_built() {
    let slab = cuboid([0.0; 3], [20.0, 16.0, 10.0]);
    let bored = |what, half: Body, at| {
        let volume = HALF_BALL - bored_out_of_the_half_ball(at);
        hollowed(what, &half, &[level_rod(at, 1.0, -8.0, 8.0)], volume, &[]).part
    };
    let parts = [
        hollowed(
            "a slab bored through along its floor",
            &slab,
            &[level_rod([8.0, 2.0], 2.0, -1.0, 21.0)],
            3200.0 - 80.0 * PI,
            &[],
        )
        .part,
        bored(
            "half a ball bored through its axis",
            half_ball_turned(),
            [1.0, 0.0],
        ),
        bored(
            "half a ball bored over its axis",
            half_ball_turned(),
            [1.0, 1.0],
        ),
        bored(
            "half a ball bored half way up",
            half_ball_turned(),
            [1.0, 2.5],
        ),
        bored(
            "half a ball cut from a ball, bored half way up",
            half_ball_cut(),
            [1.0, 2.5],
        ),
        bored(
            "half a ball turned about its flat, bored half way up",
            half_ball_turned_about_z(),
            [1.0, 2.5],
        ),
    ];

    let wrong: Vec<String> = (parts.into_iter())
        .filter_map(|part| {
            let text = with_its_touching_line_as_two_edges(&part.text);
            let with_its_flats_read_as_one = Part {
                faces: part.faces - 1,
                ..part
            };
            let said = with_its_flats_read_as_one.wrong_of(&text, Some(1e-9))?;
            Some(format!("{}: {said}", part.what))
        })
        .collect();

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_touched_face_turned_over_is_refused_by_its_own_number() {
    let unnamed: Vec<String> = (a_plate_and_a_shaft_a_ball_touches().iter())
        .chain(&other_flats_touched_at_their_middle())
        .flat_map(|Touched { part, heights }| {
            let faces: Vec<usize> = (heights.iter())
                .map(|&height| level_face_at(&part.text, height))
                .collect();
            part.faces_turned_over_unnamed(&faces)
        })
        .collect();

    assert!(unnamed.is_empty(), "{}", unnamed.join("\n"));
}

#[test]
fn the_hollow_ball_that_touches_a_flat_turned_over_is_refused_by_its_own_number() {
    let unnamed: Vec<String> = (a_plate_and_a_shaft_a_ball_touches().iter())
        .flat_map(|Touched { part, .. }| {
            let hollow = face_on(&part.text, "SPHERICAL_SURFACE");
            part.faces_turned_over_unnamed(&[hollow])
        })
        .collect();

    assert!(unnamed.is_empty(), "{}", unnamed.join("\n"));
}

#[test]
fn a_hollow_ball_clear_of_every_face_turned_over_is_refused_by_its_own_number() {
    let aside = ball(DVec3::new(0.5, 0.0, 13.0), 2.0);
    let Touched { part, .. } = hollowed(
        "a plate with a pocket, a hollow ball beside the middle of its floor",
        &plate(),
        &[pocket(), aside],
        PLATE - POCKET - 32.0 / 3.0 * PI,
        &[],
    );
    let hollow = face_on(&part.text, "SPHERICAL_SURFACE");

    assert_eq!(not_refused_by(&part.text, hollow), None);
}

#[test]
fn the_round_nose_of_a_hole_turned_over_opens_as_the_other_solid_its_file_describes() {
    let Touched { part, .. } = a_round_nosed_hole();
    let nose = face_on(&part.text, "SPHERICAL_SURFACE");

    let read = alone(part.what, &turned_over(&part.text, nose));

    let the_hole_ending_in_a_bulge = PLATE - POCKET - 52.0 * PI + 16.0 / 3.0 * PI;
    is_sound(part.what, &read, part.faces, the_hole_ending_in_a_bulge);
}

#[test]
fn a_face_of_a_ball_or_a_ring_that_has_several_on_the_part_turned_over_is_refused() {
    let opened: Vec<String> = (parts_with_several_faces_of_one_ball_or_ring().iter())
        .flat_map(round_faces_turned_over_that_open)
        .collect();

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn either_face_of_a_ball_let_into_both_sides_of_a_slot_turned_over_is_refused() {
    let opened = round_faces_turned_over_that_open(&a_slot_a_ball_is_let_into_both_sides_of());

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn every_face_of_a_ball_or_a_ring_turned_over_at_once_is_refused() {
    let slot = a_slot_a_ball_is_let_into_both_sides_of();

    let opened: Vec<String> = (parts_with_several_faces_of_one_ball_or_ring().iter())
        .chain([&slot])
        .filter_map(|part| {
            let turned = (round_faces(&part.text).into_iter())
                .fold(part.text.clone(), |text, face| turned_over(&text, face));
            Some(format!("{}: {}", part.what, not_inside_out(&turned)?))
        })
        .collect();

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn a_plate_with_a_ball_out_of_both_sides_one_face_of_it_turned_over_never_opens_20_000_inches_away()
{
    let [plate, ..] = parts_with_several_faces_of_one_ball_or_ring();
    let faces = round_faces(&plate.text);

    let opened = wrong_at(&(0..12).collect::<Vec<u64>>(), |seed| {
        let moved = plate.moved(seed, FAR);
        let opened: Vec<String> = (faces.iter())
            .map(|&face| (face, step::read(&turned_over(&moved, face), 1.0)))
            .filter(|(_, answered)| answered.is_ok())
            .map(|(face, answered)| format!("#{face} turned over: {}", told(&answered)))
            .collect();
        (!opened.is_empty()).then(|| opened.join("; "))
    });

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn a_part_with_several_faces_of_one_ball_or_ring_opens_as_it_was_built_near_the_origin_and_far_from_it()
 {
    let slot = a_slot_a_ball_is_let_into_both_sides_of();
    for part in (parts_with_several_faces_of_one_ball_or_ring().iter()).chain([&slot]) {
        is_sound(
            part.what,
            &alone(part.what, &part.text),
            part.faces,
            part.volume,
        );

        let wrong = wrong_at(&(0..12).collect::<Vec<u64>>(), |seed| {
            part.wrong_of(&part.moved(seed, FAR), Some(part.within))
        });
        assert!(
            wrong.is_empty(),
            "{}, {FAR} inches away:\n{}",
            part.what,
            wrong.join("\n")
        );
    }
}

#[test]
fn a_part_whose_round_hollows_touch_each_other_or_a_flat_at_a_point_reads_back_as_it_was_built() {
    each_reads_back(&parts_round_faces_touch_in());
}

#[test]
fn a_round_gap_or_dome_a_ten_thousandth_across_opens_near_the_origin_and_far_from_it() {
    let wrong: Vec<String> = (parts_with_two_balls_or_rings_a_hair_apart().iter())
        .flat_map(|part| {
            is_sound(
                part.what,
                &alone(part.what, &part.text),
                part.faces,
                part.volume,
            );
            let wrong = wrong_at(&(0..12).collect::<Vec<u64>>(), |seed| {
                (part.read_of(&part.moved(seed, FAR), Some(part.within))).err()
            });
            (wrong.into_iter())
                .map(|said| format!("{}, {FAR} inches away, {said}", part.what))
                .collect::<Vec<String>>()
        })
        .collect();

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_face_of_a_ball_with_several_turned_over_is_refused_whichever_axis_its_ball_is_written_about() {
    let opened: Vec<String> = (parts_with_the_axes_of_one_ball_leaning().iter())
        .zip(1..)
        .flat_map(|(part, rank)| {
            let near = (round_faces_turned_over_that_open(part).into_iter())
                .map(move |said| format!("lean {rank}: {said}"));
            let far = wrong_at(&REFUSED_AT, |seed| {
                let moved = part.moved(seed, FAR);
                let opened: Vec<String> = (round_faces(&moved).into_iter())
                    .map(|face| (face, step::read(&turned_over(&moved, face), 1.0)))
                    .filter(|(_, answered)| answered.is_ok())
                    .map(|(face, answered)| format!("#{face} turned over: {}", told(&answered)))
                    .collect();
                (!opened.is_empty()).then(|| opened.join("; "))
            });
            let far = (far.into_iter())
                .map(move |said| format!("lean {rank}, {FAR} inches away, {said}"));
            near.chain(far).collect::<Vec<String>>()
        })
        .collect();

    assert!(opened.is_empty(), "{}", opened.join("\n"));
}

#[test]
fn a_part_whose_faces_of_one_ball_are_written_about_axes_that_lean_opens_near_the_origin_and_far_from_it()
 {
    let wrong: Vec<String> = (parts_with_the_axes_of_one_ball_leaning().iter())
        .chain(&balls_in_two_halves_whose_axes_lean())
        .zip(1..)
        .flat_map(|(part, rank)| {
            let near = part.wrong_of(&part.text, Some(1e-9));
            let far = wrong_at(&(0..12).collect::<Vec<u64>>(), |seed| {
                part.wrong_of(&part.moved(seed, FAR), Some(part.within))
            });
            let far = (far.into_iter()).map(|said| format!("{FAR} inches away, {said}"));
            (near.into_iter().chain(far))
                .map(|said| format!("{rank}, {}: {said}", part.what))
                .collect::<Vec<String>>()
        })
        .collect();

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
