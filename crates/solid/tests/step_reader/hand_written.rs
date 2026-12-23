//! STEP files written by hand, entity by entity, to hold the reader to
//! solids whose every number is known before it reads them.

use glam::DVec3;

struct Draft {
    lines: Vec<String>,
}

impl Draft {
    fn new() -> Draft {
        Draft { lines: Vec::new() }
    }

    fn add(&mut self, entity: String) -> usize {
        self.lines.push(entity);
        self.lines.len()
    }

    fn point(&mut self, at: DVec3) -> usize {
        self.add(format!(
            "CARTESIAN_POINT('',({:?},{:?},{:?}))",
            at.x, at.y, at.z
        ))
    }

    fn direction(&mut self, along: DVec3) -> usize {
        self.add(format!(
            "DIRECTION('',({:?},{:?},{:?}))",
            along.x, along.y, along.z
        ))
    }

    fn placement(&mut self, origin: DVec3, z: DVec3, x: DVec3) -> usize {
        let (origin, z, x) = (self.point(origin), self.direction(z), self.direction(x));
        self.add(format!("AXIS2_PLACEMENT_3D('',#{origin},#{z},#{x})"))
    }

    fn vertex(&mut self, at: DVec3) -> usize {
        let point = self.point(at);
        self.add(format!("VERTEX_POINT('',#{point})"))
    }

    fn straight(&mut self, (start, from): (usize, DVec3), (end, to): (usize, DVec3)) -> usize {
        let origin = self.point(from);
        let along = self.direction(to - from);
        let vector = self.add(format!("VECTOR('',#{along},{:?})", (to - from).length()));
        let line = self.add(format!("LINE('',#{origin},#{vector})"));
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{line},.T.)"))
    }

    /// The arc about `axis` from one vertex to another.
    fn arc(&mut self, [start, end]: [(usize, DVec3); 2], center: DVec3, axis: DVec3) -> usize {
        let from = start.1 - center;
        let placement = self.placement(center, axis, from.normalize());
        let circle = self.add(format!("CIRCLE('',#{placement},{:?})", from.length()));
        self.add(format!(
            "EDGE_CURVE('',#{},#{},#{circle},.T.)",
            start.0, end.0
        ))
    }

    fn face(&mut self, surface: usize, same_sense: bool, loops: &[&[(usize, bool)]]) -> usize {
        let bounds: Vec<String> = loops
            .iter()
            .enumerate()
            .map(|(index, edges)| {
                let oriented: Vec<String> = edges
                    .iter()
                    .map(|(edge, along)| {
                        let id =
                            self.add(format!("ORIENTED_EDGE('',*,*,#{edge},{})", flag(*along)));
                        format!("#{id}")
                    })
                    .collect();
                let edge_loop = self.add(format!("EDGE_LOOP('',({}))", oriented.join(",")));
                let kind = if index == 0 {
                    "FACE_OUTER_BOUND"
                } else {
                    "FACE_BOUND"
                };
                format!("#{}", self.add(format!("{kind}('',#{edge_loop},.T.)")))
            })
            .collect();
        self.add(format!(
            "ADVANCED_FACE('',({}),#{surface},{})",
            bounds.join(","),
            flag(same_sense)
        ))
    }

    fn circle(&mut self, center: DVec3, radius: f64) -> usize {
        let start = self.vertex(center + DVec3::X * radius);
        let placement = self.placement(center, DVec3::Z, DVec3::X);
        let circle = self.add(format!("CIRCLE('',#{placement},{radius:?})"));
        self.add(format!("EDGE_CURVE('',#{start},#{start},#{circle},.T.)"))
    }

    fn level_plane(&mut self, at: DVec3) -> usize {
        let placement = self.placement(at, DVec3::Z, DVec3::X);
        self.add(format!("PLANE('',#{placement})"))
    }

    fn upright_cylinder(&mut self, foot: DVec3, radius: f64) -> usize {
        let placement = self.placement(foot, DVec3::Z, DVec3::X);
        self.add(format!("CYLINDRICAL_SURFACE('',#{placement},{radius:?})"))
    }

    fn file(mut self, faces: &[usize]) -> String {
        let length = self.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".into());
        let angle = self.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
        let solid_angle =
            self.add("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())".into());
        let uncertainty = self.add(format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#{length},\
             'distance_accuracy_value','')"
        ));
        let context = self.add(format!(
            "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty}))\
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle},#{solid_angle}))\
             REPRESENTATION_CONTEXT('',''))"
        ));
        let faces: Vec<String> = faces.iter().map(|face| format!("#{face}")).collect();
        let shell = self.add(format!("CLOSED_SHELL('',({}))", faces.join(",")));
        let brep = self.add(format!("MANIFOLD_SOLID_BREP('',#{shell})"));
        self.add(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{brep}),#{context})"
        ));
        let data: String = self
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| format!("#{}={line};\n", index + 1))
            .collect();
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a hand-written solid'),'2;1');\n\
             FILE_NAME('hand.step','2026-11-04T00:00:00',(''),(''),'','','');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n\
             {data}ENDSEC;\nEND-ISO-10303-21;\n"
        )
    }
}

