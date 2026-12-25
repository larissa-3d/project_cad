//! STEP files written for a test: those Larissa 3D writes for a block, two of
//! them in one, and one whose face the reader declines.

use glam::DVec2;
use larissa_part::PartDocument;
use larissa_part::history::{ExtrusionMode, Operation, PointRef};
use larissa_sketch::WorkPlane;

/// A block standing on XY from `low` to `high` across, raised `height`: a part
/// drawn the way the application draws one.
pub fn a_block_from(low: DVec2, high: DVec2, height: f64) -> PartDocument {
    let mut part = PartDocument::new("Bloc", "2026-12-22T09:00:00Z".parse().expect("a date"));
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddRectangle {
        sketch: 0,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    });
    let areas = part.areas_at(0, &[(low + high) / 2.0]);
    part.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: height.into(),
        mode: ExtrusionMode::Add,
    });
    part
}

/// The STEP file Larissa 3D writes for that block.
pub fn a_block_s_step(low: DVec2, high: DVec2, height: f64) -> String {
    larissa_solid::step::of(a_block_from(low, high, height).body(), 1.0)
        .expect("the block is written")
}

/// The solids of two STEP files in one, the second's instances numbered clear
/// of the first's.
pub fn in_one_file(first: &str, second: &str) -> String {
    const APART: usize = 100_000;
    let (_, data) = second.split_once("DATA;").expect("a data section");
    let (data, _) = data.rsplit_once("ENDSEC;").expect("the data closes");
    let mut pieces = data.split('#');
    let mut renumbered = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let end = piece
            .find(|c: char| !c.is_ascii_digit())
            .expect("a number is followed by something");
        let number: usize = piece[..end].parse().expect("an instance number");
        renumbered += &format!("#{}{}", number + APART, &piece[end..]);
    }
    let (before, after) = first.rsplit_once("ENDSEC;").expect("the data closes");
    format!("{before}{renumbered}ENDSEC;{after}")
}

/// The STEP file `text`, its first face named 'Top' and laid on a B-spline
/// surface rather than its plane: a face the reader declines. Handed back
/// with that face's number.
pub fn with_a_b_spline_face(text: &str) -> (String, usize) {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let number_of = |line: &str| -> usize {
        let (number, _) = line.split_once('=').expect("an instance line");
        number
            .trim_start_matches('#')
            .parse()
            .expect("an instance number")
    };
    let at_face = (lines.iter())
        .position(|line| line.contains("=ADVANCED_FACE('',"))
        .expect("the file holds a face");
    let face = number_of(&lines[at_face]);
    let (_, after_bounds) = lines[at_face]
        .split_once("),#")
        .expect("the face names its surface");
    let surface: usize = after_bounds[..after_bounds.find(',').expect("then its sense")]
        .parse()
        .expect("a surface number");
    lines[at_face] = lines[at_face].replace("=ADVANCED_FACE('',", "=ADVANCED_FACE('Top',");
    let at_surface = (lines.iter())
        .position(|line| line.starts_with(&format!("#{surface}=PLANE(")))
        .expect("the face stands on a plane");
    let (_, placement) = lines[at_surface]
        .split_once(",#")
        .expect("the plane's placement");
    let placement: usize = placement
        .trim_end_matches(");")
        .parse()
        .expect("a placement");
    let origin = (lines.iter())
        .find(|line| line.starts_with(&format!("#{placement}=AXIS2_PLACEMENT_3D(")))
        .and_then(|line| line.split_once(",#"))
        .and_then(|(_, rest)| rest.split(',').next())
        .expect("the placement's origin")
        .to_owned();
    lines[at_surface] = format!(
        "#{surface}=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#{origin},#{origin}),(#{origin},#{origin})),\
         .UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);"
    );
    (lines.join("\n") + "\n", face)
}
