//! What the tests of a section of a part with free-form faces share: what is left
//! behind a plane, held to a closed surface that covers the plane once.

// Every test file that says `mod sectioned;` compiles this module afresh, and
// reads what it needs of it. What another file relies on is dead code here,
// which is a fact about the compilation unit rather than about the repository.
#![allow(dead_code)]

use glam::DVec3;
use larissa_solid::soundness::{closed, uncrossed};
use larissa_solid::{Body, step};

pub type Triangle = [DVec3; 3];

/// A plane, `normal · p = offset`.
pub type Plane = (DVec3, f64);

/// How far the drawn triangles may stand from the true surfaces, as a share of
/// the reach.
pub const DRAWN: f64 = 2e-4;

/// How far apart two sums over one set of triangles may stand, relative to
/// their size.
pub const SUMMED: f64 = 1e-9;

pub fn opened(text: &str) -> Body {
    let mut bodies =
        step::read(text, 1.0).unwrap_or_else(|unread| panic!("it does not open: {unread:?}"));
    assert_eq!(bodies.len(), 1, "it is read as several solids");
    bodies.remove(0)
}

pub fn reach(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    low.abs().max(high.abs()).max_element()
}

pub fn drawn_within(body: &Body) -> f64 {
    DRAWN * reach(body)
}

pub fn area(triangles: &[Triangle]) -> f64 {
    let doubled = |[a, b, c]: &Triangle| (*b - *a).cross(*c - *a).length();
    triangles.iter().map(doubled).sum::<f64>() / 2.0
}

/// The triangles of `body` lying on the plane, those facing along its normal
/// and those facing back.
pub fn on_the_plane(body: &Body, (normal, offset): Plane) -> [Vec<Triangle>; 2] {
    let near = 1e-9 * reach(body);
    (body.triangles().into_iter())
        .filter(|corners| {
            (corners.iter()).all(|corner| (corner.dot(normal) - offset).abs() <= near)
        })
        .partition::<Vec<_>, _>(|[a, b, c]| (*b - *a).cross(*c - *a).dot(normal) > 0.0)
        .into()
}

/// What is left of `body` behind the plane, held to a surface with no hole that
/// passes through itself nowhere, none of it in front, and covering the plane
/// once if at all, facing out.
#[track_caller]
pub fn left_behind(body: &Body, plane: Plane, what: &str) -> Body {
    let (normal, offset) = plane;
    let left = body.behind(normal, offset);
    let triangles = left.triangles();
    assert_eq!(closed(&triangles), Ok(()), "{what}: a hole is left");
    assert!(left.is_closed(), "{what}: it says it is open");
    assert_eq!(uncrossed(&triangles), Ok(()), "{what}");
    let near = 1e-9 * reach(body);
    let in_front = (triangles.iter().flatten()).find(|at| at.dot(normal) - offset > near);
    assert_eq!(in_front, None, "{what}: this stands in front of the plane");
    if !left.is_empty() {
        // Three points in a line, as rounded, may turn either way.
        let back = area(&on_the_plane(&left, plane)[1]);
        assert!(
            back <= SUMMED * area(&triangles),
            "{what}: {back} mm² on the plane face into the matter"
        );
    }
    left
}

/// Both sides of a plane no face of `body` lies in: each closed, filled over
/// one area, and making up together what the whole is drawn with.
#[track_caller]
pub fn parted(body: &Body, (normal, offset): Plane, what: &str) -> [Body; 2] {
    let sides = [(normal, offset), (-normal, -offset)];
    let [behind, beyond] = sides.map(|side| left_behind(body, side, what));
    let filled = [(&behind, sides[0]), (&beyond, sides[1])].map(|(side, plane)| {
        if side.is_empty() {
            return 0.0;
        }
        area(&on_the_plane(side, plane)[0])
    });
    let whole = body.triangles();
    let (surface, drawn) = (area(&whole), drawn_volume(body));
    assert!(
        (filled[0] - filled[1]).abs() <= SUMMED * surface,
        "{what}: one side is filled over {} mm², the other over {}",
        filled[0],
        filled[1]
    );
    let both = drawn_volume(&behind) + drawn_volume(&beyond);
    assert!(
        (both - drawn).abs() <= SUMMED * drawn,
        "{what}: the two sides enclose {both} mm³, the whole is drawn round {drawn}"
    );
    let skin = area(&behind.triangles()) + area(&beyond.triangles()) - filled[0] - filled[1];
    assert!(
        (skin - surface).abs() <= SUMMED * surface,
        "{what}: the two sides keep {skin} mm² of the {surface} drawn"
    );
    [behind, beyond]
}

/// What the triangles of a body enclose, its volume being its true one.
pub fn drawn_volume(body: &Body) -> f64 {
    (body.triangles().iter())
        .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
        .sum()
}

/// How much is filled on the plane and enclosed behind it, against `cut` and
/// `volume`, each within what the drawing's tolerance takes off an outline
/// `round` long and off a surface of `skin`.
#[track_caller]
pub fn measures(left: &Body, plane: Plane, (cut, round): (f64, f64), (volume, skin): (f64, f64)) {
    let within = drawn_within(left);
    let [filled, _] = on_the_plane(left, plane);
    let filled = area(&filled);
    assert!(
        (filled - cut).abs() <= within * round + SUMMED * cut,
        "the cut is filled over {filled} mm², not {cut}"
    );
    assert!(
        (left.volume() - volume).abs() <= within * skin,
        "{} mm³ are kept, not {volume}",
        left.volume()
    );
}