fn flag(value: bool) -> &'static str {
    if value { ".T." } else { ".F." }
}

/// The box from (1, 1, 1) to (3, 4, 5), its top face's plane laid at height
/// `top`: at 5 the box is sound, anywhere else its top loop stands off it.
pub fn box_with_its_top_at(top: f64) -> String {
    let mut draft = Draft::new();
    let corners: Vec<DVec3> = (0..8)
        .map(|index: usize| {
            let x = if matches!(index % 4, 1 | 2) { 3.0 } else { 1.0 };
            let y = if index % 4 >= 2 { 4.0 } else { 1.0 };
            let z = if index >= 4 { 5.0 } else { 1.0 };
            DVec3::new(x, y, z)
        })
        .collect();
    let vertices: Vec<(usize, DVec3)> = corners
        .iter()
        .map(|corner| (draft.vertex(*corner), *corner))
        .collect();
    let pairs = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let e: Vec<usize> = pairs
        .iter()
        .map(|(from, to)| draft.straight(vertices[*from], vertices[*to]))
        .collect();
    let mut plane = |origin: DVec3, z: DVec3, x: DVec3| {
        let placement = draft.placement(origin, z, x);
        draft.add(format!("PLANE('',#{placement})"))
    };
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    let planes = [
        plane(DVec3::ONE, -z, x),
        plane(DVec3::new(1.0, 1.0, top), z, x),
        plane(DVec3::ONE, -y, x),
        plane(DVec3::new(1.0, 4.0, 1.0), y, x),
        plane(DVec3::ONE, -x, y),
        plane(DVec3::new(3.0, 1.0, 1.0), x, y),
    ];
    let loops: [&[(usize, bool)]; 6] = [
        &[(e[3], false), (e[2], false), (e[1], false), (e[0], false)],
        &[(e[4], true), (e[5], true), (e[6], true), (e[7], true)],
        &[(e[0], true), (e[9], true), (e[4], false), (e[8], false)],
        &[(e[11], true), (e[6], false), (e[10], false), (e[2], true)],
        &[(e[8], true), (e[7], false), (e[11], false), (e[3], true)],
        &[(e[1], true), (e[10], true), (e[5], false), (e[9], false)],
    ];
    let faces: Vec<usize> = planes
        .iter()
        .zip(loops)
        .map(|(plane, edges)| draft.face(*plane, true, &[edges]))
        .collect();
    draft.file(&faces)
}

