//! The volume a body says, and the area of each of its faces, are those of the
//! closed boundary its faces make, though an edge may end a tolerance short of
//! its corner and lie a tolerance off a face that uses it.
//!
//! Both are read as integrals along the edges about the origin, which hold for
//! a closed boundary only. What a gap or a strip leaves out is multiplied by
//! its distance from the origin, so a body whose faces, edges and triangles are
//! all where they should be said a volume wrong by far more than the tolerance.
//!
//! On a body drawn here the tolerance is a billionth of its reach, so it takes
//! a tool reaching very far to see it: a post of radius 100 000 or 5 000 whose
//! round a pocket runs along, or a column of 4.8 km that takes nothing of the
//! block, but leaves it its reach. Among the parts read from a STEP, NIST's
//! CTC-03 is the one whose corners stand far enough off its edges to be seen.
//!
//! No figure here comes from the kernel. The pockets and the faces round them
//! are held to the plate's arithmetic, the bore to a sum over the rays parallel
//! to its axis, and the parts read from a file to themselves standing
//! elsewhere. Each bound is what the kernel may merge on purpose, worked out
//! from the shape, and what rounding leaves of the numbers the shape is read
//! from, worked out from their size.
//!
//! Closes #1317.
//! - The pockets of the table hold the arithmetic's volume, within the sliver
//!   between the round and the pocket's side that the kernel merges — 1, 3, 5
//!   and 6.2 wide along the post of radius 100 000, and 0.3 wide along one of
//!   radius 5 000 on a plate of 400 —
//!   `a_pocket_along_a_very_large_round_takes_its_own_volume`;
//!   8 wide and beyond, the sliver is matter and the volume is the
//!   arithmetic's to its last digits, as it was —
//!   `a_pocket_wide_enough_to_leave_a_sliver_along_a_very_large_round_takes_its_own_volume`
//! - Every STEP fixture carried away from where it stands keeps its volume and
//!   its area — `every_step_fixture_carried_away_keeps_its_volume`,
//!   `every_step_fixture_carried_away_keeps_the_area_of_each_of_its_faces`
//! - A leaning bore whose rim runs within the tolerance of a ball's foot circle
//!   holds its volume —
//!   `a_leaning_bore_whose_rim_runs_within_the_tolerance_of_a_ball_s_foot_circle_takes_its_own_volume`;
//!   at a tolerance its rim only crosses the circle at, the same bore holds it
//!   as it did —
//!   `a_leaning_bore_whose_rim_crosses_a_ball_s_foot_circle_takes_its_own_volume`
//! - from the issue's "What it does", the area is read over the same closed
//!   boundary: the plate's two flats round such a pocket, and every other face
//!   there, hold their arithmetic's —
//!   `the_faces_round_a_pocket_along_a_very_large_round_hold_their_areas`

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::path::PathBuf;

use glam::{DVec2, DVec3};
use larissa_solid::brep::Scale;
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, step};

/// What rounding may cost a volume or an area, as a share of the largest
/// numbers it is summed from: what the issue asks of a body whose edges lie on
/// its faces, some thousands of times what one operation loses.
const ROUNDING: f64 = 1e-12;

fn profile(outline: Contour, sampled: &[DVec2]) -> Profile<'_> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(sampled),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    Body::default()
        .tool_raised(&profile(outline, &[]), frame, frame.normal() * height)
        .expect("the exact kernel raises the outline")
}

/// An outline drawn level at the height `low` and raised to `high`.
fn standing(outline: Contour, low: f64, high: f64) -> Body {
    let frame = Frame {
        origin: DVec3::Z * low,
        u: DVec3::X,
        v: DVec3::Y,
    };
    raised(outline, frame, high - low)
}

/// A plate standing on the ground, `length` long, whose far side a post of
/// `radius` hollows: the post comes nearest the front over the middle of the
/// plate, as far from the front as half the plate is long.
struct Hollowed {
    length: f64,
    radius: f64,
}

const METRE_PLATE: Hollowed = Hollowed {
    length: 1000.0,
    radius: 100_000.0,
};

const WORKSHOP_PLATE: Hollowed = Hollowed {
    length: 400.0,
    radius: 5000.0,
};

/// How high the plates stand, and how far their pockets run from the round
/// towards the front.
const HEIGHT: f64 = 20.0;
const DEPTH: f64 = 5.0;

