//! An STL file read into a mesh body: the triangles the file holds, binary or
//! clear text, kept as they are — spanning a box and enclosing a volume, and
//! never turned into the exact kernel's faces.
//!
//! Closes #1186 — the kernel's half of each criterion. Opening a file from
//! the start screen and the open dialog, the units asked once on opening, the
//! alert itself and the message a refused file is told with are the
//! interface's, and are transcribed beside their tests in `larissa_part` and
//! `larissa_app`.
//! - A part exported to STL and imported back has the same bounding box, and a
//!   volume within the export's fineness — a block, a bored cylinder and a
//!   cone written by `stl::of` at each of the export's levels and read back by
//!   `stl::read` span the part's box, never past it and short of it by no more
//!   than the level's gap where a round wall stands at its edge, and enclose
//!   the part's volume within the gap times its area —
//!   `a_part_written_to_stl_and_read_back_spans_its_box_and_encloses_its_volume_within_the_gap`
//! - An open mesh shows the alert — no test: held in three files, each
//!   carrying this bullet beside its tests: whether a mesh read is closed, the
//!   kernel's half, in
//!   `crates/solid/tests/an_open_mesh_is_told_from_a_closed_one.rs`; the part
//!   document's in `crates/part/tests/an_stl_file_opens_as_a_reference_part.rs`;
//!   the alert itself in `crates/app/tests/importing_an_stl_file.rs`
//! - A file with a corrupt header is refused with a named error — no test:
//!   held in `crates/solid/tests/a_corrupt_stl_file_is_refused_by_name.rs`,
//!   which carries this bullet beside its tests, one named case for each way
//!   a file comes corrupt; the message the user reads is `larissa_app`'s
//! - from the issue's "What it does", STL carries no unit and the one chosen
//!   on opening is the one read in: a part drawn in units of 2.5 mm, written
//!   in millimetres, reads back in its own units when opened in them, and 2.5
//!   times as large when opened in millimetres —
//!   `a_part_drawn_in_units_of_two_and_a_half_millimetres_reads_back_in_its_own_units`
//! - from the issue's "What it does", a `.stl` file is binary or ASCII: the
//!   same triangles written as clear text read as they do in binary —
//!   `a_clear_text_stl_reads_as_the_same_triangles_as_its_binary_form`
//! - found in review: clear text another program writes reads as its
//!   triangles, rather than being refused by a count it never had — its name
//!   written in Latin-1, the name line being skipped —
//!   `a_clear_text_named_in_latin_1_reads_as_its_triangles`; its keywords in
//!   capitals — `a_clear_text_written_in_capitals_reads_as_the_same_triangles`;
//!   its lines ended the Windows way —
//!   `a_clear_text_with_windows_line_ends_reads_as_the_same_triangles`
//! - found in review: nothing after the first `endsolid` is dropped — a clear
//!   text of two solids reads the facets of both, in order —
//!   `a_clear_text_of_two_solids_reads_the_facets_of_both_in_order`; and words
//!   after the last `endsolid` that open no solid are refused by their line
//!   rather than read past —
//!   `words_after_the_last_endsolid_that_open_no_solid_are_refused_by_their_line`
//! - found in review: a mesh read from STL is written again as exactly its
//!   triangles, whatever the level asked, where it was refused at every level —
//!   `a_mesh_read_from_stl_is_written_again_as_exactly_its_triangles_whatever_the_gap`;
//!   in millimetres, from the unit it was opened in —
//!   `a_mesh_opened_in_units_of_two_and_a_half_millimetres_is_written_again_in_millimetres`
//! - found by the criteria check, the issue's "sectioned": a mesh behind a
//!   plane at mid-height ends at the plane and stays a mesh, and what stands in
//!   front of it starts there —
//!   `a_mesh_behind_a_plane_at_mid_height_ends_at_the_plane_and_stays_a_mesh`;
//!   a plane that misses the mesh leaves it whole on one side and nothing on
//!   the other — `a_plane_that_misses_a_mesh_leaves_it_whole_or_takes_it_all`

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3, Vec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop, stl};

/// The export's coarse, normal and fine levels, in millimetres.
const LEVELS: [f64; 3] = [0.1, 0.02, 0.005];

const GROUND: Frame = Frame {
    origin: DVec3::ZERO,
    u: DVec3::X,
    v: DVec3::Y,
};

