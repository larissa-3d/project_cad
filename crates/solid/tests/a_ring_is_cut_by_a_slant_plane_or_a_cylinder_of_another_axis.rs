//! A ring — a circle of radius 1.5 centred 5 from z, turned whole about z —
//! cut by a surface that is not about its axis: a cylinder lying along y
//! through its tube, which meets the torus along a space curve of higher
//! degree than a circle, or a plane at a slant through its centre, which
//! meets it along a spiric section. Until #624 the kernel declined both
//! `Unsupported`.
//!
//! Closes #624.
//! - A torus less a cylinder of another axis is built. A ring (a circle of
//!   radius 1.5 centred 5 from Z, turned whole about Z, volume
//!   222.06609902451058) less a cylinder of radius 0.5 lying along Y through
//!   the tube at x = 5 gives a body whose volume equals the ring's less the
//!   bore's, the bore's volume being computed by an independent quadrature in
//!   the test, to the quadrature's own error —
//!   `a_ring_bored_along_y_through_its_tube_is_built_sound_and_holds_the_ring_less_what_a_quadrature_says_the_bore_takes`.
//!   Read as: the ring turned by `Body::tool_turned` and first held to its
//!   222.06609902451058; the cylinder about the line x = 5, z = 0, raised
//!   from y = −10 to y = 10, which runs tangent to the tube's core circle
//!   and leaves the tube through its outer wall either side; less, by
//!   `Body::difference`; built, never declined; the volume within the
//!   kernel's billionth of the result, widened by the quadrature's own
//!   error — the gap between the quadrature and the same at half its steps,
//!   some 1e-12, far under that billionth, so that it is the kernel's
//!   precision that binds and never a coarse quadrature. Sound read as the
//!   sphere cases read it: exact, its triangles closed, uncrossed, and
//!   enclosing that volume within the drawing's tolerance over its curved
//!   faces
//! - A torus less a slant plane is built. The same ring less the block whose
//!   top is a plane at 30° through the origin gives a body of half the
//!   ring's volume (the torus is symmetric about its centre, so any plane
//!   through it halves it), to rounding —
//!   `a_ring_less_a_block_whose_top_leans_30_degrees_through_its_centre_is_built_sound_and_holds_half_the_ring`.
//!   Read as: "at 30°" the way #938's tilts are, the plane's normal leaning
//!   30° from z, towards x, so the plane stands 30° off the ring's own; past
//!   the 17.5° of the planes that cut a torus along two circles (asin 0.3),
//!   it meets the tube along two ovals, one either side of the centre. The
//!   block 20 deep under that plane and 40 wide, holding all the ring below
//!   it; less, by `Body::difference`; built, never declined; half the ring,
//!   111.03304951225529, to the kernel's billionth; sound read as the first
//!   criterion reads it, its curved face half the torus, 2π² R r, by the
//!   same symmetry
//! - The result is sound. Both bodies pass the kernel's own checks (closed
//!   shell, faces that meet along shared edges) and export to STEP exactly,
//!   as the sphere cases already do —
//!   `a_ring_bored_along_y_or_cut_at_a_slant_through_its_centre_is_listed_sound_on_its_geometry`
//!   and
//!   `a_ring_bored_along_y_or_cut_at_a_slant_through_its_centre_written_to_step_reads_back_as_one_closed_solid_of_its_volume`.
//!   The kernel's own checks read as `soundness::listed` on the listing of
//!   the same steps taken through `larissa_solid::brep`, since
//!   `larissa_solid::Body` hands no listing out, that solid held to the
//!   part's volume so that it is the same body. Exported to STEP exactly
//!   read as the sphere's and the ring's tests of #581 read it: written in
//!   millimetres, read back by `step_reader` as one closed solid whose loops
//!   lie on their faces within the tolerance the file declares, no wider
//!   than the kernel's, enclosing the kernel's volume within that tolerance
//!   over its area, the ring's face written on a `TOROIDAL_SURFACE`
//! - A pair the kernel still cannot compute stays declined. A torus against
//!   a surface outside criteria 1 and 2 still returns `Unsupported`, a
//!   broken step with its reason, never a wrong body —
//!   `a_ring_cut_by_or_joined_to_a_ball_off_its_axis_another_ring_or_a_cone_of_another_axis_is_declined_as_unsupported`.
//!   Read with the issue's out of scope: a sphere, another torus, a cone not
//!   about the ring's axis, each crossing its tube — a ball of 1 about
//!   (5, 0, 1.5), a ring of 5 and 1 about x, a cone about the bore's line —
//!   each cut from the ring and joined to it. "Never a wrong body" read
//!   further, past the out of scope, by the pairs of criteria 1 and 2 the
//!   kernel may build or decline, each step either declined — `Unsupported`
//!   or `Undrawn`, a broken step with its reason — or built exact and
//!   holding what the arithmetic says, to the kernel's billionth. The ring
//!   as the tool: the block 14 by 14 and 8 deep under the plane leaning 30°
//!   through the ring's centre, less the ring, which takes half of itself
//!   from it, 1568 − 111.03304951225529 —
//!   `the_block_under_a_plane_leaning_30_degrees_through_the_ring_s_centre_less_the_ring_is_declined_or_holds_the_block_less_half_the_ring`.
//!   The plane through the centre leaning just past the 17.46° of the two
//!   circles, asin 0.3, at 17.47°, 17.5°, 17.6°, 18°, 19° and 20°: half the
//!   ring —
//!   `the_ring_less_a_block_leaning_through_its_centre_just_past_the_angle_of_its_two_circles_is_declined_or_holds_half_the_ring`.
//!   And the pairs beside the two criteria: the plane through the centre
//!   leaning 10°, short of the two circles, half the ring; the plane leaning
//!   30° 1 off the centre along its normal, which no arithmetic here
//!   measures, so declined; the bore at x = 4.2, still clear of the inner
//!   wall, the ring less the bore by the quadrature at that x; the bore at
//!   x = 3.9, which crosses the inner wall, and the bore through (5, 0, 0)
//!   tilted 20° about x, square to nothing, declined —
//!   `the_ring_less_a_plane_short_of_the_two_circles_or_off_its_centre_or_a_bore_off_the_tube_s_middle_or_tilted_is_declined_or_of_the_arithmetic_s_volume`