impl Hollowed {
    fn middle(&self) -> f64 {
        self.length / 2.0
    }

    /// How far back the round stands at the plate's ends from where it comes
    /// nearest the front.
    fn rise(&self) -> f64 {
        self.radius - (self.radius * self.radius - self.middle() * self.middle()).sqrt()
    }

    /// The angle of the round from its nearest point to the front to a point
    /// `across` from it.
    fn turned(&self, across: f64) -> f64 {
        (across / self.radius).asin()
    }

    /// The plate cut by the post, and by a pocket of `width` through its
    /// height, one side of which runs along the round's tangent where it comes
    /// nearest the front, from there on.
    fn pocketed(&self, width: f64) -> Body {
        let (middle, radius) = (self.middle(), self.radius);
        let plate = Contour::rectangle(DVec2::ZERO, DVec2::new(self.length, middle + self.rise()));
        let post = Contour::circle(DVec2::new(middle, middle + radius), radius);
        let pocket = Contour::rectangle(
            DVec2::new(middle, middle - DEPTH),
            DVec2::new(middle + width, middle),
        );
        standing(plate, 0.0, HEIGHT)
            .difference(&standing(post, -1.0, HEIGHT + 1.0))
            .expect("the post cuts the plate")
            .difference(&standing(pocket, -1.0, HEIGHT + 1.0))
            .unwrap_or_else(|declined| panic!("a pocket of {width} is declined: {declined:?}"))
    }

    /// The area of the plate seen from above, the pocket out of it: a rectangle
    /// less the segment of the post's circle past its chord, and less the
    /// pocket's own rectangle.
    fn flat(&self, width: f64) -> f64 {
        let (middle, radius, rise) = (self.middle(), self.radius, self.rise());
        let segment = radius * radius * self.turned(middle) - middle * (radius - rise);
        self.length * (middle + rise) - segment - DEPTH * width
    }

    /// The area of the sliver between the round and its tangent over the
    /// width of the pocket, `∫ x²/2r dx`: matter the pocket does not take, and
    /// that the kernel takes with it where it is thinner than its tolerance.
    fn sliver(&self, width: f64) -> f64 {
        width.powi(3) / (6.0 * self.radius)
    }

    /// What rounding may cost the area the round bounds. It is read from the
    /// round's angle and its sine at each of its two ends, times the square of
    /// the radius: four numbers of about that square, each true to an
    /// epsilon of itself. A volume reads the same four on the top and on the
    /// round's wall, times the height, and is a third of their sum: under the
    /// height times this.
    fn last_digits(&self) -> f64 {
        4.0 * f64::EPSILON * self.radius * self.radius
    }
}

