//! A cube whose top is parted into several faces of one plane by curves
//! imprinted on it, each written as a B-spline.

use glam::DVec3;

use super::hand_written::{Draft, flag};

/// A curve from its first pole to its last, its knots evenly spaced. It is
/// rational where `weights` holds one weight a pole, and is not where it
/// holds none.
#[derive(Clone, Debug)]
pub struct Spline {
    pub degree: usize,
    pub poles: Vec<DVec3>,
    pub weights: Vec<f64>,
}

impl Spline {
    /// The curve run the other way.
    pub fn reversed(&self) -> Spline {
        Spline {
            degree: self.degree,
            poles: self.poles.iter().rev().copied().collect(),
            weights: self.weights.iter().rev().copied().collect(),
        }
    }

    fn ends(&self) -> [DVec3; 2] {
        [self.poles[0], self.poles[self.poles.len() - 1]]
    }
}

/// What parts the top of [`a_cube_with_its_top_parted`].
#[derive(Clone, Debug)]
pub enum Imprint {
    /// Curves from (10, 5, 10) to (0, 5, 10), each further back than the one
    /// before it.
    Across(Vec<Spline>),
    /// A curve from (10, 7, 10) to (10, 3, 10), both on one side of the top.
    Bite(Spline),
    /// Curves head to tail round a stretch of the top, anticlockwise seen from
    /// above, no end of theirs on a side of the top.
    Island(Vec<Spline>),
    /// A curve run there and back by the one face it leaves the top, from
    /// (10, 5, 10) or from a point within it to another point within it.
    Slit(Spline),
    /// A curve run there and back by the one face it leaves the top, from
    /// (10, 5, 10) to the corner (7, 5, 10) of [`HOLE`], which then goes
    /// through the cube.
    Bridge(Spline),
}

/// The corners of the hole an [`Imprint::Bridge`] reaches, on the ground and
/// anticlockwise from above: 8 mm² of it.
const HOLE: [DVec3; 4] = [
    DVec3::new(7.0, 5.0, 0.0),
    DVec3::new(5.0, 7.0, 0.0),
    DVec3::new(3.0, 5.0, 0.0),
    DVec3::new(5.0, 3.0, 0.0),
];

/// The planes the faces of a parted top are written on, all at height 10.
#[derive(Clone, Copy, Debug)]
pub enum Planes {
    One,
    OneForEach,
    /// The first face's faces up; each of the others' faces down, the face
    /// running against it.
    TheOthersFacingDown,
}

/// The cube from the origin to (10, 10, 10), its top parted by `imprint` into
/// faces that all face up, written first in the file.
pub fn a_cube_with_its_top_parted(imprint: &Imprint, planes: Planes) -> String {
    a_cube_with_its_top_parted_along_curves_run(imprint, planes, true)
}