mod step_reader;

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::brep::{self, Scale};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::soundness::{closed, enclosed, listed, uncrossed};
use larissa_solid::turning::{Axis, Straight, Turn};
use larissa_solid::{Body, Declined, Loop, step};

/// How far the matter a body holds may stand from what the arithmetic
/// leaves, as a share of it: the kernel's billionth.
const EXACT: f64 = 1e-9;

/// The drawing's tolerance, as a share of the reach of a body's own box,
/// over the area of its curved faces: `body/drawn.rs`'s, which no public
/// constant gives. #956's.
const DRAWN: f64 = 2e-4;

/// How far the circle turned into the ring stands from z: the torus's major
/// radius.
const MAJOR: f64 = 5.0;

/// The radius of the circle turned into the ring: the torus's minor radius.
const MINOR: f64 = 1.5;

/// The matter the ring holds, 2π² 5 1.5², as the issue writes it.
const RING: f64 = 222.066_099_024_510_58;

/// The radius of the bore along y.
const BORE: f64 = 0.5;

/// An outline with its runs, as the drawing hands it to the exact kernel.
fn exact(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

/// What a whole turn is drawn and turned with: the profile, the frame it is
/// drawn in, and the turn about the frame's second axis.
type Turning = (Profile<'static>, Frame, Turn);

/// `outline`, drawn in the plane through `origin` holding `away` and
/// `along`, read by the drawing at `sampled`, turned whole about the line
/// through `origin` along `along`.
fn turning(
    outline: Contour,
    sampled: Vec<DVec2>,
    origin: DVec3,
    along: DVec3,
    away: DVec3,
) -> Turning {
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(Box::leak(sampled.into_boxed_slice())),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let frame = Frame {
        origin,
        u: away,
        v: along,
    };
    let along_v = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let turn = Turn::of(along_v, TAU, 0.0, &profile);
    (profile, frame, turn)
}

/// A whole circle of `radius` about `center`, and 32 points of it.
fn circle(center: DVec2, radius: f64) -> (Contour, Vec<DVec2>) {
    let outline = Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    };
    let sampled = (0..32)
        .map(|step| center + DVec2::from_angle(TAU * f64::from(step) / 32.0) * radius)
        .collect();
    (outline, sampled)
}

/// The ring: the circle of [`MINOR`] about (5, 0) in the plane y = 0,
/// turned whole about z.
fn ring_turning() -> Turning {
    let (outline, sampled) = circle(DVec2::new(MAJOR, 0.0), MINOR);
    turning(outline, sampled, DVec3::ZERO, DVec3::Z, DVec3::X)
}

/// `turning` turned, a tool of `part`.
fn turned(part: &Body, (profile, frame, turn): Turning) -> Body {
    part.tool_turned(&profile, frame, &turn)
        .expect("the exact kernel turns it")
}

/// The ring, as the part it is the first step of.
fn ring_about_z() -> Body {
    turned(&Body::default(), ring_turning())
}

/// What a raise is drawn and raised with: the outline, the frame it is drawn
/// in, and its travel, square to the frame.
type Raising = (Contour, Frame, DVec3);

/// `raising` raised, a tool of `part`.
fn raised(part: &Body, (outline, frame, travel): Raising) -> Body {
    part.tool_raised(&exact(outline), frame, travel)
        .expect("the exact kernel raises it")
}

/// A bore of [`BORE`] about the line x = 5, z = 0, from y = −10 to 10: it
/// runs along the tube, tangent to its core circle at (5, 0, 0), and leaves
/// it through its outer wall within 4.7 of y = 0.
fn bore_raising() -> Raising {
    bore_at(MAJOR)
}

/// A bore of [`BORE`] about the line `x`, z = 0, from y = −10 to 10.
fn bore_at(x: f64) -> Raising {
    let (disc, _) = circle(DVec2::new(0.0, x), BORE);
    let frame = Frame {
        origin: DVec3::Y * -10.0,
        u: DVec3::Z,
        v: DVec3::X,
    };
    (disc, frame, DVec3::Y * 20.0)
}

/// A bore of [`BORE`] through the middle of the tube at (5, 0, 0), its axis
/// y tilted 20° about x towards z, 10 either way of that point.
fn bore_tilted_20_degrees_about_x() -> Raising {
    let (sin, cos) = 20f64.to_radians().sin_cos();
    let axis = DVec3::new(0.0, cos, sin);
    let (disc, _) = circle(DVec2::ZERO, BORE);
    let frame = Frame {
        origin: DVec3::new(MAJOR, 0.0, 0.0) - axis * 10.0,
        u: DVec3::X,
        v: axis.cross(DVec3::X),
    };
    (disc, frame, axis * 20.0)
}

/// The bore, a tool of `part`.
fn bore_along_y(part: &Body) -> Body {
    raised(part, bore_raising())
}

/// The normal of the plane through the origin leaning 30° from z towards x.
fn leaning_30_degrees() -> DVec3 {
    leaning(30.0)
}

/// The normal of a plane leaning `degrees` from z towards x.
fn leaning(degrees: f64) -> DVec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    DVec3::new(sin, 0.0, cos)
}