fn exact(outline: Contour) -> Profile<'static> {
    Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    }
}

fn disc(center: DVec2, radius: f64) -> Contour {
    Contour {
        corners: vec![center + DVec2::X * radius],
        runs: vec![Run::Round { center, turn: TAU }],
    }
}

fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    Body::default()
        .tool_raised(&exact(outline), frame, frame.normal() * height)
        .expect("the exact kernel raises it")
}

fn on_a_part(tool: Body) -> Body {
    Body::default()
        .union(&tool)
        .expect("the part takes the tool")
}

/// 30 by 20 by 10.
fn block() -> Body {
    on_a_part(raised(
        Contour::rectangle(DVec2::ZERO, DVec2::new(30.0, 20.0)),
        GROUND,
        10.0,
    ))
}

/// A cylinder of radius 20 standing from 0 to 10, bored through on its axis
/// with a radius of 5.
fn bored_cylinder() -> Body {
    let below = Frame {
        origin: DVec3::NEG_Z,
        ..GROUND
    };
    on_a_part(raised(disc(DVec2::ZERO, 20.0), GROUND, 10.0))
        .difference(&raised(disc(DVec2::ZERO, 5.0), below, 12.0))
        .expect("the exact kernel bores it")
}

/// A cone of radius 10 and height 20, turned about the sketch's Y axis.
fn cone() -> Body {
    let corners: &'static [DVec2] = Box::leak(Box::new([
        DVec2::new(0.0, 0.0),
        DVec2::new(10.0, 0.0),
        DVec2::new(0.0, 20.0),
    ]));
    let triangles: &'static [[DVec2; 3]] =
        Box::leak(Box::new([[corners[0], corners[1], corners[2]]]));
    let profile = Profile {
        exact: Some((Contour::straight(corners.to_vec()), Vec::new())),
        sampled: Loop::straight(corners),
        sampled_holes: Vec::new(),
        triangles,
    };
    let about_y = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    on_a_part(
        Body::default()
            .tool_turned(&profile, GROUND, &Turn::of(about_y, TAU, 1e-4, &profile))
            .expect("the exact kernel turns it"),
    )
}

/// A part, how much surface it has, and whether a round wall stands at the
/// edge of its box, where the chords of the triangles may fall short of it.
struct Case {
    name: &'static str,
    body: Body,
    area: f64,
    rounded: bool,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "block",
            body: block(),
            area: 2.0 * (30.0 * 20.0 + 30.0 * 10.0 + 20.0 * 10.0),
            rounded: false,
        },
        Case {
            name: "bored cylinder",
            body: bored_cylinder(),
            area: 2.0 * PI * (400.0 - 25.0) + TAU * 20.0 * 10.0 + TAU * 5.0 * 10.0,
            rounded: true,
        },
        Case {
            name: "cone",
            body: cone(),
            area: PI * 100.0 + PI * 10.0 * 500f64.sqrt(),
            rounded: true,
        },
    ]
}

/// What rounding every number of the file to an `f32` may move a corner by,
/// in a box reaching from `low` to `high`.
fn rounding((low, high): (DVec3, DVec3)) -> f64 {
    4.0 * f64::from(f32::EPSILON) * low.abs().max(high.abs()).max_element()
}

/// Whether the box read lies inside the part's, give or take `slack`, and
/// falls short of it on no side by more than `short`.
fn spans(read: (DVec3, DVec3), part: (DVec3, DVec3), short: f64, slack: f64) -> bool {
    let (inside_low, inside_high) = (read.0 - part.0, part.1 - read.1);
    inside_low.min_element() >= -slack
        && inside_high.min_element() >= -slack
        && inside_low.max_element() <= short + slack
        && inside_high.max_element() <= short + slack
}

#[test]
fn a_part_written_to_stl_and_read_back_spans_its_box_and_encloses_its_volume_within_the_gap() {
    for case in cases() {
        let part = case.body.bounds().expect("the part holds matter");
        let volume = case.body.volume();
        let slack = rounding(part);
        for gap in LEVELS {
            let bytes = stl::of(&case.body, gap, 1.0).expect("the part is written");
            let read = stl::read(&bytes, 1.0).expect("the file the export wrote is read");

            let spanned = read.bounds().expect("the file read holds triangles");
            let short = if case.rounded { gap } else { 0.0 };
            assert!(
                spans(spanned, part, short, slack),
                "the {} written at {gap} mm reads back spanning {:?}, the part {part:?}, \
                 which it may fall short of by {short} mm",
                case.name,
                spanned,
            );
            assert!(
                (read.volume() - volume).abs() <= gap * case.area + 1e-6 * volume,
                "the {} written at {gap} mm reads back enclosing {}, the part {volume}, \
                 within {gap} × {}",
                case.name,
                read.volume(),
                case.area,
            );
        }
    }
}

