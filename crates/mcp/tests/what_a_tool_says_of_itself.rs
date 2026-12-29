//! What a model reads of a tool before it uses it, where a trial showed it was
//! left to guess.
//!
//! - `set_dimension` says a `projected_distance` is "the gap measured along
//!   that axis" —
//!   `a_projected_distance_is_said_to_be_measured_along_the_axis_named`
//! - `start_sketch` says of each plane how it lies, as `"xz": x along +x, y
//!   along +z, normal along -y`, read off the planes themselves —
//!   `each_plane_is_said_with_its_axes_and_its_normal`; and that a "negative
//!   distance" goes against the normal —
//!   `a_negative_distance_is_said_to_go_the_other_way`
//! - `set_dimension` says that the four angles of a line and an axis lie "about
//!   the middle of the line", those of two lines "where the two lines cross",
//!   and that a value the drawing already has "moves nothing" wherever it is
//!   written — `the_four_angles_of_two_lines_are_said_with_where_they_lie`
//! - `change_circular_pattern` says that with a new count "the angle between
//!   two copies stays" unless total_angle is given —
//!   `a_new_count_is_said_to_keep_the_angle_between_two_copies`
//! - `hold` says that "opening any part" lets go of what is held —
//!   `a_hold_is_said_to_end_when_a_part_is_opened`
//!
//! What the notes mean is in the instructions of the server, held by
//! `crates/app/tests/a_model_is_told_what_the_notes_mean.rs`.

use glam::DVec3;
use larissa_mcp::Command;
use larissa_sketch::WorkPlane;

fn said_of(tool: &str) -> String {
    let tool = Command::tools()
        .into_iter()
        .find(|listed| listed.name == tool)
        .unwrap_or_else(|| panic!("no tool {tool}"));
    let schema = serde_json::to_string(&tool.input_schema).expect("a schema is written");
    format!("{} {}", tool.description, schema.replace("\\\"", "\""))
}

fn way(direction: DVec3) -> &'static str {
    [
        (DVec3::X, "+x"),
        (DVec3::Y, "+y"),
        (DVec3::Z, "+z"),
        (DVec3::NEG_X, "-x"),
        (DVec3::NEG_Y, "-y"),
        (DVec3::NEG_Z, "-z"),
    ]
    .into_iter()
    .find(|(axis, _)| axis.distance(direction) < 1e-9)
    .expect("a plane of the origin lies along the axes")
    .1
}

#[test]
fn a_projected_distance_is_said_to_be_measured_along_the_axis_named() {
    let said = said_of("set_dimension");
    assert!(said.contains("the gap measured along that axis"), "{said}");
}

#[test]
fn each_plane_is_said_with_its_axes_and_its_normal() {
    let said = said_of("start_sketch");
    for (name, plane) in [
        ("xy", WorkPlane::XY),
        ("xz", WorkPlane::XZ),
        ("yz", WorkPlane::YZ),
    ] {
        let wanted = format!(
            "\"{name}\": x along {}, y along {}, normal along {}",
            way(plane.u),
            way(plane.v),
            way(plane.normal())
        );
        assert!(said.contains(&wanted), "{wanted:?} is not said: {said}");
    }
}

#[test]
fn a_negative_distance_is_said_to_go_the_other_way() {
    let said = said_of("start_sketch");
    assert!(said.contains("negative distance"), "{said}");
}

#[test]
fn the_four_angles_of_two_lines_are_said_with_where_they_lie() {
    let said = said_of("set_dimension");
    for wanted in [
        "about the middle of the line",
        "where the two lines cross",
        "a value the drawing already has moves nothing",
    ] {
        assert!(said.contains(wanted), "{wanted:?} is not said: {said}");
    }
}

#[test]
fn a_new_count_is_said_to_keep_the_angle_between_two_copies() {
    let said = said_of("change_circular_pattern");
    let wanted = "the angle between two copies stays unless total_angle is given";
    assert!(said.contains(wanted), "{wanted:?} is not said: {said}");
}

#[test]
fn a_hold_is_said_to_end_when_a_part_is_opened() {
    let said = said_of("hold");
    assert!(said.contains("opening any part"), "{said}");
}