/// A block whose top is the plane through the origin square to `top`: 20
/// deep under it and 20 either side of `top`'s line, it holds all the ring
/// below the plane, the ring reaching 6.5 from the origin at the most.
fn block_raising(top: DVec3) -> Raising {
    slab_raising(top, 0.0, 20.0, 20.0)
}

/// A block whose top is the plane square to `top` and `lift` along it from
/// the origin: `depth` deep under it and `half` either side of `top`'s line
/// through the origin, `top` leaning in the plane of x and z.
fn slab_raising(top: DVec3, lift: f64, half: f64, depth: f64) -> Raising {
    let up = top.normalize();
    let across = DVec3::Y;
    let frame = Frame {
        origin: up * lift,
        u: across,
        v: -up.cross(across),
    };
    (
        Contour::rectangle(DVec2::splat(-half), DVec2::splat(half)),
        frame,
        -up * depth,
    )
}

/// The block under the plane leaning `top`, a tool of `part`.
fn block_under(part: &Body, top: DVec3) -> Body {
    raised(part, block_raising(top))
}

/// The bodies of the first two criteria, each with what it is.
fn the_two_cuts() -> [(&'static str, Body); 2] {
    let ring = ring_about_z();
    let bored = ring
        .difference(&bore_along_y(&ring))
        .unwrap_or_else(|declined| panic!("{BORED}: declined, {declined:?}"));
    let cut = ring
        .difference(&block_under(&ring, leaning_30_degrees()))
        .unwrap_or_else(|declined| panic!("{CUT}: declined, {declined:?}"));
    [(BORED, bored), (CUT, cut)]
}

/// The first criterion's body.
const BORED: &str = "the ring bored along y through its tube at x = 5";

/// The second criterion's body.
const CUT: &str = "the ring less the block whose top leans 30° from z through its centre";

/// A turn as the exact kernel's own solid: the step a part takes, taken
/// one level down, where the solid hands out its listing. The part being
/// empty, its reach is the kernel's least, 1.
fn solid_turned((profile, frame, turn): Turning) -> brep::Body {
    let (outline, holes) = profile.exact.as_ref().expect("an exact profile");
    let straight =
        Straight::of(outline, holes, frame, &turn, 1.0).expect("the profile lies along its axis");
    brep::Body::turned(&straight, frame, &turn).expect("the kernel turns it")
}

/// A raise as the exact kernel's own solid.
fn solid_raised((outline, frame, travel): Raising) -> brep::Body {
    brep::Body::raised(&outline, &[], frame, travel).expect("the kernel raises it")
}

/// A ball of `radius` about `center`: a half disc turned whole about the
/// line through `center` along z.
fn ball_turning(center: DVec3, radius: f64) -> Turning {
    let half = Contour {
        corners: vec![DVec2::new(0.0, -radius), DVec2::new(0.0, radius)],
        runs: vec![
            Run::Round {
                center: DVec2::ZERO,
                turn: PI,
            },
            Run::Straight,
        ],
    };
    let sampled = (0..=32)
        .map(|step| DVec2::from_angle(-PI / 2.0 + PI * f64::from(step) / 32.0) * radius)
        .collect();
    turning(half, sampled, center, DVec3::Z, DVec3::X)
}

/// A ring of major radius 5 and minor radius 1 about x, through the origin:
/// its core circle, in the plane x = 0, crosses the ring's at (0, ±5, 0).
fn ring_about_x_turning() -> Turning {
    let (outline, sampled) = circle(DVec2::new(MAJOR, 0.0), 1.0);
    turning(outline, sampled, DVec3::ZERO, DVec3::X, DVec3::Y)
}

/// A cone about the line x = 5, z = 0, from y = −10, 0.8 wide, to y = 10,
/// 0.3 wide: like the bore, it runs along the tube and leaves it through its
/// outer wall either side.
fn cone_along_y_turning() -> Turning {
    let corners = vec![
        DVec2::new(0.0, -10.0),
        DVec2::new(0.8, -10.0),
        DVec2::new(0.3, 10.0),
        DVec2::new(0.0, 10.0),
    ];
    let outline = Contour {
        corners: corners.clone(),
        runs: vec![Run::Straight; 4],
    };
    turning(
        outline,
        corners,
        DVec3::new(MAJOR, 0.0, 0.0),
        DVec3::Y,
        DVec3::X,
    )
}

/// The matter the bore about the line `x`, z = 0, takes from the ring, by a
/// quadrature of `along` steps across the bore's radius and `round` about
/// its axis.
///
/// The bore's line through (x + u, 0, w), u² + w² ≤ b², stays in the ring
/// while √((x + u)² + y²) ≤ 5 + √(r² − w²): it enters and leaves through
/// the tube's outer wall and never nears its inner one, x + u ≥ x − 0.5
/// lying beyond 5 − √(r² − w²) ≤ 3.59 for an `x` of 4.2 or more. So it runs
/// 2√((5 + √(r² − w²))² − (x + u)²) inside, and the bore takes that summed
/// over its disc: in polar coordinates about the bore's axis, Simpson's rule
/// across the radius and the trapezoid rule round, which is exact to
/// rounding on a smooth periodic integrand.
fn bore_by_quadrature(x: f64, along: u32, round: u32) -> f64 {
    let inside = |u: f64, w: f64| {
        let outer = MAJOR + (MINOR * MINOR - w * w).sqrt();
        2.0 * (outer * outer - (x + u) * (x + u)).sqrt()
    };
    let step = BORE / f64::from(along);
    let about = TAU / f64::from(round);
    (0..=along)
        .map(|at| {
            let radius = step * f64::from(at);
            let weight = if at == 0 || at == along {
                1.0
            } else if at % 2 == 1 {
                4.0
            } else {
                2.0
            };
            let around: f64 = (0..round)
                .map(|turn| {
                    let (sin, cos) = (about * f64::from(turn)).sin_cos();
                    inside(radius * cos, radius * sin)
                })
                .sum();
            weight * around * about * radius
        })
        .sum::<f64>()
        * step
        / 3.0
}

/// What the bore takes from the ring, about 6.442052546177, and the
/// quadrature's own error: how far it moves from half as many steps either
/// way.
fn bore_in_the_ring() -> (f64, f64) {
    bore_in_the_ring_at(MAJOR)
}

/// What the bore about the line `x`, z = 0, takes from the ring, and the
/// quadrature's own error.
fn bore_in_the_ring_at(x: f64) -> (f64, f64) {
    let fine = bore_by_quadrature(x, 1 << 9, 1 << 6);
    let coarse = bore_by_quadrature(x, 1 << 8, 1 << 5);
    (fine, (fine - coarse).abs())
}

/// The area the bored ring's curved faces have at most: the whole torus,
/// 4π² R r, and the bore's wall as long as its longest line in the ring,
/// 2√((R + r)² − (R − b)²).
fn bored_curved() -> f64 {
    4.0 * PI * PI * MAJOR * MINOR
        + TAU * BORE * 2.0 * ((MAJOR + MINOR).powi(2) - (MAJOR - BORE).powi(2)).sqrt()
}

/// Holds that a body is exact, holds `kept` to the kernel's billionth
/// widened by `measured`, the error of the arithmetic that gave `kept`, and
/// that its triangles are closed, uncrossed and enclose that within what
/// the drawing promises over its curved faces, `curved` at most: each
/// triangle within the drawing's tolerance of its face, at the reach of the
/// body's own box. #956's, with the arithmetic's error.
fn built_and_drawn(body: &Body, kept: f64, measured: f64, curved: f64, what: &str) {
    let allowed = EXACT * kept + measured;
    assert!(
        body.is_exact() && (body.volume() - kept).abs() <= allowed,
        "{what}: holds {}, where the arithmetic leaves {kept} give or take {allowed}",
        body.volume()
    );
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    let (low, high) = body.bounds().expect("a body has a box");
    let reach = Scale::of(low.abs().max(high.abs()).max_element()).reach();
    let promised = DRAWN * reach * curved;
    let enclosed = enclosed(&triangles);
    assert!(
        (enclosed - kept).abs() <= promised,
        "{what}: its triangles enclose {enclosed}, where it holds {kept}, more than the \
         {promised} the drawing's tolerance gives"
    );
}

/// The kernel's widest tolerance at the body's reach, in millimetres, the
/// body drawn in millimetres: what the kernel lets a surface move by, and so
/// what a file of it may declare. #581's.
fn kernel_tolerance(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    let reach = low.abs().max(high.abs()).max_element();
    Scale::HAIR * Scale::of(reach).eps()
}

/// `text`, the body written in millimetres, read back as one closed solid
/// whose loops lie on their faces within the tolerance the file declares,
/// that tolerance no wider than the kernel's, the file in millimetres, and
/// the matter its entities enclose the kernel's — within the tolerance
/// times the area, which is all a surface moved by the tolerance can
/// change. #581's.
fn reads_back_exact(body: &Body, text: &str, what: &str) {
    let solid = step_reader::read(text)
        .unwrap_or_else(|fault| panic!("{what}: the file does not read back, {fault}"));
    let tolerance = kernel_tolerance(body);
    assert!(
        solid.uncertainty <= tolerance * (1.0 + 1e-12),
        "{what}: the file declares points one under {} mm, the kernel only under {tolerance} mm",
        solid.uncertainty
    );
    assert!(
        solid.worst <= solid.uncertainty,
        "{what}: a loop stands {} off its face or its edge, the file's tolerance is {}",
        solid.worst,
        solid.uncertainty
    );
    assert_eq!(
        solid.metres_per_unit, 1e-3,
        "{what}: the file is not in millimetres"
    );
    let kernel = body.volume();
    assert!(
        (solid.volume - kernel).abs() <= tolerance * solid.area * (1.0 + 1e-12),
        "{what}: the file encloses {} mm³, the kernel {kernel} mm³ — {} apart, {} allowed",
        solid.volume,
        (solid.volume - kernel).abs(),
        tolerance * solid.area
    );
}

/// What a step left, held to never being a wrong body: nothing when it is
/// a decline the kernel gives its reason for, `Unsupported` or `Undrawn`,
/// or a body built exact and holding `kept`, where it is given, to the
/// kernel's billionth widened by the error of the arithmetic that gave it;
/// what went wrong otherwise.
fn wrong_body(step: Result<Body, Declined>, kept: Option<(f64, f64)>) -> Option<String> {
    match (step, kept) {
        (Err(Declined::Unsupported | Declined::Undrawn), _) => None,
        (Err(declined), _) => Some(format!("declined {declined:?}")),
        (Ok(body), None) => Some(format!(
            "built, holding {}, which no arithmetic here measures",
            body.volume()
        )),
        (Ok(body), Some((kept, measured))) => {
            let off = (body.volume() - kept).abs();
            (!body.is_exact() || off > EXACT * kept + measured).then(|| {
                format!(
                    "built, exact {}, holding {}, where the arithmetic leaves {kept}: {:e} of it \
                     apart",
                    body.is_exact(),
                    body.volume(),
                    off / kept
                )
            })
        }
    }
}

#[test]
fn a_ring_bored_along_y_through_its_tube_is_built_sound_and_holds_the_ring_less_what_a_quadrature_says_the_bore_takes()
 {
    let ring = ring_about_z();
    assert!(
        (ring.volume() - RING).abs() <= EXACT * RING,
        "the ring holds {}, where 2π² 5 1.5² is {RING}",
        ring.volume()
    );
    let what = BORED;

    let bored = ring
        .difference(&bore_along_y(&ring))
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

    let (bore, error) = bore_in_the_ring();
    built_and_drawn(&bored, RING - bore, error, bored_curved(), what);
}

#[test]
fn a_ring_less_a_block_whose_top_leans_30_degrees_through_its_centre_is_built_sound_and_holds_half_the_ring()
 {
    let ring = ring_about_z();
    let what = CUT;

    let cut = ring
        .difference(&block_under(&ring, leaning_30_degrees()))
        .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

    built_and_drawn(&cut, RING / 2.0, 0.0, 2.0 * PI * PI * MAJOR * MINOR, what);
}

#[test]
fn a_ring_bored_along_y_or_cut_at_a_slant_through_its_centre_is_listed_sound_on_its_geometry() {
    let ring = solid_turned(ring_turning());
    let tools = [
        solid_raised(bore_raising()),
        solid_raised(block_raising(leaning_30_degrees())),
    ];
    for ((what, part), tool) in the_two_cuts().into_iter().zip(tools) {
        let cut = ring
            .cut_by(&tool)
            .unwrap_or_else(|declined| panic!("{what}: declined, {declined:?}"));

        assert_eq!(
            listed(&cut.listing(), cut.scale().reach()),
            Ok(()),
            "{what}: listed sound"
        );
        assert!(
            (cut.volume() - part.volume()).abs() <= EXACT * part.volume(),
            "{what}: the kernel's solid holds {}, the part {}",
            cut.volume(),
            part.volume()
        );
    }
}

#[test]
fn a_ring_bored_along_y_or_cut_at_a_slant_through_its_centre_written_to_step_reads_back_as_one_closed_solid_of_its_volume()
 {
    for (what, body) in the_two_cuts() {
        let text = step::of(&body, 1.0)
            .unwrap_or_else(|unwritten| panic!("{what}: not written, {unwritten:?}"));

        reads_back_exact(&body, &text, what);
        assert!(
            text.contains("TOROIDAL_SURFACE"),
            "{what}: the ring's face is written on its torus"
        );
    }
}

#[test]
fn a_ring_cut_by_or_joined_to_a_ball_off_its_axis_another_ring_or_a_cone_of_another_axis_is_declined_as_unsupported()
 {
    let ring = ring_about_z();
    let tools = [
        (
            "a ball of 1 about (5, 0, 1.5), on the top of the tube",
            ball_turning(DVec3::new(MAJOR, 0.0, MINOR), 1.0),
        ),
        (
            "a ring of 5 and 1 about x, its tube through the ring's at (0, ±5, 0)",
            ring_about_x_turning(),
        ),
        (
            "a cone about x = 5, z = 0, from 0.8 wide at y = −10 to 0.3 at y = 10",
            cone_along_y_turning(),
        ),
    ];
    let mut built = Vec::new();
    for (tool_is, turning) in tools {
        let tool = turned(&ring, turning);
        for (step, result) in [
            ("less", ring.difference(&tool)),
            ("joined to", ring.union(&tool)),
        ] {
            match result {
                Err(Declined::Unsupported) => {}
                Err(declined) => built.push(format!("the ring {step} {tool_is}: {declined:?}")),
                Ok(body) => built.push(format!(
                    "the ring {step} {tool_is}: built, holding {}",
                    body.volume()
                )),
            }
        }
    }
    assert!(
        built.is_empty(),
        "a pair the issue leaves out is no longer declined Unsupported: {built:#?}"
    );
}

#[test]
fn the_block_under_a_plane_leaning_30_degrees_through_the_ring_s_centre_less_the_ring_is_declined_or_holds_the_block_less_half_the_ring()
 {
    let block = raised(
        &Body::default(),
        slab_raising(leaning_30_degrees(), 0.0, 7.0, 8.0),
    );
    let ring = turned(&block, ring_turning());

    let wrong = wrong_body(
        block.difference(&ring),
        Some((14.0 * 14.0 * 8.0 - RING / 2.0, 0.0)),
    );

    assert_eq!(
        wrong, None,
        "the block 14 by 14 and 8 deep under the plane leaning 30° through the ring's centre, \
         less the ring"
    );
}

#[test]
fn the_ring_less_a_block_leaning_through_its_centre_just_past_the_angle_of_its_two_circles_is_declined_or_holds_half_the_ring()
 {
    let ring = ring_about_z();

    let wrong: Vec<String> = [17.47, 17.5, 17.6, 18.0, 19.0, 20.0]
        .into_iter()
        .filter_map(|degrees| {
            let cut = ring.difference(&block_under(&ring, leaning(degrees)));
            wrong_body(cut, Some((RING / 2.0, 0.0)))
                .map(|wrong| format!("leaning {degrees}°: {wrong}"))
        })
        .collect();

    assert!(
        wrong.is_empty(),
        "the ring less the block whose top leans through its centre just past the two circles' \
         17.46°: {wrong:#?}"
    );
}

#[test]
fn the_ring_less_a_plane_short_of_the_two_circles_or_off_its_centre_or_a_bore_off_the_tube_s_middle_or_tilted_is_declined_or_of_the_arithmetic_s_volume()
 {
    let ring = ring_about_z();
    let (bore, error) = bore_in_the_ring_at(4.2);
    let steps = [
        (
            "the block whose top leans 10° through the centre",
            block_raising(leaning(10.0)),
            Some((RING / 2.0, 0.0)),
        ),
        (
            "the block whose top leans 30° 1 off the centre along its normal",
            slab_raising(leaning_30_degrees(), 1.0, 20.0, 20.0),
            None,
        ),
        (
            "the bore along y at x = 4.2",
            bore_at(4.2),
            Some((RING - bore, error)),
        ),
        (
            "the bore along y at x = 3.9, through the inner wall",
            bore_at(3.9),
            None,
        ),
        (
            "the bore through (5, 0, 0) tilted 20° about x",
            bore_tilted_20_degrees_about_x(),
            None,
        ),
    ];

    let wrong: Vec<String> = steps
        .into_iter()
        .filter_map(|(tool_is, raising, kept)| {
            wrong_body(ring.difference(&raised(&ring, raising)), kept)
                .map(|wrong| format!("the ring less {tool_is}: {wrong}"))
        })
        .collect();

    assert!(
        wrong.is_empty(),
        "a pair beside the two criteria is a wrong body: {wrong:#?}"
    );
}