#[test]
fn a_pocket_along_a_very_large_round_takes_its_own_volume() {
    let wrong: Vec<String> = [
        (METRE_PLATE, 1.0),
        (METRE_PLATE, 3.0),
        (METRE_PLATE, 5.0),
        (METRE_PLATE, 6.2),
        (WORKSHOP_PLATE, 0.3),
    ]
    .into_iter()
    .filter_map(|(plate, width)| {
        let volume = plate.pocketed(width).volume();
        let whole = HEIGHT * plate.flat(width);
        let (sliver, digits) = (HEIGHT * plate.sliver(width), HEIGHT * plate.last_digits());
        let off = volume - whole;
        (!(-sliver - digits..=digits).contains(&off)).then(|| {
            format!(
                "{width} wide along a radius of {}: {volume} for {whole}, {off:+.3e} off, where \
                 the sliver holds {sliver:.1e} and the last digits {digits:.1e}",
                plate.radius
            )
        })
    })
    .collect();

    assert!(
        wrong.is_empty(),
        "the volume of the plate is not its arithmetic's once a pocket is cut:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_pocket_wide_enough_to_leave_a_sliver_along_a_very_large_round_takes_its_own_volume() {
    for (plate, width) in [
        (METRE_PLATE, 8.0),
        (METRE_PLATE, 20.0),
        (WORKSHOP_PLATE, 0.5),
    ] {
        let volume = plate.pocketed(width).volume();

        let whole = HEIGHT * plate.flat(width);
        assert!(
            (volume - whole).abs() <= HEIGHT * plate.last_digits(),
            "a pocket {width} wide along a radius of {} leaves {volume}, its arithmetic {whole}",
            plate.radius
        );
    }
}

/// The faces of the plate and of its pocket, each found by a ray meeting it
/// away from its edges. The flats may lose the sliver to the pocket, and the
/// pocket's far side and the round beyond it may meet anywhere across the
/// sliver, which is `width²/2r` thick there.
#[test]
fn the_faces_round_a_pocket_along_a_very_large_round_hold_their_areas() {
    let mut wrong = Vec::new();
    for (plate, width) in [
        (METRE_PLATE, 1.0),
        (METRE_PLATE, 3.0),
        (METRE_PLATE, 5.0),
        (METRE_PLATE, 6.2),
        (WORKSHOP_PLATE, 0.3),
    ] {
        let body = plate.pocketed(width);
        let (length, middle, radius) = (plate.length, plate.middle(), plate.radius);
        let half_up = HEIGHT / 2.0;
        let (over, under) = (HEIGHT + 30.0, -30.0);
        let in_the_pocket = DVec3::new(middle + width / 2.0, middle - DEPTH / 2.0, half_up);
        let behind = |x: f64| DVec3::new(x, 2.0 * middle, half_up);
        let thickness = width * width / (2.0 * radius);
        let end = HEIGHT * (middle + plate.rise());
        let round = |from: f64, to: f64| HEIGHT * radius * (plate.turned(to) - plate.turned(from));
        for (face, from, towards, area, [less, more]) in [
            (
                "the top",
                DVec3::new(middle / 2.0, middle / 2.0, over),
                DVec3::NEG_Z,
                plate.flat(width),
                [plate.sliver(width), 0.0],
            ),
            (
                "the bottom",
                DVec3::new(middle / 2.0, middle / 2.0, under),
                DVec3::Z,
                plate.flat(width),
                [plate.sliver(width), 0.0],
            ),
            (
                "the pocket's front",
                in_the_pocket,
                DVec3::NEG_Y,
                HEIGHT * width,
                [0.0, 0.0],
            ),
            (
                "the pocket's side the round is tangent at",
                in_the_pocket,
                DVec3::NEG_X,
                HEIGHT * DEPTH,
                [0.0, 0.0],
            ),
            (
                "the pocket's far side",
                in_the_pocket,
                DVec3::X,
                HEIGHT * DEPTH,
                [0.0, HEIGHT * thickness],
            ),
            (
                "the round before the pocket",
                behind(middle / 2.0),
                DVec3::NEG_Y,
                round(0.0, middle),
                [0.0, 0.0],
            ),
            (
                "the round past the pocket",
                behind(1.5 * middle),
                DVec3::NEG_Y,
                round(width, middle),
                [HEIGHT * thickness; 2],
            ),
            (
                "the plate's front",
                DVec3::new(middle, -30.0, half_up),
                DVec3::Y,
                HEIGHT * length,
                [0.0, 0.0],
            ),
            (
                "the plate's end at the origin",
                DVec3::new(-30.0, middle / 2.0, half_up),
                DVec3::X,
                end,
                [0.0, 0.0],
            ),
            (
                "the plate's other end",
                DVec3::new(length + 30.0, middle / 2.0, half_up),
                DVec3::NEG_X,
                end,
                [0.0, 0.0],
            ),
        ] {
            let met = body
                .ray_hit(from, towards)
                .unwrap_or_else(|| panic!("no ray meets {face} with a pocket of {width}"));
            let read = body
                .area_of(met.face)
                .unwrap_or_else(|| panic!("{face} has no area with a pocket of {width}"));
            let (off, digits) = (read - area, plate.last_digits());
            if !(-less - digits..=more + digits).contains(&off) {
                wrong.push(format!(
                    "{width} wide along a radius of {radius}, {face}: {read} for {area}, \
                     {off:+.3e} off, where {less:.1e} less or {more:.1e} more is merged and the \
                     last digits hold {digits:.1e}"
                ));
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "the area of a face is not its arithmetic's once a pocket is cut:\n{}",
        wrong.join("\n")
    );
}

/// The fixtures the reader declines, each held to its reason in
/// `a_part_other_cad_programs_wrote_reads_from_step.rs`.
const DECLINED: [&str; 3] = [
    "a_box_with_a_countersunk_hole_written_with_its_plane_angles_in_steradians.step",
    "a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step",
    "a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_grams.step",
];

/// Where the fixtures are carried, in millimetres: about the size of the parts
/// away from the origin, and ten times as far.
const AWAY: [DVec3; 2] = [
    DVec3::new(70.0, -90.0, 110.0),
    DVec3::new(700.0, -900.0, 1100.0),
];

/// A STEP fixture, as it stands and carried to each of [`AWAY`].
struct Fixture {
    name: String,
    here: Body,
    there: [Body; 2],
}

/// Every STEP file of the fixtures the reader opens, whatever is added to the
/// folder.
fn fixtures() -> Vec<Fixture> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("the folder of the fixtures")
        .map(|entry| entry.expect("a file of the fixtures").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "step" || extension == "stp")
        })
        .collect();
    files.sort();
    let opened: Vec<Fixture> = files
        .iter()
        .map(|path| {
            let name = path.file_name().expect("a file").to_string_lossy();
            let text = std::fs::read_to_string(path).expect("the text of a fixture");
            (name.into_owned(), text)
        })
        .filter(|(name, _)| !DECLINED.contains(&name.as_str()))
        .map(|(name, text)| {
            let here = opened(&name, &text);
            let there = AWAY.map(|by| {
                let there = opened(&name, &carried(&text, by / millimetres_per_unit(&text)));
                stands_away_by(&name, &here, &there, by);
                there
            });
            Fixture { name, here, there }
        })
        .collect();
    assert!(!opened.is_empty(), "no fixture stands in {folder}");
    opened
}