/// A cylinder of radius 2 standing on (1, 1, 0) from height 0 to 5: two
/// whole circles, one vertex each, and no seam.
pub fn cylinder() -> String {
    let mut draft = Draft::new();
    let foot = DVec3::new(1.0, 1.0, 0.0);
    let mut circle = |height: f64| {
        let start = foot + DVec3::new(2.0, 0.0, height);
        let vertex = draft.vertex(start);
        let placement = draft.placement(foot + DVec3::Z * height, DVec3::Z, DVec3::X);
        let circle = draft.add(format!("CIRCLE('',#{placement},2.)"));
        draft.add(format!("EDGE_CURVE('',#{vertex},#{vertex},#{circle},.T.)"))
    };
    let (low, high) = (circle(0.0), circle(5.0));
    let bottom = draft.placement(foot, DVec3::Z, DVec3::X);
    let bottom = draft.add(format!("PLANE('',#{bottom})"));
    let top = draft.placement(foot + DVec3::Z * 5.0, DVec3::Z, DVec3::X);
    let top = draft.add(format!("PLANE('',#{top})"));
    let wall = draft.placement(foot, DVec3::Z, DVec3::X);
    let wall = draft.add(format!("CYLINDRICAL_SURFACE('',#{wall},2.)"));
    let faces = [
        draft.face(bottom, false, &[&[(low, false)]]),
        draft.face(top, true, &[&[(high, true)]]),
        draft.face(wall, true, &[&[(low, true)], &[(high, false)]]),
    ];
    draft.file(&faces)
}

/// A dumbbell along Z: a rod of radius 2.5 from height 0 to 5, a disc of
/// radius 5 up to 10, and a rod of radius 2.5 up to 15 whose axis stands off
/// that of the first by `off`.
pub fn dumbbell(off: DVec3) -> String {
    let mut draft = Draft::new();
    let at = |height: f64| DVec3::Z * height;
    let near = [
        draft.circle(at(0.0), 2.5),
        draft.circle(at(5.0), 2.5),
        draft.level_plane(at(0.0)),
        draft.upright_cylinder(at(0.0), 2.5),
    ];
    let disc = [
        draft.circle(at(5.0), 5.0),
        draft.circle(at(10.0), 5.0),
        draft.level_plane(at(5.0)),
        draft.upright_cylinder(at(5.0), 5.0),
        draft.level_plane(at(10.0)),
    ];
    let far = [
        draft.circle(off + at(10.0), 2.5),
        draft.circle(off + at(15.0), 2.5),
        draft.upright_cylinder(off + at(10.0), 2.5),
        draft.level_plane(off + at(15.0)),
    ];
    let [a0, a5, foot, near_wall] = near;
    let [d5, d10, under, rim, over] = disc;
    let [b10, b15, far_wall, head] = far;
    let faces = [
        draft.face(foot, false, &[&[(a0, false)]]),
        draft.face(near_wall, true, &[&[(a0, true)], &[(a5, false)]]),
        draft.face(under, false, &[&[(d5, false)], &[(a5, true)]]),
        draft.face(rim, true, &[&[(d5, true)], &[(d10, false)]]),
        draft.face(over, true, &[&[(d10, true)], &[(b10, false)]]),
        draft.face(far_wall, true, &[&[(b10, true)], &[(b15, false)]]),
        draft.face(head, true, &[&[(b15, true)]]),
    ];
    draft.file(&faces)
}

/// A cone of radius 3 on the ground and height 4, its apex up: the conical
/// surface placed at the apex, its axis pointing down.
pub fn cone() -> String {
    let mut draft = Draft::new();
    let rim = draft.circle(DVec3::ZERO, 3.0);
    let apex = draft.placement(DVec3::Z * 4.0, DVec3::NEG_Z, DVec3::X);
    let wall = draft.add(format!(
        "CONICAL_SURFACE('',#{apex},0.,{:?})",
        0.75f64.atan()
    ));
    let ground = draft.placement(DVec3::ZERO, DVec3::Z, DVec3::X);
    let ground = draft.add(format!("PLANE('',#{ground})"));
    let faces = [
        draft.face(wall, true, &[&[(rim, true)]]),
        draft.face(ground, false, &[&[(rim, false)]]),
    ];
    draft.file(&faces)
}

