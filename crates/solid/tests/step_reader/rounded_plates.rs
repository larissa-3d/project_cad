//! A plate whose upright corners are rounded, and its whole top edge rounded
//! after them.

use std::f64::consts::FRAC_PI_2;

use glam::{DVec2, DVec3};

use super::hand_written::Draft;

/// The plate `[long, wide, high]`, a corner of its box at the origin, its
/// upright corners rounded by `corner` and the whole edge of its top by
/// `round`, less than `corner`. The round is four quarters of a wall lying
/// along the sides and, at each corner, a quarter of a ring standing between
/// two arcs of its tube.
pub fn a_plate_rounded_along_its_top(
    [long, wide, high]: [f64; 3],
    corner: f64,
    round: f64,
) -> String {
    let mut draft = Draft::new();
    let (up, low, inner) = (DVec3::Z, high - round, corner - round);
    let middle = DVec2::new(long, wide) / 2.0;
    let quarter = DVec2::from_angle(FRAC_PI_2);
    let turned =
        |way: DVec2, quarters: usize| (0..quarters).fold(way, |way, _| quarter.rotate(way));
    // The middle of each corner, anticlockwise from the one at the origin,
    // and the way the side before it faces.
    let corners: Vec<(DVec3, DVec3)> = (0..4)
        .map(|index| {
            let toward = turned(DVec2::NEG_ONE, index);
            let at = middle + toward * (middle - DVec2::splat(corner));
            let faced = turned(DVec2::NEG_X, index);
            (at.extend(0.0), faced.round().extend(0.0))
        })
        .collect();
    // Two stations a corner: where the side before it ends, and where the
    // side after it starts.
    let stations: Vec<(DVec3, DVec3)> = corners
        .iter()
        .flat_map(|&(center, faced)| [(center, faced), (center, up.cross(faced))])
        .collect();
    let count = stations.len();
    let next = |station: usize| (station + 1) % count;
    let mut ring_of = |radius: f64, height: f64| -> Vec<(usize, DVec3)> {
        let places = (stations.iter()).map(|&(center, way)| center + way * radius + up * height);
        places.map(|at| (draft.vertex(at), at)).collect()
    };
    let rings = [(corner, 0.0), (corner, low), (inner, high)]
        .map(|(radius, height)| (ring_of(radius, height), height));
    let [floor, rims, crown] = rings.each_ref().map(|(ring, height)| {
        (0..count)
            .map(|station| {
                let ends = [ring[station], ring[next(station)]];
                match station % 2 {
                    0 => draft.arc(ends, stations[station].0 + up * *height, up),
                    _ => draft.straight(ends[0], ends[1]),
                }
            })
            .collect::<Vec<usize>>()
    });
    let [(foot, _), (rim, _), (top, _)] = &rings;
    let rulings: Vec<usize> = (0..count)
        .map(|station| draft.straight(foot[station], rim[station]))
        .collect();
    let meridians: Vec<usize> = (0..count)
        .map(|station| {
            let (center, way) = stations[station];
            let middle = center + way * inner + up * low;
            draft.arc([rim[station], top[station]], middle, way.cross(up))
        })
        .collect();
    let (ground, lid) = (draft.level_plane(DVec3::ZERO), draft.level_plane(up * high));
    let under: Vec<_> = floor.iter().rev().map(|edge| (*edge, false)).collect();
    let over: Vec<_> = crown.iter().map(|edge| (*edge, true)).collect();
    let mut faces = vec![
        draft.face(ground, false, &[&under]),
        draft.face(lid, true, &[&over]),
    ];
    for station in 0..count {
        let after = next(station);
        let (center, way) = stations[station];
        let (wall, rounded) = match station % 2 {
            0 => {
                let seat = draft.placement(center + up * low, up, way);
                let ring = format!("TOROIDAL_SURFACE('',#{seat},{inner:?},{round:?})");
                (draft.upright_cylinder(center, corner), draft.add(ring))
            }
            _ => {
                let along = up.cross(way);
                let side = draft.placement(center + way * corner, way, along);
                let seat = draft.placement(center + way * inner + up * low, along, way);
                let lying = format!("CYLINDRICAL_SURFACE('',#{seat},{round:?})");
                (draft.add(format!("PLANE('',#{side})")), draft.add(lying))
            }
        };
        let side = [
            (floor[station], true),
            (rulings[after], true),
            (rims[station], false),
            (rulings[station], false),
        ];
        let above = [
            (rims[station], true),
            (meridians[after], true),
            (crown[station], false),
            (meridians[station], false),
        ];
        faces.push(draft.face(wall, true, &[&side]));
        faces.push(draft.face(rounded, true, &[&above]));
    }
    draft.file(&faces)
}