/// [`a_cube_with_its_top_parted`], each curve written run `with` its edge or
/// against it.
pub fn a_cube_with_its_top_parted_along_curves_run(
    imprint: &Imprint,
    planes: Planes,
    with: bool,
) -> String {
    let mut draft = Draft::new();
    let up = DVec3::Z * 10.0;
    let square =
        [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)].map(|(x, y)| DVec3::new(x, y, 0.0));
    let (on_the_right, on_the_left): (Vec<DVec3>, Vec<DVec3>) = match imprint {
        Imprint::Across(curves) => {
            let [start, end] = curves[0].ends();
            (vec![start], vec![end])
        }
        Imprint::Bite(curve) => {
            let [start, end] = curve.ends();
            (vec![end, start], Vec::new())
        }
        Imprint::Bridge(curve) => (vec![curve.ends()[0]], Vec::new()),
        Imprint::Slit(curve) if curve.ends()[0].x == 10.0 => (vec![curve.ends()[0]], Vec::new()),
        Imprint::Island(_) | Imprint::Slit(_) => (Vec::new(), Vec::new()),
    };
    let mut outline = vec![(0, square[0] + up), (1, square[1] + up)];
    outline.extend(on_the_right.iter().map(|&at| (1, at)));
    outline.extend([(2, square[2] + up), (3, square[3] + up)]);
    outline.extend(on_the_left.iter().map(|&at| (3, at)));

    let mut laid: Vec<(usize, DVec3)> = Vec::new();
    let mut vertex = |draft: &mut Draft, at: DVec3| {
        let known = laid.iter().find(|(_, stands)| *stands == at).copied();
        known.unwrap_or_else(|| {
            laid.push((draft.vertex(at), at));
            laid[laid.len() - 1]
        })
    };
    let feet = square.map(|at| vertex(&mut draft, at));
    let heads = square.map(|at| vertex(&mut draft, at + up));
    let rim: Vec<usize> = (0..outline.len())
        .map(|rank| {
            let ends = [rank, (rank + 1) % outline.len()]
                .map(|corner| vertex(&mut draft, outline[corner].1));
            draft.straight(ends[0], ends[1])
        })
        .collect();
    let imprinted = match imprint {
        Imprint::Across(curves) | Imprint::Island(curves) => curves.as_slice(),
        Imprint::Bite(curve) | Imprint::Slit(curve) | Imprint::Bridge(curve) => {
            std::slice::from_ref(curve)
        }
    };
    let next = |side: usize| (side + 1) % 4;
    let hole = matches!(imprint, Imprint::Bridge(_)).then(|| {
        let feet = HOLE.map(|at| vertex(&mut draft, at));
        let heads = HOLE.map(|at| vertex(&mut draft, at + up));
        [
            [0, 1, 2, 3].map(|side| draft.straight(feet[side], feet[next(side)])),
            [0, 1, 2, 3].map(|side| draft.straight(heads[side], heads[next(side)])),
            [0, 1, 2, 3].map(|side| draft.straight(feet[side], heads[side])),
        ]
    });
    let curves: Vec<usize> = (imprinted.iter())
        .map(|spline| {
            let [start, end] = spline.ends().map(|at| vertex(&mut draft, at).0);
            let curve = if with {
                draft.spline(spline)
            } else {
                draft.spline(&spline.reversed())
            };
            let sense = flag(with);
            draft.add(format!("EDGE_CURVE('',#{start},#{end},#{curve},{sense})"))
        })
        .collect();

    let along = |edges: &[usize]| -> Vec<(usize, bool)> {
        edges.iter().map(|&edge| (edge, true)).collect()
    };
    let against = |edges: &[usize]| -> Vec<(usize, bool)> {
        edges.iter().rev().map(|&edge| (edge, false)).collect()
    };
    let tops: Vec<Vec<Vec<(usize, bool)>>> = match imprint {
        Imprint::Across(_) => {
            let last = curves.len() - 1;
            let front = [along(&rim[..2]), along(&curves[..1]), along(&rim[5..])];
            let back = [along(&rim[2..5]), against(&curves[last..])];
            let between = curves.windows(2).map(|pair| {
                let sides = [along(&pair[1..]), against(&pair[..1])];
                vec![sides.concat()]
            });
            [vec![front.concat()], vec![back.concat()]]
                .into_iter()
                .chain(between)
                .collect()
        }
        Imprint::Bite(_) => {
            let rest = [along(&rim[..2]), against(&curves), along(&rim[3..])];
            let bite = [along(&rim[2..3]), along(&curves)];
            vec![vec![rest.concat()], vec![bite.concat()]]
        }
        Imprint::Island(_) => vec![vec![along(&rim), against(&curves)], vec![along(&curves)]],
        Imprint::Slit(_) => {
            let slit = [along(&curves), against(&curves)].concat();
            if on_the_right.is_empty() {
                vec![vec![along(&rim), slit]]
            } else {
                vec![vec![[along(&rim[..2]), slit, along(&rim[2..])].concat()]]
            }
        }
        Imprint::Bridge(_) => {
            let mouth = hole.map_or(Vec::new(), |[_, mouth, _]| against(&mouth));
            let bridged = [along(&curves), mouth, against(&curves)].concat();
            vec![vec![[along(&rim[..2]), bridged, along(&rim[2..])].concat()]]
        }
    };

    let shared = draft.level_plane(up);
    let mut faces = Vec::new();
    for (rank, loops) in tops.iter().enumerate() {
        let (plane, same_sense) = match planes {
            Planes::OneForEach if rank > 0 => (draft.level_plane(up), true),
            Planes::TheOthersFacingDown if rank > 0 => {
                (draft.flat(up, DVec3::NEG_Z, DVec3::X), false)
            }
            _ => (shared, true),
        };
        let loops: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
        faces.push(draft.face(plane, same_sense, &loops));
    }

    let floor = [0, 1, 2, 3].map(|side| draft.straight(feet[side], feet[next(side)]));
    let uprights = [0, 1, 2, 3].map(|side| draft.straight(feet[side], heads[side]));
    let under = draft.flat(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
    match hole {
        None => faces.push(draft.face(under, true, &[&against(&floor)])),
        Some([low, high, uprights]) => {
            faces.push(draft.face(under, true, &[&against(&floor), &along(&low)]));
            for side in 0..4 {
                let way = (HOLE[next(side)] - HOLE[side]).normalize();
                let wall = draft.flat(HOLE[side], DVec3::Z.cross(way), way);
                let around = [
                    (uprights[side], true),
                    (high[side], true),
                    (uprights[next(side)], false),
                    (low[side], false),
                ];
                faces.push(draft.face(wall, true, &[&around]));
            }
        }
    }
    for side in 0..4 {
        let way = (square[next(side)] - square[side]) / 10.0;
        let wall = draft.flat(square[side], way.cross(DVec3::Z), way);
        let over: Vec<usize> = (rim.iter().zip(&outline))
            .filter(|(_, (stands, _))| *stands == side)
            .map(|(&edge, _)| edge)
            .collect();
        let around = [
            vec![(floor[side], true), (uprights[next(side)], true)],
            against(&over),
            vec![(uprights[side], false)],
        ];
        faces.push(draft.face(wall, true, &[&around.concat()]));
    }
    draft.file(&faces)
}

