//! Two forms the AP242 files of NIST's test parts CTC-04 and CTC-05 are
//! written in, held on small solids written by hand: a unit whose size is told
//! by the plain `MEASURE_WITH_UNIT`, and a B-spline run along the rim two
//! round faces touch along, a curve no crossing of the two gives.
//!
//! CTC-05 names its inch in lower case, which the reader never minded; what
//! it stopped on is the conversion, `#13404=MEASURE_WITH_UNIT(...)` where the
//! files read until then say `LENGTH_MEASURE_WITH_UNIT`. In CTC-04 the edge
//! `#8527` is the quarter circle a cylinder of radius 5 and a ring of radii 8
//! and 5 touch along, its edge `#13938` part of the rim between a wall and the
//! ball that domes it, and both are cubic B-splines of the file's own.
//!
//! The solids of `step_reader/hand_written.rs` write such rims as CTC-04
//! writes `#8527`: four spans, knots counting the length, and numbers to ten
//! decimals. They are read here under the uncertainty CTC-04 declares, 0.005.
//!
//! The parts themselves are test parts of the NIST MBE PMI Validation and
//! Conformance Testing Project, courtesy of the National Institute of
//! Standards and Technology. NIST states that they can be used without any
//! restrictions, and asks to be credited for them, which this paragraph is.
//! None is kept here: the last test reads the whole set from the folder
//! `LARISSA_NIST_STEP` names, and holds of it what #1208 asks and no more.
//!
//! ```text
//! LARISSA_NIST_STEP=<folder> cargo test -p larissa_solid --test \
//!     the_forms_nist_s_ctc_04_and_ctc_05_are_written_in_read_from_step -- --ignored --nocapture
//! ```
//!
//! Closes #1208.
//! - a `CONVERSION_BASED_UNIT` is read from its conversion factor and its
//!   dimensions, never from the case of its name: an inch told by the plain
//!   measure reads at its size however it is named, a degree told so too, and
//!   a plain measure of another quantity than the unit's is still declined by
//!   the unit —
//!   `a_length_unit_told_by_the_plain_measure_reads_at_its_size_whatever_the_case_of_its_name`,
//!   `an_angle_unit_told_by_the_plain_measure_reads_at_its_size`,
//!   `a_unit_told_by_a_plain_measure_of_another_quantity_is_declined_by_its_number`
//! - the edge `#8527` is read onto its faces' own curve: a slab whose round
//!   turns a corner reads exact, laid square or turned as the edge `#8551` is,
//!   and is bored; a pin domed by a ball its wall touches reads exact
//!   whichever way the ball's axis points, and is bored through its rim —
//!   `a_slab_whose_round_turns_a_corner_reads_exact_its_shared_quarter_written_as_a_b_spline`,
//!   `the_slab_read_off_its_b_splines_is_bored`,
//!   `a_domed_pin_reads_exact_its_rim_written_as_b_splines`,
//!   `a_domed_pin_whose_ball_shares_its_axis_reads_exact_its_rim_written_as_b_splines`,
//!   `the_domed_pin_read_off_its_b_splines_is_bored_through_its_rim`
//! - if those faces meet along no curve the edge follows, it is declined under
//!   the name of what is missing —
//!   `a_b_spline_straying_off_the_rim_two_faces_touch_along_is_declined_by_its_number`,
//!   `a_b_spline_between_a_wall_and_a_ball_too_narrow_to_touch_it_is_declined_by_its_number`,
//!   `a_b_spline_between_a_wall_and_a_ball_touching_it_at_one_point_is_declined_by_its_number`
//! - CTC-05 AP242 gets past the reader's units, and is declined by its face
//!   `#1404`, on a B-spline surface; CTC-04 AP242 gets past the edge `#8527`,
//!   and opens as one solid, at the faces OpenCascade reads in its solid, its
//!   volume held in
//!   `a_part_of_analytic_faces_a_commercial_cad_program_wrote_opens_exact.rs` —
//!   `nist_s_ctc_04_and_ctc_05_get_past_the_forms_they_are_written_in`