fn opened(name: &str, text: &str) -> Body {
    let mut bodies =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("{name} does not open: {unread:?}"));
    assert_eq!(bodies.len(), 1, "{name} does not hold one solid");
    bodies.remove(0)
}

fn millimetres_per_unit(text: &str) -> f64 {
    if text.contains("CONVERSION_BASED_UNIT('INCH'") {
        25.4
    } else if text.contains("SI_UNIT($,.METRE.)") {
        1000.0
    } else {
        1.0
    }
}

/// The text of a STEP file with every point in space it writes moved `by`, in
/// the file's own unit, and nothing else of it touched: neither its
/// directions, nor the points its curves are drawn through on a surface.
fn carried(text: &str, by: DVec3) -> String {
    const POINT: &str = "CARTESIAN_POINT";
    let mut moved = String::with_capacity(text.len() * 2);
    let mut rest = text;
    while let Some(at) = rest.find(POINT) {
        let name_ends = at + rest[at..].find(',').expect("the name of a point ends");
        let open = name_ends + rest[name_ends..].find('(').expect("its places open") + 1;
        let close = open + rest[open..].find(')').expect("its places close");
        let places: Vec<f64> = rest[open..close]
            .split(',')
            .map(|place| place.trim().parse().expect("a place is a number"))
            .collect();
        moved += &rest[..open];
        match places[..] {
            [x, y, z] => {
                let [x, y, z] = (DVec3::new(x, y, z) + by).to_array();
                moved += &format!("{x:?},{y:?},{z:?}").replace('e', "E");
            }
            _ => moved += &rest[open..close],
        }
        rest = &rest[close..];
    }
    moved + rest
}

/// The furthest a corner of the box a body fits in stands from the origin.
fn reach(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("a body that holds matter");
    low.abs().max(high.abs()).length()
}

fn stands_away_by(name: &str, here: &Body, there: &Body, by: DVec3) {
    let bounds = |body: &Body| body.bounds().expect("a body that holds matter");
    let ((low, high), (moved_low, moved_high)) = (bounds(here), bounds(there));
    let off = (moved_low - low - by).abs().max(moved_high - high - by);
    assert!(
        off.max_element() <= ROUNDING * reach(there),
        "{name} was to be carried by {by}, and stands from {moved_low} to {moved_high} for {low} \
         to {high}"
    );
}

fn areas(name: &str, body: &Body) -> Vec<f64> {
    (0..body.faces_end())
        .map(|face| {
            body.area_of(face)
                .unwrap_or_else(|| panic!("the face {face} of {name} has no area"))
        })
        .collect()
}