/// The upper half of the ball of radius 2 about the origin.
pub fn hemisphere() -> String {
    let mut draft = Draft::new();
    let equator = draft.circle(DVec3::ZERO, 2.0);
    let center = draft.placement(DVec3::ZERO, DVec3::Z, DVec3::X);
    let dome = draft.add(format!("SPHERICAL_SURFACE('',#{center},2.)"));
    let ground = draft.add(format!("PLANE('',#{center})"));
    let faces = [
        draft.face(dome, true, &[&[(equator, true)]]),
        draft.face(ground, false, &[&[(equator, false)]]),
    ];
    draft.file(&faces)
}

/// The ball of radius 2 about (1, 1, 1): one face, bounded by nothing but a
/// vertex at its north pole.
pub fn ball() -> String {
    let mut draft = Draft::new();
    let pole = draft.vertex(DVec3::new(1.0, 1.0, 3.0));
    let center = draft.placement(DVec3::ONE, DVec3::Z, DVec3::X);
    let sphere = draft.add(format!("SPHERICAL_SURFACE('',#{center},2.)"));
    let around = draft.add(format!("VERTEX_LOOP('',#{pole})"));
    let bound = draft.add(format!("FACE_OUTER_BOUND('',#{around},.T.)"));
    let face = draft.add(format!("ADVANCED_FACE('',(#{bound}),#{sphere},.T.)"));
    draft.file(&[face])
}

/// The inner part of the spindle of major radius 2 and minor 3 about the
/// origin's Z axis: a rugby ball, one face bounded by its two apexes.
pub fn lemon() -> String {
    let mut draft = Draft::new();
    let reach = 5f64.sqrt();
    let apexes = [
        draft.vertex(DVec3::Z * -reach),
        draft.vertex(DVec3::Z * reach),
    ];
    let center = draft.placement(DVec3::ZERO, DVec3::Z, DVec3::X);
    let lemon = draft.add(format!(
        "DEGENERATE_TOROIDAL_SURFACE('',#{center},2.,3.,.F.)"
    ));
    let bounds: Vec<String> = apexes
        .iter()
        .enumerate()
        .map(|(index, apex)| {
            let around = draft.add(format!("VERTEX_LOOP('',#{apex})"));
            let kind = if index == 0 {
                "FACE_OUTER_BOUND"
            } else {
                "FACE_BOUND"
            };
            format!("#{}", draft.add(format!("{kind}('',#{around},.T.)")))
        })
        .collect();
    let face = draft.add(format!(
        "ADVANCED_FACE('',({}),#{lemon},.F.)",
        bounds.join(",")
    ));
    draft.file(&[face])
}

/// One side of an outline drawn on the ground anticlockwise: the corner it
/// starts at, the foot of the upright edge raised there, which the corner
/// need not stand on, and the centre and the radius of the arc it runs
/// round, or none for a side running straight to the next corner.
struct Side {
    corner: DVec3,
    upright: DVec3,
    round: Option<(DVec3, f64)>,
}

/// The solid 10 high raised over `outline`, each of its corners and each of
/// its curves where the outline says, whether or not they meet.
fn raised_over(outline: &[Side]) -> String {
    let mut draft = Draft::new();
    let (x, z) = (DVec3::X, DVec3::Z);
    let next = |side: usize| (side + 1) % outline.len();
    let mut rims = Vec::new();
    let mut corners = Vec::new();
    for up in [DVec3::ZERO, z * 10.0] {
        let laid: Vec<(usize, DVec3)> = outline
            .iter()
            .map(|side| (draft.vertex(side.corner + up), side.corner + up))
            .collect();
        let rim: Vec<usize> = outline
            .iter()
            .enumerate()
            .map(|(index, side)| {
                let (start, end) = (laid[index], laid[next(index)]);
                let Some((centre, radius)) = side.round else {
                    return draft.straight(start, end);
                };
                let placement = draft.placement(centre + up, z, x);
                let circle = draft.add(format!("CIRCLE('',#{placement},{radius:?})"));
                draft.add(format!(
                    "EDGE_CURVE('',#{},#{},#{circle},.T.)",
                    start.0, end.0
                ))
            })
            .collect();
        rims.push(rim);
        corners.push(laid);
    }
    let uprights: Vec<usize> = outline
        .iter()
        .enumerate()
        .map(|(index, side)| {
            let (low, high) = (corners[0][index].0, corners[1][index].0);
            draft.straight((low, side.upright), (high, side.upright + z * 10.0))
        })
        .collect();
    let foot = draft.placement(DVec3::ZERO, -z, x);
    let foot = draft.add(format!("PLANE('',#{foot})"));
    let head = draft.level_plane(z * 10.0);
    let under: Vec<(usize, bool)> = rims[0].iter().rev().map(|&edge| (edge, false)).collect();
    let over: Vec<(usize, bool)> = rims[1].iter().map(|&edge| (edge, true)).collect();
    let mut faces = vec![
        draft.face(foot, true, &[&under]),
        draft.face(head, true, &[&over]),
    ];
    for (index, side) in outline.iter().enumerate() {
        let wall = match side.round {
            Some((centre, radius)) => draft.upright_cylinder(centre, radius),
            None => {
                let along = (outline[next(index)].corner - side.corner).normalize();
                let placement = draft.placement(side.corner, along.cross(z), along);
                draft.add(format!("PLANE('',#{placement})"))
            }
        };
        let around = [
            (rims[0][index], true),
            (uprights[next(index)], true),
            (rims[1][index], false),
            (uprights[index], false),
        ];
        faces.push(draft.face(wall, true, &[&around]));
    }
    draft.file(&faces)
}