use std::f64::consts::{FRAC_PI_2, PI};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use glam::{DQuat, DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::Unread;
use larissa_solid::{Body, Loop, step};
use step_reader::hand_written::{self, Arc};

mod step_reader;

fn read_solid(text: &str) -> Result<Body, Unread> {
    step::read(text, 1.0).map(|mut bodies| {
        assert_eq!(bodies.len(), 1, "a file of one solid is read as several");
        bodies.remove(0)
    })
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

fn area(body: &Body) -> f64 {
    body.triangles()
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum()
}

/// `body` is one exact solid of `volume`, within the kernel's tolerance times
/// its area, all a surface moved by the tolerance can change.
fn encloses(body: &Body, what: &str, volume: f64) {
    assert!(body.is_exact(), "{what} is held on the flats, not exact");
    let triangles = body.triangles();
    assert!(closed(&triangles).is_ok(), "{what} is drawn open");
    assert!(
        uncrossed(&triangles).is_ok(),
        "{what} is drawn through itself"
    );
    let (low, high) = body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    let allowed = Scale::HAIR * Scale::of(reach).eps() * area(body);
    assert!(
        (body.volume() - volume).abs() <= allowed,
        "{what} encloses {} mm³, {volume} mm³ drawn — {} apart, {allowed} allowed",
        body.volume(),
        (body.volume() - volume).abs()
    );
}

fn spans(body: &Body, what: &str, low: DVec3, high: DVec3) {
    let reach = low.abs().max(high.abs()).max_element();
    let tolerance = Scale::HAIR * Scale::of(reach).eps();
    let (lowest, highest) = body.bounds().expect("the body holds matter");
    assert!(
        (lowest - low).abs().max_element() <= tolerance
            && (highest - high).abs().max_element() <= tolerance,
        "{what} spans {lowest} to {highest}, {low} to {high} drawn"
    );
}

/// The post of `radius` about `at`, drawn in `frame` and raised `height` out
/// of it: what a bore takes away.
fn post(at: DVec2, radius: f64, frame: Frame, height: f64) -> Body {
    let drawn = Profile {
        exact: Some((Contour::circle(at, radius), Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&drawn, frame, frame.normal() * height)
        .expect("the exact kernel raises a post")
}

fn rewritten(text: &str, from: &str, to: &str) -> String {
    assert_eq!(
        text.matches(from).count(),
        1,
        "the file does not hold one {from}"
    );
    text.replace(from, to)
}

const MILLIMETRE: &str = "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))";
const RADIAN: &str = "(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))";

/// `text`, its unit `si` replaced by one named `name` of the kind `kind`, told
/// as CTC-05 tells its inch: `measure`, a value and its type, of `si`, by the
/// plain `MEASURE_WITH_UNIT`.
fn converted(text: &str, si: &str, kind: &str, name: &str, measure: &str) -> String {
    let unit = format!("(CONVERSION_BASED_UNIT('{name}',#9001){kind}()NAMED_UNIT(#9003))");
    let text = rewritten(text, si, &unit);
    let length = if kind == "LENGTH_UNIT" { "1." } else { "0." };
    let end = text.rfind("ENDSEC;").expect("the data section closes");
    format!(
        "{}#9001=MEASURE_WITH_UNIT({measure},#9002);\n#9002={si};\n\
         #9003=DIMENSIONAL_EXPONENTS({length},0.,0.,0.,0.,0.,0.);\n{}",
        &text[..end],
        &text[end..]
    )
}

/// The number of the one instance `text` writes as `record`.
fn number_of(text: &str, record: &str) -> usize {
    let line = (text.lines())
        .find(|line| line.contains(record))
        .unwrap_or_else(|| panic!("the file holds no {record}"));
    let (number, _) = line.split_once('=').expect("an instance is numbered");
    number[1..].parse().expect("the number of an instance")
}

const INCH: f64 = 25.4;

/// The box from (1, 1, 1) to (3, 4, 5), in inches.
#[test]
fn a_length_unit_told_by_the_plain_measure_reads_at_its_size_whatever_the_case_of_its_name() {
    let text = hand_written::box_with_its_top_at(5.0);
    for name in ["inch", "INCH", "Inch"] {
        let text = converted(
            &text,
            MILLIMETRE,
            "LENGTH_UNIT",
            name,
            "LENGTH_MEASURE(25.4)",
        );
        let what = format!("a box in a unit named {name}");
        let read = read_solid(&text).unwrap_or_else(|unread| panic!("{what}: {unread:?}"));

        assert_eq!(faces(&read), 6, "{what} answers to six faces");
        encloses(&read, &what, 24.0 * INCH.powi(3));
        spans(
            &read,
            &what,
            DVec3::ONE * INCH,
            DVec3::new(3.0, 4.0, 5.0) * INCH,
        );
    }
}

/// The cone of radius 3 and height 4, its half angle written in degrees.
#[test]
fn an_angle_unit_told_by_the_plain_measure_reads_at_its_size() {
    let half_angle = 0.75f64.atan();
    let text = rewritten(
        &hand_written::cone(),
        &format!("{half_angle:?})"),
        &format!("{:?})", half_angle.to_degrees()),
    );
    let text = converted(
        &text,
        RADIAN,
        "PLANE_ANGLE_UNIT",
        "degree",
        &format!("PLANE_ANGLE_MEASURE({:?})", PI / 180.0),
    );
    let what = "a cone in degrees";
    let read = read_solid(&text).unwrap_or_else(|unread| panic!("{what}: {unread:?}"));

    assert_eq!(faces(&read), 2, "{what} answers to its wall and its ground");
    encloses(&read, what, 12.0 * PI);
}

#[test]
fn a_unit_told_by_a_plain_measure_of_another_quantity_is_declined_by_its_number() {
    let turned = converted(
        &hand_written::box_with_its_top_at(5.0),
        MILLIMETRE,
        "LENGTH_UNIT",
        "inch",
        "PLANE_ANGLE_MEASURE(25.4)",
    );
    let long = converted(
        &hand_written::cone(),
        RADIAN,
        "PLANE_ANGLE_UNIT",
        "degree",
        "LENGTH_MEASURE(0.0174532925199433)",
    );
    for text in [turned, long] {
        let unit = number_of(&text, "CONVERSION_BASED_UNIT");
        let read = read_solid(&text);

        assert!(
            matches!(read, Err(Unread::UnheldUnit { entity }) if entity == unit),
            "a unit told by a measure of another quantity: {:?} for the unit #{unit}",
            read.map(|body| body.volume())
        );
    }
}

/// `text`, declaring two points `uncertainty` apart one.
fn declaring(text: &str, uncertainty: &str) -> String {
    rewritten(
        text,
        "LENGTH_MEASURE(1.E-07)",
        &format!("LENGTH_MEASURE({uncertainty})"),
    )
}

/// What CTC-04 declares.
const LOOSE: &str = "0.005";

const ON_THE_RIM: Arc = Arc::Spline { lifted: 0.0 };

/// The pin of radius 5 and height 10 and the half ball on it.
const DOMED_PIN: f64 = PI * 250.0 + PI * 250.0 / 3.0;

/// The ways the ball's axis points where the rim is a circle through its
/// poles, and where it is neither that nor one of its parallels.
fn ways_across() -> [DVec3; 2] {
    [DVec3::X, DVec3::new(1.0, 2.0, 3.0).normalize()]
}

fn the_domed_pin_opens_exact(axis: DVec3) {
    let text = declaring(&hand_written::domed_pin(5.0, axis, [ON_THE_RIM; 4]), LOOSE);
    let what = format!("a pin domed by a ball laid along {axis}");
    let read = read_solid(&text).unwrap_or_else(|unread| panic!("{what}: {unread:?}"));

    assert_eq!(faces(&read), 3, "{what} answers to its foot, wall and dome");
    encloses(&read, &what, DOMED_PIN);
    spans(
        &read,
        &what,
        DVec3::new(-5.0, -5.0, 0.0),
        DVec3::new(5.0, 5.0, 15.0),
    );
}

#[test]
fn a_domed_pin_reads_exact_its_rim_written_as_b_splines() {
    for axis in ways_across() {
        the_domed_pin_opens_exact(axis);
    }
}

#[test]
fn a_domed_pin_whose_ball_shares_its_axis_reads_exact_its_rim_written_as_b_splines() {
    the_domed_pin_opens_exact(DVec3::Z);
}

/// What a bore of radius 2 along X takes of the domed pin, its axis through
/// the centre of the rim: below the rim half of what two cylinders crossed
/// square share, above it half of what a ball bored through its centre loses.
fn bored_across_the_rim() -> f64 {
    let steps = 256;
    let step = PI / f64::from(steps);
    let below: f64 = (0..steps)
        .map(|index| {
            let turn = -FRAC_PI_2 + (f64::from(index) + 0.5) * step;
            let (sine, cosine) = turn.sin_cos();
            8.0 * cosine * cosine * (25.0 - 4.0 * sine * sine).sqrt() * step
        })
        .sum();
    below + 2.0 * PI / 3.0 * (125.0 - 21f64.powf(1.5))
}

#[test]
fn the_domed_pin_read_off_its_b_splines_is_bored_through_its_rim() {
    let from_the_side = Frame {
        origin: DVec3::new(-20.0, 0.0, 10.0),
        u: DVec3::Y,
        v: DVec3::Z,
    };
    let bore = post(DVec2::ZERO, 2.0, from_the_side, 40.0);
    for axis in ways_across() {
        let text = declaring(&hand_written::domed_pin(5.0, axis, [ON_THE_RIM; 4]), LOOSE);
        let what = format!("a pin domed by a ball laid along {axis}, bored through its rim");
        let read = read_solid(&text).unwrap_or_else(|unread| panic!("{what}: {unread:?}"));
        let bored = (read.difference(&bore)).unwrap_or_else(|why| panic!("{what}: {why:?}"));

        encloses(&bored, &what, DOMED_PIN - bored_across_the_rim());
    }
}

/// Square to the axes as the edge `#8527` is, and turned as the edge `#8551`
/// is, near enough. The axis of the cylinder beside that one is written to ten
/// decimals from a point far down it, and stands several billionths of a
/// millimetre off the middle of the ring's tube where the two touch: the
/// circle the slab closes on is the ring's.
const TURNED: [f64; 2] = [0.0, 0.5232];

/// The slab the flank and the corner bound, less what the round takes off
/// their edge: off a square of side 5 all but a quarter disc, run 20 along
/// the flank and turned a quarter about the ring's axis.
fn the_slab() -> f64 {
    let flank = 20.0 * (13.0 * 10.0 - (25.0 - 25.0 * PI / 4.0));
    let taken_about_the_axis = 262.5 - 50.0 * PI - 125.0 / 3.0;
    let corner = FRAC_PI_2 * (13.0 * 13.0 / 2.0 * 10.0 - taken_about_the_axis);
    flank + corner
}

fn the_slab_read(turned: f64) -> Body {
    let slab = hand_written::slab_rounded_round_a_corner(turned, ON_THE_RIM);
    read_solid(&declaring(&slab, LOOSE))
        .unwrap_or_else(|unread| panic!("a slab turned {turned}: {unread:?}"))
}

#[test]
fn a_slab_whose_round_turns_a_corner_reads_exact_its_shared_quarter_written_as_a_b_spline() {
    for turned in TURNED {
        let read = the_slab_read(turned);

        assert_eq!(faces(&read), 8, "a slab turned {turned} answers to eight");
        encloses(&read, &format!("a slab turned {turned}"), the_slab());
    }
}

/// Turned only: square to the axes, the kernel refuses this bore even of the
/// slab whose arcs are all written as circles.
#[test]
fn the_slab_read_off_its_b_splines_is_bored() {
    let turned = TURNED[1];
    let below = Frame {
        origin: DVec3::new(133.0, 518.7533462891, -11.0),
        u: DVec3::X,
        v: DVec3::Y,
    };
    let at = DQuat::from_rotation_z(turned) * DVec3::X * 4.0;
    let bored = (the_slab_read(turned))
        .difference(&post(at.truncate(), 1.0, below, 12.0))
        .expect("the slab is bored clear of its round");

    encloses(&bored, "the slab bored", the_slab() - PI * 10.0);
}

/// A domed pin one quarter of whose rim is written as a B-spline, declaring an
/// uncertainty that B-spline keeps the rim within and little more.
fn one_quarter_a_b_spline(ball: f64, lifted: f64) -> String {
    let rim = [
        Arc::Spline { lifted },
        Arc::Circle,
        Arc::Circle,
        Arc::Circle,
    ];
    declaring(&hand_written::domed_pin(ball, DVec3::X, rim), "1.E-06")
}

fn is_declined_by_its_b_spline(text: &str, what: &str) {
    let spline = number_of(text, "B_SPLINE_CURVE_WITH_KNOTS");
    let read = read_solid(text);

    assert!(
        matches!(
            &read,
            Err(Unread::Unheld { entity, keyword })
                if *entity == spline && keyword == "B_SPLINE_CURVE_WITH_KNOTS"
        ),
        "{what}: {:?} for the B-spline #{spline}",
        read.map(|body| body.volume())
    );
}

/// Two hundredths of a millimetre up the wall from the rim, the ball is still
/// within a ten-thousandth of it, so that the B-spline runs along both faces
/// and follows nothing they touch along.
#[test]
fn a_b_spline_straying_off_the_rim_two_faces_touch_along_is_declined_by_its_number() {
    is_declined_by_its_b_spline(
        &one_quarter_a_b_spline(5.0, 0.02),
        "a rim that climbs the wall",
    );
}

/// The ball stands a ten-thousandth of a millimetre inside the wall, far past
/// the kernel's tolerance and well within the file's.
#[test]
fn a_b_spline_between_a_wall_and_a_ball_too_narrow_to_touch_it_is_declined_by_its_number() {
    is_declined_by_its_b_spline(
        &one_quarter_a_b_spline(5.0 - 1e-4, 0.0),
        "a rim between faces that do not touch",
    );
}

/// A ball a ten-thousandth of a millimetre narrower than the wall, and moved
/// that much along X, touches it at one point of the rim alone: across from
/// there it stands twice as far inside, still well within what CTC-04
/// declares.
#[test]
fn a_b_spline_between_a_wall_and_a_ball_touching_it_at_one_point_is_declined_by_its_number() {
    let short = 1e-4;
    let rim = [ON_THE_RIM, Arc::Circle, Arc::Circle, Arc::Circle];
    let text = hand_written::domed_pin(5.0 - short, DVec3::X, rim);
    let centre = number_of(&text, "SPHERICAL_SURFACE") - 4;
    let at = |x: f64| format!("#{centre}=CARTESIAN_POINT('',({x:?},0.0,10.0));");
    let moved = rewritten(&text, &at(0.0), &at(short));

    is_declined_by_its_b_spline(
        &declaring(&moved, LOOSE),
        "a rim between faces that touch at one point",
    );
}

fn step_files_under(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} is not read: {error}", folder.display()));
    let mut found: Vec<PathBuf> = entries
        .map(|entry| entry.expect("an entry of the folder").path())
        .flat_map(|path| match path.extension() {
            _ if path.is_dir() => step_files_under(&path),
            Some(kind) if kind == "stp" => vec![path],
            _ => Vec::new(),
        })
        .collect();
    found.sort();
    found
}

/// The faces CTC-04's AP242 file opens as, which are the ones OpenCascade reads
/// in its solid.
const CTC_04_FACES: usize = 483;

/// Reads every file of NIST's set, a few at a time, saying what each comes to,
/// and holds the two #1208 is about to what they come to now that their unit
/// and their edge `#8527` are read: CTC-05 is declined, and CTC-04 opens. The
/// others are only read: what each comes to is another issue's.
#[test]
#[ignore = "reads NIST's whole set from the folder LARISSA_NIST_STEP names"]
fn nist_s_ctc_04_and_ctc_05_get_past_the_forms_they_are_written_in() {
    let Some(folder) = std::env::var_os("LARISSA_NIST_STEP") else {
        eprintln!("LARISSA_NIST_STEP names no folder: nothing is read, and nothing held");
        return;
    };
    let waiting = Mutex::new(step_files_under(Path::new(&folder)));
    let outcomes = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some(path) = waiting.lock().expect("no reader panicked").pop() else {
                        break;
                    };
                    let bytes = std::fs::read(&path).expect("a file of the set is read");
                    let outcome = step::read(&String::from_utf8_lossy(&bytes), 1.0)
                        .map(|bodies| bodies.iter().map(faces).collect::<Vec<_>>());
                    let name = path.strip_prefix(&folder).unwrap_or(&path).to_owned();
                    println!("{}: {outcome:?}", name.display());
                    (outcomes.lock().expect("no reader panicked")).push((name, outcome));
                }
            });
        }
    });
    let outcomes = outcomes.into_inner().expect("no reader panicked");
    let of = |file: &str| {
        (outcomes.iter())
            .find(|(name, _)| name.file_name().is_some_and(|name| name == file))
            .map(|(_, outcome)| outcome)
            .unwrap_or_else(|| panic!("the folder holds no {file}"))
    };

    let ctc_05 = of("nist_ctc_05_asme1_ap242-e1.stp");
    assert!(
        matches!(ctc_05, Err(Unread::UnheldSurface { face: 1404, .. })),
        "CTC-05 is declined by its face #1404, on a B-spline surface: {ctc_05:?}"
    );
    let ctc_04 = of("nist_ctc_04_asme1_ap242-e1.stp");
    assert_eq!(
        ctc_04.as_ref().ok(),
        Some(&vec![CTC_04_FACES]),
        "CTC-04 opens as one solid at the faces OpenCascade reads in it: {ctc_04:?}"
    );
}