#[test]
fn a_part_drawn_in_units_of_two_and_a_half_millimetres_reads_back_in_its_own_units() {
    let body = bored_cylinder();
    let (gap, millimetres_per_unit) = (0.02, 2.5);
    let part = body.bounds().expect("the part holds matter");
    let bytes = stl::of(&body, gap, millimetres_per_unit).expect("the part is written");

    let in_its_units = stl::read(&bytes, millimetres_per_unit).expect("the file is read");
    let in_millimetres = stl::read(&bytes, 1.0).expect("the file is read");

    let spanned = in_its_units
        .bounds()
        .expect("the file read holds triangles");
    assert!(
        spans(spanned, part, gap / millimetres_per_unit, rounding(part)),
        "opened in units of 2.5 mm the file spans {spanned:?}, the part {part:?}",
    );
    let volume = body.volume();
    let area = 2.0 * PI * (400.0 - 25.0) + TAU * 20.0 * 10.0 + TAU * 5.0 * 10.0;
    assert!(
        (in_its_units.volume() - volume).abs() <= gap / millimetres_per_unit * area + 1e-6 * volume,
        "opened in units of 2.5 mm the file encloses {}, the part {volume}",
        in_its_units.volume(),
    );
    let (low, high) = spanned;
    let in_millimetres_spanned = in_millimetres
        .bounds()
        .expect("the file read holds triangles");
    assert!(
        spans(
            in_millimetres_spanned,
            (low * millimetres_per_unit, high * millimetres_per_unit),
            0.0,
            rounding(in_millimetres_spanned),
        ),
        "opened in millimetres the file spans {in_millimetres_spanned:?}, \
         2.5 times what it spans in its units: {:?}",
        (low * millimetres_per_unit, high * millimetres_per_unit),
    );
}

/// A tetrahedron with its right angle at (-7.25, 2.5, 0.75) and its legs 10,
/// 20 and 30 long along the axes, its faces turned outwards, every number of
/// it exact in an `f32`.
const TETRAHEDRON: [[[f32; 3]; 3]; 4] = [
    [[-7.25, 2.5, 0.75], [-7.25, 22.5, 0.75], [2.75, 2.5, 0.75]],
    [[-7.25, 2.5, 0.75], [2.75, 2.5, 0.75], [-7.25, 2.5, 30.75]],
    [[-7.25, 2.5, 0.75], [-7.25, 2.5, 30.75], [-7.25, 22.5, 0.75]],
    [[2.75, 2.5, 0.75], [-7.25, 22.5, 0.75], [-7.25, 2.5, 30.75]],
];