/// A plate 10 thick over 0 to 30 by 0 to 20 whose far end is two quarter
/// rounds of radius 10 side by side, `apart` between their centres along the
/// plate, which share the edge at its tip. The tip stands `share` of the way
/// from where the first round ends to where the second does: at 0 it is on
/// the first and `apart` off the second.
pub fn plate_with_two_rounds(apart: f64, share: f64) -> String {
    let second = DVec3::X * apart;
    let centre = DVec3::new(30.0, 10.0, 0.0);
    let sides = [
        (DVec3::ZERO, None),
        (DVec3::new(30.0, 0.0, 0.0), Some((centre, 10.0))),
        (
            DVec3::new(40.0, 10.0, 0.0) + second * share,
            Some((centre + second, 10.0)),
        ),
        (DVec3::new(30.0, 20.0, 0.0) + second, None),
        (DVec3::new(0.0, 20.0, 0.0), None),
    ];
    raised_over(&sides.map(|(corner, round)| Side {
        corner,
        upright: corner,
        round,
    }))
}

/// A bar 5 wide and 10 thick over 0 to 30 whose far end is a half round of
/// `radius` about the middle of its end, 2.5 or a hair more. The upright
/// edges it runs between stand at 30, where a round of 2.5 touches the
/// flanks; the corners stand where the round crosses the flanks' lines,
/// further along by far more than the radius is out by. The file declares an
/// uncertainty of 1e-5, which lets them.
pub fn bar_with_a_round(radius: f64) -> String {
    let straight = |corner: DVec3| Side {
        corner,
        upright: corner,
        round: None,
    };
    let past = DVec3::X * past_the_flanks(radius);
    let [near, far] = [0.0, 5.0].map(|y| DVec3::new(30.0, y, 0.0));
    raised_over(&[
        straight(DVec3::ZERO),
        Side {
            corner: near + past,
            upright: near,
            round: Some((DVec3::new(30.0, 2.5, 0.0), radius)),
        },
        Side {
            corner: far + past,
            upright: far,
            round: None,
        },
        straight(DVec3::new(0.0, 5.0, 0.0)),
    ])
    .replace("LENGTH_MEASURE(1.E-07)", "LENGTH_MEASURE(1.E-05)")
}

/// How far past the bar's end a round of `radius` about its middle crosses
/// the lines of the flanks, 2.5 either side.
pub fn past_the_flanks(radius: f64) -> f64 {
    ((radius - 2.5) * (radius + 2.5)).sqrt()
}

/// What stands on the side of [`a_shaft_in_parts`].
#[derive(Clone, Copy, Debug)]
pub enum Head {
    /// A flat top at height 10, the edge round it rounded at 0.8.
    Rounded,
    /// A ball of radius 5 centred 4 above the side, less its cap below there.
    Ball,
}

