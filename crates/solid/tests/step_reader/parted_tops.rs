//! A cube whose top is parted into several faces of one plane by curves
//! imprinted on it, each written as a B-spline.

use glam::DVec3;

use super::hand_written::Draft;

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
}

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
        Imprint::Island(_) => (Vec::new(), Vec::new()),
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
        Imprint::Bite(curve) => std::slice::from_ref(curve),
    };
    let curves: Vec<usize> = (imprinted.iter())
        .map(|spline| {
            let [start, end] = spline.ends().map(|at| vertex(&mut draft, at).0);
            let curve = draft.spline(spline);
            draft.add(format!("EDGE_CURVE('',#{start},#{end},#{curve},.T.)"))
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

    let next = |side: usize| (side + 1) % 4;
    let floor = [0, 1, 2, 3].map(|side| draft.straight(feet[side], feet[next(side)]));
    let uprights = [0, 1, 2, 3].map(|side| draft.straight(feet[side], heads[side]));
    let under = draft.flat(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
    faces.push(draft.face(under, true, &[&against(&floor)]));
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