impl Draft {
    fn flat(&mut self, at: DVec3, normal: DVec3, x: DVec3) -> usize {
        let placement = self.placement(at, normal, x);
        self.add(format!("PLANE('',#{placement})"))
    }

    /// A B-spline as OpenCascade writes one: a rational one is a complex
    /// instance of its seven records in alphabetical order.
    fn spline(&mut self, spline: &Spline) -> usize {
        let degree = spline.degree;
        let poles: Vec<String> = (spline.poles.iter())
            .map(|&pole| format!("#{}", self.point(pole)))
            .collect();
        let poles = poles.join(",");
        let spans = spline.poles.len() - degree;
        let knots: Vec<String> = (0..=spans).map(|knot| format!("{knot}.")).collect();
        let times: Vec<String> = (0..=spans)
            .map(|knot| if knot % spans == 0 { degree + 1 } else { 1 }.to_string())
            .collect();
        let (times, knots) = (times.join(","), knots.join(","));
        if spline.weights.is_empty() {
            return self.add(format!(
                "B_SPLINE_CURVE_WITH_KNOTS('',{degree},({poles}),.UNSPECIFIED.,.F.,.F.,\
                 ({times}),({knots}),.UNSPECIFIED.)"
            ));
        }
        let weights: Vec<String> = (spline.weights.iter())
            .map(|weight| format!("{weight:?}"))
            .collect();
        let weights = weights.join(",");
        self.add(format!(
            "(BOUNDED_CURVE()B_SPLINE_CURVE({degree},({poles}),.UNSPECIFIED.,.F.,.F.)\
             B_SPLINE_CURVE_WITH_KNOTS(({times}),({knots}),.UNSPECIFIED.)CURVE()\
             GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_CURVE(({weights}))\
             REPRESENTATION_ITEM(''))"
        ))
    }
}