/// The tetrahedron as a binary STL, the way any exporter writes one.
fn tetrahedron_in_binary() -> Vec<u8> {
    let mut bytes = b"a tetrahedron written by hand".to_vec();
    bytes.resize(80, 0);
    bytes.extend_from_slice(&(TETRAHEDRON.len() as u32).to_le_bytes());
    for corners in TETRAHEDRON {
        let [a, b, c] = corners.map(Vec3::from_array);
        let normal = (b - a).cross(c - a).normalize();
        for vector in [normal, a, b, c] {
            for number in vector.to_array() {
                bytes.extend_from_slice(&number.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&[0, 0]);
    }
    bytes
}

/// The tetrahedron as a clear text STL, its numbers written the way most
/// exporters write them, six decimals and an exponent.
const TETRAHEDRON_IN_CLEAR_TEXT: &str = "\
solid tetrahedron
  facet normal 0.000000e+00 0.000000e+00 -1.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
    endloop
  endfacet
  facet normal 0.000000e+00 -1.000000e+00 0.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
    endloop
  endfacet
  facet normal -1.000000e+00 0.000000e+00 0.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
    endloop
  endfacet
  facet normal 8.571429e-01 4.285714e-01 2.857143e-01
    outer loop
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
    endloop
  endfacet
endsolid tetrahedron
";

#[test]
fn a_clear_text_stl_reads_as_the_same_triangles_as_its_binary_form() {
    let written: Vec<[DVec3; 3]> = TETRAHEDRON
        .iter()
        .map(|corners| corners.map(|corner| Vec3::from_array(corner).as_dvec3()))
        .collect();

    let binary = stl::read(&tetrahedron_in_binary(), 1.0).expect("the binary file is read");
    let clear_text =
        stl::read(TETRAHEDRON_IN_CLEAR_TEXT.as_bytes(), 1.0).expect("the clear text is read");

    assert_eq!(
        binary.triangles(),
        written,
        "the binary file reads as other triangles than it holds"
    );
    assert_eq!(
        clear_text.triangles(),
        written,
        "the clear text reads as other triangles than its binary form holds"
    );
    assert!(
        (clear_text.volume() - 1000.0).abs() < 1e-9,
        "the tetrahedron of legs 10, 20 and 30 encloses 1000, the clear text {}",
        clear_text.volume(),
    );
}

/// The tetrahedron's triangles as the file holds them.
fn tetrahedron() -> Vec<[DVec3; 3]> {
    TETRAHEDRON
        .iter()
        .map(|corners| corners.map(|corner| Vec3::from_array(corner).as_dvec3()))
        .collect()
}

/// The triangles `bytes` read as, in millimetres, or the case they are
/// refused by.
fn read_from(bytes: &[u8]) -> Result<Vec<[DVec3; 3]>, stl::Unread> {
    stl::read(bytes, 1.0).map(|mesh| mesh.triangles())
}

/// The tetrahedron's clear text, its lines numbered from 1 in `from..=to`.
fn lines_of_the_clear_text(from: usize, to: usize) -> String {
    TETRAHEDRON_IN_CLEAR_TEXT
        .lines()
        .skip(from - 1)
        .take(to + 1 - from)
        .map(|line| format!("{line}\n"))
        .collect()
}

#[test]
fn a_clear_text_named_in_latin_1_reads_as_its_triangles() {
    let mut bytes = b"solid Pi\xE8ce1\n".to_vec();
    bytes.extend_from_slice(lines_of_the_clear_text(2, 29).as_bytes());
    bytes.extend_from_slice(b"endsolid Pi\xE8ce1\n");

    assert_eq!(
        read_from(&bytes),
        Ok(tetrahedron()),
        "a clear text whose name is written in Latin-1 does not read as its triangles"
    );
}

#[test]
fn a_clear_text_written_in_capitals_reads_as_the_same_triangles() {
    let in_capitals = TETRAHEDRON_IN_CLEAR_TEXT.to_uppercase();

    assert_eq!(
        read_from(in_capitals.as_bytes()),
        Ok(tetrahedron()),
        "SOLID, FACET NORMAL, OUTER LOOP, VERTEX, ENDLOOP, ENDFACET and ENDSOLID do not read \
         as their lower-case words"
    );
}

#[test]
fn a_clear_text_with_windows_line_ends_reads_as_the_same_triangles() {
    let with_windows_ends = TETRAHEDRON_IN_CLEAR_TEXT.replace('\n', "\r\n");

    assert_eq!(
        read_from(with_windows_ends.as_bytes()),
        Ok(tetrahedron()),
        "lines ended by a carriage return and a line feed do not read as the same triangles"
    );
}

#[test]
fn a_clear_text_of_two_solids_reads_the_facets_of_both_in_order() {
    let two_solids = format!(
        "solid first\n{}endsolid first\nsolid second\n{}endsolid second\n",
        lines_of_the_clear_text(2, 15),
        lines_of_the_clear_text(16, 29),
    );

    assert_eq!(
        read_from(two_solids.as_bytes()),
        Ok(tetrahedron()),
        "two solids of two facets each do not read as the four facets in order"
    );
}

#[test]
fn words_after_the_last_endsolid_that_open_no_solid_are_refused_by_their_line() {
    let trailed = format!("{TETRAHEDRON_IN_CLEAR_TEXT}\nwritten by hand\n");

    assert_eq!(
        read_from(trailed.as_bytes()),
        Err(stl::Unread::UnreadLine { line: 32 }),
        "words standing after the last endsolid, on line 32, are read past"
    );
}

#[test]
fn a_mesh_read_from_stl_is_written_again_as_exactly_its_triangles_whatever_the_gap() {
    let mut wrong = Vec::new();
    for (name, part) in [("block", block()), ("bored cylinder", bored_cylinder())] {
        let file = stl::of(&part, 0.02, 1.0).expect("the part is written");
        let mesh = stl::read(&file, 1.0).expect("the file is read");
        for gap in [1e-6, 0.005, 0.02, 0.1, 10.0] {
            match stl::of(&mesh, gap, 1.0) {
                Ok(again) => {
                    if read_from(&again) != Ok(mesh.triangles()) {
                        wrong.push(format!(
                            "the {name} written again at {gap} mm is other triangles"
                        ));
                    }
                }
                Err(_) => wrong.push(format!("the {name} is not written again at {gap} mm")),
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "a mesh read from STL is not written again as its triangles:\n  {}",
        wrong.join("\n  ")
    );
}

#[test]
fn a_mesh_opened_in_units_of_two_and_a_half_millimetres_is_written_again_in_millimetres() {
    let file = stl::of(&bored_cylinder(), 0.02, 1.0).expect("the part is written");
    let in_units = stl::read(&file, 2.5).expect("the file is read");

    let again = stl::of(&in_units, 0.02, 2.5).expect("the mesh is written again");

    assert_eq!(
        read_from(&again),
        read_from(&file),
        "a mesh opened in units of 2.5 mm is not written again in the millimetres it was read in"
    );
}

/// The area the triangles cover.
fn area(triangles: &[[DVec3; 3]]) -> f64 {
    triangles
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0)
        .sum()
}

#[test]
fn a_mesh_behind_a_plane_at_mid_height_ends_at_the_plane_and_stays_a_mesh() {
    let mesh = stl::read(
        &stl::of(&block(), 0.02, 1.0).expect("the block is written"),
        1.0,
    )
    .expect("the file is read");

    let behind = mesh.behind(DVec3::Z, 5.0);
    let in_front = mesh.in_front(DVec3::Z, 5.0);

    assert!(
        !behind.is_exact() && !in_front.is_exact(),
        "a mesh cut by a plane is turned into the exact kernel's faces"
    );
    let near = |one: DVec3, other: DVec3, by: f64| (one - other).abs().max_element() <= by;
    let (low, high) = behind.bounds().expect("matter stands behind mid-height");
    assert!(
        near(low, DVec3::ZERO, 1e-12) && near(high, DVec3::new(30.0, 20.0, 5.0), 1e-12),
        "the block behind z = 5 spans {low} to {high}"
    );
    let off_the_plane = 0.05;
    let (low, high) = in_front
        .bounds()
        .expect("matter stands in front of mid-height");
    assert!(
        near(low, DVec3::new(0.0, 0.0, 5.0), off_the_plane)
            && low.z >= 5.0
            && near(high, DVec3::new(30.0, 20.0, 10.0), 1e-12),
        "the block in front of z = 5 spans {low} to {high}"
    );
    let bottom_and_half_its_walls = 30.0 * 20.0 + 2.0 * (30.0 + 20.0) * 5.0;
    assert!(
        (area(&behind.triangles()) - bottom_and_half_its_walls).abs() <= 1e-9,
        "the block behind z = 5 keeps {} of its surface, not its bottom and half its walls, {}",
        area(&behind.triangles()),
        bottom_and_half_its_walls,
    );
}

#[test]
fn a_plane_that_misses_a_mesh_leaves_it_whole_or_takes_it_all() {
    let mesh = stl::read(
        &stl::of(&block(), 0.02, 1.0).expect("the block is written"),
        1.0,
    )
    .expect("the file is read");

    let above = 20.0;
    let below = -5.0;

    assert_eq!(
        mesh.behind(DVec3::Z, above).triangles(),
        mesh.triangles(),
        "the block behind a plane above it is not the whole block"
    );
    assert!(
        mesh.behind(DVec3::Z, below).is_empty(),
        "something of the block stands behind a plane below it"
    );
    assert_eq!(
        mesh.in_front(DVec3::Z, below).triangles(),
        mesh.triangles(),
        "the block in front of a plane below it is not the whole block"
    );
    assert!(
        mesh.in_front(DVec3::Z, above).is_empty(),
        "something of the block stands in front of a plane above it"
    );
}
