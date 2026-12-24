//! What a file written by hand is held to once read: one exact solid of the
//! faces and the volume its shape has, or the number and the keyword of the
//! instance it is declined for.

use larissa_solid::Body;
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::step::{self, Unread};

/// The share of a volume the kernel's sums and the arithmetic may differ by.
const WITHIN: f64 = 1e-9;

/// The one body of a file that reads.
pub fn alone(what: &str, text: &str) -> Body {
    let read = step::read(text, 1.0);
    let mut bodies = read.unwrap_or_else(|unread| panic!("{what}: not read, {unread:?}"));
    assert_eq!(bodies.len(), 1, "{what}: one solid read as several");
    bodies.remove(0)
}

/// What a file is answered by, in a few words.
pub fn told(answered: &Result<Vec<Body>, Unread>) -> String {
    match answered {
        Ok(read) => {
            let volumes: Vec<String> = (read.iter())
                .map(|body| format!("{:.1} mm³", body.volume()))
                .collect();
            format!("read at {}", volumes.join(" and "))
        }
        Err(unread) => format!("declined for {unread:?}"),
    }
}

/// The faces a body has, which are those it is written out with: one the file
/// parted in two still answers to the number of each of its parts.
fn faces(what: &str, body: &Body) -> usize {
    let written = step::of(body, 1.0)
        .unwrap_or_else(|unwritten| panic!("{what}: not written out, {unwritten:?}"));
    instances(&written, "ADVANCED_FACE").len()
}

pub fn is_sound(what: &str, body: &Body, expected_faces: usize, expected_volume: f64) {
    assert!(body.is_exact(), "{what}: not exact");
    let volume = body.volume();
    assert!(
        (volume - expected_volume).abs() <= WITHIN * expected_volume,
        "{what}: {volume} mm³ instead of {expected_volume}"
    );
    assert_eq!(faces(what, body), expected_faces, "{what}: its faces");
    let triangles = body.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: drawn open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}: drawn crossed");
}

/// The number of the instance a line of a file opens on.
pub fn instance_of(line: &str) -> usize {
    let (number, _) = line.split_once('=').expect("an instance line");
    let number = number.trim_start_matches('#').parse();
    number.expect("an instance number")
}

/// The numbers of the instances of `keyword`, in the file's order.
pub fn instances(text: &str, keyword: &str) -> Vec<usize> {
    let opening = format!("={keyword}(");
    (text.lines())
        .filter(|line| line.contains(&opening))
        .map(instance_of)
        .collect()
}

/// The number of the instance of `keyword` naming `#named` where `before`
/// comes before it.
pub fn naming(text: &str, keyword: &str, before: &str, named: usize) -> usize {
    let (opening, naming) = (format!("={keyword}("), format!("{before}#{named},"));
    (text.lines())
        .find(|line| line.contains(&opening) && line.contains(&naming))
        .map(instance_of)
        .unwrap_or_else(|| panic!("no {keyword} names #{named}"))
}

/// The face of `text` on its one surface of `keyword`, declined for it.
pub fn declined_for(text: &str, surface: usize, keyword: &str) -> Unread {
    Unread::UnheldSurface {
        face: naming(text, "ADVANCED_FACE", "),", surface),
        name: String::new(),
        keyword: keyword.to_owned(),
    }
}

/// A file written by hand declaring another uncertainty, as STEP writes one.
pub fn declaring(text: &str, uncertainty: &str) -> String {
    let written = "LENGTH_MEASURE(1.E-07)";
    assert_eq!(
        text.matches(written).count(),
        1,
        "the file no longer declares its uncertainty once"
    );
    text.replace(written, &format!("LENGTH_MEASURE({uncertainty})"))
}

/// The file with its first trimmed curve trimming a curve on a surface: the
/// curve it trimmed, on the file's first plane.
pub fn its_first_trim_over_a_surface_curve(text: &str) -> String {
    let trimmed = format!("#{}=", instances(text, "TRIMMED_CURVE")[0]);
    let plane = instances(text, "PLANE")[0];
    let over = 1
        + (text.lines())
            .filter(|line| line.starts_with('#'))
            .map(instance_of)
            .max()
            .expect("the file holds instances");
    let rewritten: Vec<String> = (text.lines())
        .map(|line| {
            if !line.starts_with(&trimmed) {
                return line.to_owned();
            }
            let (opening, rest) = line.split_once(",#").expect("it names the curve it trims");
            let (curve, rest) = rest.split_once(',').expect("its trims follow");
            format!(
                "#{over}=SURFACE_CURVE('',#{curve},(#{plane}),.CURVE_3D.);\n{opening},#{over},{rest}"
            )
        })
        .collect();
    rewritten.join("\n") + "\n"
}