/// A shaft of radius 3 about the Z axis, its side standing from the ground to
/// height 9.2 under a `head`. Every circle, and every face about the axis, is
/// written in as many equal parts as `hairs` holds, each arc of the rim round
/// the head on a circle of its own, centred its own hair above 9.2; their
/// vertices all stand at 9.2.
pub fn a_shaft_in_parts(head: Head, hairs: &[f64]) -> String {
    let mut draft = Draft::new();
    let (radius, low, round, ball) = (3.0, 9.2, 0.8, 5.0);
    let (inner, high, middle) = (radius - round, low + round, low + 4.0);
    let up = DVec3::Z;
    let quarters = [DVec3::Y, DVec3::NEG_X, DVec3::NEG_Y, DVec3::X];
    let parts = hairs.len();
    let ways: Vec<DVec3> = quarters.into_iter().step_by(4 / parts).collect();
    let next = |part: usize| (part + 1) % parts;
    let mut ring_of = |radius: f64, height: f64| -> Vec<(usize, DVec3)> {
        let places = ways.iter().map(|way| *way * radius + up * height);
        places.map(|at| (draft.vertex(at), at)).collect()
    };
    let (foot, rim) = (ring_of(radius, 0.0), ring_of(radius, low));
    let tops = match head {
        Head::Rounded => ring_of(inner, high),
        Head::Ball => {
            let pole = up * (middle + ball);
            vec![(draft.vertex(pole), pole); parts]
        }
    };
    let mut around = |ring: &[(usize, DVec3)], height: f64, hairs: &[f64]| -> Vec<usize> {
        let ends = (0..parts).map(|part| [ring[part], ring[next(part)]]);
        ends.zip(hairs)
            .map(|(ends, hair)| draft.arc(ends, up * (height + hair), up))
            .collect()
    };
    let level = vec![0.0; parts];
    let (floor, rims) = (around(&foot, 0.0, &level), around(&rim, low, hairs));
    let crown = match head {
        Head::Rounded => around(&tops, high, &level),
        Head::Ball => Vec::new(),
    };
    let rulings: Vec<usize> = (0..parts)
        .map(|part| draft.straight(foot[part], rim[part]))
        .collect();
    let meridians: Vec<usize> = (0..parts)
        .map(|part| {
            let center = match head {
                Head::Rounded => ways[part] * inner + up * low,
                Head::Ball => up * middle,
            };
            draft.arc([rim[part], tops[part]], center, ways[part].cross(up))
        })
        .collect();
    let ground = draft.level_plane(DVec3::ZERO);
    let under: Vec<_> = floor.iter().rev().map(|arc| (*arc, false)).collect();
    let mut faces = vec![draft.face(ground, false, &[&under])];
    if !crown.is_empty() {
        let lid = draft.level_plane(up * high);
        let over: Vec<_> = crown.iter().map(|arc| (*arc, true)).collect();
        faces.push(draft.face(lid, true, &[&over]));
    }
    for part in 0..parts {
        let wall = draft.upright_cylinder(DVec3::ZERO, radius);
        let side = [
            (floor[part], true),
            (rulings[next(part)], true),
            (rims[part], false),
            (rulings[part], false),
        ];
        faces.push(draft.face(wall, true, &[&side]));
        let seat = |draft: &mut Draft, height: f64| draft.placement(up * height, up, DVec3::X);
        let mut over = vec![(rims[part], true), (meridians[next(part)], true)];
        let surface = match head {
            Head::Rounded => {
                over.push((crown[part], false));
                let seat = seat(&mut draft, low);
                format!("TOROIDAL_SURFACE('',#{seat},{inner:?},{round:?})")
            }
            Head::Ball => {
                let seat = seat(&mut draft, middle);
                format!("SPHERICAL_SURFACE('',#{seat},{ball:?})")
            }
        };
        over.push((meridians[part], false));
        let surface = draft.add(surface);
        faces.push(draft.face(surface, true, &[&over]));
    }
    draft.file(&faces)
}