/// The body is carried by the points of its file: a body has no way of its own
/// to be moved. Its volume is a third of what the position sweeps through its
/// faces, so the numbers it is summed from are no larger than its area times
/// its reach.
#[test]
fn every_step_fixture_carried_away_keeps_its_volume() {
    let mut wrong = Vec::new();
    for Fixture { name, here, there } in fixtures() {
        let area: f64 = areas(&name, &here).iter().sum();
        for (by, there) in AWAY.into_iter().zip(there) {
            let (volume, moved) = (here.volume(), there.volume());
            let bound = ROUNDING * area * reach(&there);
            if (moved - volume).abs() > bound {
                wrong.push(format!(
                    "{name} carried by {by}: {moved} for {volume}, {:+.3e} off, where rounding \
                     leaves {bound:.1e}",
                    moved - volume
                ));
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "a part does not keep its volume where it is carried:\n{}",
        wrong.join("\n")
    );
}

/// A face's area is summed along its edges, from numbers no larger than their
/// length times the reach, and the area itself where the face has no edge.
#[test]
fn every_step_fixture_carried_away_keeps_the_area_of_each_of_its_faces() {
    let mut wrong = Vec::new();
    for Fixture { name, here, there } in fixtures() {
        for (by, there) in AWAY.into_iter().zip(there) {
            let (before, after) = (areas(&name, &here), areas(&name, &there));
            assert_eq!(
                before.len(),
                after.len(),
                "{name} carried by {by} answers to other faces"
            );
            for (face, (area, moved)) in before.into_iter().zip(after).enumerate() {
                let edges = there.perimeter_of(face).unwrap_or(0.0);
                let bound = ROUNDING * (area + edges * reach(&there));
                if (moved - area).abs() > bound {
                    wrong.push(format!(
                        "{name} carried by {by}, face {face}: {moved} for {area}, {:+.3e} off, \
                         where rounding leaves {bound:.1e}",
                        moved - area
                    ));
                }
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "a face does not keep its area where its part is carried:\n{}",
        wrong.join("\n")
    );
}

/// The block the leaning bore goes through, from the origin to here, and the
/// ball half sunk in its top.
const BLOCK: DVec3 = DVec3::new(40.0, 30.0, 20.0);
const BALL: DVec3 = DVec3::new(12.0, 12.0, 20.0);
const BALL_RADIUS: f64 = 6.0;

/// The bore, through a point of its axis: it comes out of the top where the
/// ball's foot circle runs.
const BORE: DVec3 = DVec3::new(12.0, 13.1, 18.3);
const BORE_ALONG: DVec3 = DVec3::new(1.0, 0.2, 0.3);
const BORE_RADIUS: f64 = 0.03;

/// How deep the column goes that stands beside the block and takes nothing of
/// it: a body keeps the reach of every tool that cut it, and decides at a
/// billionth of it from then on.
const COLUMN: f64 = 4.848e6;

fn the_block() -> Body {
    let outline = Contour::rectangle(DVec2::ZERO, BLOCK.truncate());
    standing(outline, 0.0, BLOCK.z)
}

/// Half a disc against the Z axis, turned once about it.
fn the_ball() -> Body {
    let outline = Contour {
        corners: vec![DVec2::NEG_Y * BALL_RADIUS, DVec2::Y * BALL_RADIUS],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let sampled: Vec<DVec2> = (0..=32)
        .map(|step| BALL_RADIUS * DVec2::from_angle(PI * f64::from(step) / 32.0 - FRAC_PI_2))
        .collect();
    let half_disc = profile(outline, &sampled);
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let frame = Frame {
        origin: BALL,
        u: DVec3::X,
        v: DVec3::Z,
    };
    let turn = Turn::of(axis, TAU, 0.0, &half_disc);
    Body::default()
        .tool_turned(&half_disc, frame, &turn)
        .expect("the exact kernel turns a ball")
}

fn the_leaning_bore() -> Body {
    let along = BORE_ALONG.normalize();
    let u = along.any_orthonormal_vector();
    let frame = Frame {
        origin: BORE - along * 30.0,
        u,
        v: along.cross(u),
    };
    raised(Contour::circle(DVec2::ZERO, BORE_RADIUS), frame, 60.0)
}

/// The matter the bore takes, read along rays parallel to its axis: how long
/// each runs inside the block or the ball, over `rings` rings of the bore's
/// section and as many spokes, which cut it into cells of one area.
fn taken_by_the_bore(rings: u32) -> f64 {
    let along = BORE_ALONG.normalize();
    let u = along.any_orthonormal_vector();
    let v = along.cross(u);
    let ranks = || (0..rings).map(|rank| (f64::from(rank) + 0.5) / f64::from(rings));
    let run: f64 = ranks()
        .flat_map(|ring| ranks().map(move |spoke| (BORE_RADIUS * ring.sqrt(), TAU * spoke)))
        .map(|(out, turn)| {
            let from = BORE + (u * turn.cos() + v * turn.sin()) * out;
            let [block, ball] = [inside_the_block(from, along), inside_the_ball(from, along)];
            let both = [block[0].max(ball[0]), block[1].min(ball[1])];
            let length = |[enters, leaves]: [f64; 2]| (leaves - enters).max(0.0);
            length(block) + length(ball) - length(both)
        })
        .sum();
    run * PI * BORE_RADIUS * BORE_RADIUS / f64::from(rings).powi(2)
}

/// Where a ray enters and leaves the block, the first past the second where it
/// misses it.
fn inside_the_block(from: DVec3, along: DVec3) -> [f64; 2] {
    let (one, other) = (-from / along, (BLOCK - from) / along);
    [one.min(other).max_element(), one.max(other).min_element()]
}

/// Where a ray enters and leaves the ball, at one place where it misses it.
fn inside_the_ball(from: DVec3, along: DVec3) -> [f64; 2] {
    let nearest = (BALL - from).dot(along);
    let aside = (from + along * nearest).distance_squared(BALL);
    let half = (BALL_RADIUS * BALL_RADIUS - aside).max(0.0).sqrt();
    [nearest - half, nearest + half]
}

/// Holds the block and its ball, bored, to the block, half the ball and the
/// rays: within what four times as many rays change, more than what is left
/// of their error, what rounding leaves, and `merged`.
fn holds_what_the_rays_leave(bored: &Body, merged: f64) {
    let whole = BLOCK.element_product() + TAU / 3.0 * BALL_RADIUS.powi(3);
    let (fewer, taken) = (taken_by_the_bore(200), taken_by_the_bore(400));
    let sides = BLOCK.x * BLOCK.y + BLOCK.y * BLOCK.z + BLOCK.z * BLOCK.x;
    let area = 2.0 * sides + PI * BALL_RADIUS * BALL_RADIUS;
    let bound = (taken - fewer).abs() + ROUNDING * area * BLOCK.length() + merged;

    let off = bored.volume() - (whole - taken);

    assert!(
        off.abs() <= bound,
        "the block and its ball enclose {} once bored, for {whole} less the {taken:.6} the rays \
         take: {off:+.3e} off, more than {bound:.1e}",
        bored.volume()
    );
}

/// The tolerance is 4.8 thousandths, a sixth of the bore's radius, and the
/// bore's rim is taken for the ball's foot circle as long as it runs within it.
/// The bore's wall is run on to the circle there. What that takes or leaves
/// has, across the rim, the section of a triangle: its tip on the circle, no
/// further than the tolerance off the wall, and its foot along the wall, no
/// longer than twice the tolerance over the tangent of the least angle a face
/// meets the wall at, the axis's own with the top.
#[test]
fn a_leaning_bore_whose_rim_runs_within_the_tolerance_of_a_ball_s_foot_circle_takes_its_own_volume()
{
    let column = Contour::rectangle(DVec2::new(100.0, 0.0), DVec2::new(1100.0, 1000.0));
    let bored = the_block()
        .difference(&standing(column, -COLUMN, 1.0))
        .expect("a column standing beside the block takes nothing of it")
        .union(&the_ball())
        .expect("the ball is joined to the block")
        .difference(&the_leaning_bore())
        .expect("the bore cuts the block and its ball");

    let tolerance = Scale::of(COLUMN).eps();
    let slope = BORE_ALONG.z / BORE_ALONG.truncate().length();
    let rim = TAU * BORE_RADIUS * BORE_ALONG.length() / BORE_ALONG.z;
    holds_what_the_rays_leave(&bored, tolerance * tolerance / slope * rim);
}

#[test]
fn a_leaning_bore_whose_rim_crosses_a_ball_s_foot_circle_takes_its_own_volume() {
    let bored = the_block()
        .union(&the_ball())
        .expect("the ball is joined to the block")
        .difference(&the_leaning_bore())
        .expect("the bore cuts the block and its ball");

    holds_what_the_rays_leave(&bored, 0.0);
}
