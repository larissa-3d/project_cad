//! STEP files written by hand, entity by entity, to hold the reader to
//! solids whose every number is known before it reads them.

use glam::{DQuat, DVec3};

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

    /// The arc about `centre` from one vertex to the next, less than half a
    /// turn: the circle itself, or the B-spline NIST's CTC-04 writes a
    /// quarter of a circle as. That one is cubic, of four spans between five
    /// points of the arc, its knots counting the length along it, each inner
    /// pole a third of a span along the tangent at a point, and strays a few
    /// ten-thousandths of a millimetre off the circle. `lifted` is how far
    /// its inner poles are moved along the arc's own axis.
    fn arc(
        &mut self,
        centre: DVec3,
        (start, from): (usize, DVec3),
        (end, to): (usize, DVec3),
        written: Arc,
    ) -> usize {
        let (first, last) = (from - centre, to - centre);
        let axis = first.cross(last).normalize();
        let radius = first.length();
        let curve = match written {
            Arc::Circle => {
                let placement = self.placement(centre, to_ten_decimals(axis), first / radius);
                self.add(format!(
                    "CIRCLE('',#{placement},{:?})",
                    ten_decimals(radius)
                ))
            }
            Arc::Spline { lifted } => {
                let span = first.angle_between(last) / 4.0;
                let third = radius * span / 3.0;
                let across = axis.cross(first);
                let mut poles = vec![from];
                for point in 0..=4 {
                    let (sine, cosine) = (span * f64::from(point)).sin_cos();
                    let at = centre + first * cosine + across * sine + axis * lifted;
                    let along = (across * cosine - first * sine) / radius * third;
                    if point > 0 {
                        poles.push(at - along);
                    }
                    if point < 4 {
                        poles.push(at + along);
                    }
                }
                poles.push(to);
                let poles: Vec<String> = poles
                    .iter()
                    .map(|pole| format!("#{}", self.point(to_ten_decimals(*pole))))
                    .collect();
                let knots: Vec<String> = (0..=4)
                    .map(|knot| format!("{:?}", ten_decimals(radius * span * f64::from(knot))))
                    .collect();
                self.add(format!(
                    "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.U.,(4,2,2,2,4),({}),\
                     .UNSPECIFIED.)",
                    poles.join(","),
                    knots.join(",")
                ))
            }
        };
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{curve},.T.)"))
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

/// How an arc of a circle is written.
#[derive(Clone, Copy)]
pub enum Arc {
    Circle,
    Spline { lifted: f64 },
}

/// A number as CTC-04 writes one.
fn ten_decimals(number: f64) -> f64 {
    (number * 1e10).round() / 1e10
}

fn to_ten_decimals(at: DVec3) -> DVec3 {
    DVec3::new(ten_decimals(at.x), ten_decimals(at.y), ten_decimals(at.z))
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

/// A pin of radius 5 standing on the origin, 10 high to the rim it shares
/// with the half ball about (0, 0, 10) that domes it: `ball` is the radius of
/// that ball, 5 where it touches the pin's wall all along the rim, and `axis`
/// the way its own axis runs. The four quarters of the rim are written as
/// `quarters` say, from the X axis on.
pub fn domed_pin(ball: f64, axis: DVec3, quarters: [Arc; 4]) -> String {
    let mut draft = Draft::new();
    let top = DVec3::Z * 10.0;
    let floor = draft.circle(DVec3::ZERO, 5.0);
    let ways = [DVec3::X, DVec3::Y, DVec3::NEG_X, DVec3::NEG_Y];
    let corners = ways.map(|way| {
        let at = top + way * 5.0;
        (draft.vertex(at), at)
    });
    let rim: Vec<usize> = quarters
        .iter()
        .enumerate()
        .map(|(index, written)| draft.arc(top, corners[index], corners[(index + 1) % 4], *written))
        .collect();
    let under = draft.level_plane(DVec3::ZERO);
    let wall = draft.upright_cylinder(DVec3::ZERO, 5.0);
    let dome = draft.placement(top, axis, axis.any_orthonormal_vector());
    let dome = draft.add(format!("SPHERICAL_SURFACE('',#{dome},{ball:?})"));
    let round: Vec<(usize, bool)> = rim.iter().map(|edge| (*edge, true)).collect();
    let back: Vec<(usize, bool)> = rim.iter().rev().map(|edge| (*edge, false)).collect();
    let faces = [
        draft.face(under, false, &[&[(floor, false)]]),
        draft.face(wall, true, &[&[(floor, true)], &back]),
        draft.face(dome, true, &[&round]),
    ];
    draft.file(&faces)
}

/// A slab 10 high whose top edge is rounded 5 along a straight flank and on
/// round the corner after it, a quarter turn of radius 13. The round is a
/// cylinder of radius 5 and then a ring of radii 8 and 5, which touch all
/// along the quarter circle they share, as the two faces of CTC-04 at its
/// edge #8527 do.
///
/// Drawn about the ring's axis, the flank runs 20 along Y to the corner,
/// which turns from X to Y. It is then turned `turned` about that axis, laid
/// with the ring centred where CTC-04's is, and written to ten decimals, the
/// cylinder from a point of its axis as far down it as CTC-04's. The arcs
/// around the ring are written as `written` says, the others as circles.
pub fn slab_rounded_round_a_corner(turned: f64, written: Arc) -> String {
    let mut draft = Draft::new();
    let ring = DVec3::new(133.0, 518.7533462891, -5.0);
    let way = |x: f64, y: f64, z: f64| {
        to_ten_decimals(DQuat::from_rotation_z(turned) * DVec3::new(x, y, z))
    };
    let at = |x: f64, y: f64, z: f64| {
        to_ten_decimals(ring + DQuat::from_rotation_z(turned) * DVec3::new(x, y, z))
    };
    let mut corner = |x: f64, y: f64, z: f64| (draft.vertex(at(x, y, z)), at(x, y, z));
    let foot =
        [(0.0, -20.0), (13.0, -20.0), (13.0, 0.0), (0.0, 13.0)].map(|(x, y)| corner(x, y, -5.0));
    let [b1, c1, d1] = [(13.0, -20.0), (13.0, 0.0), (0.0, 13.0)].map(|(x, y)| corner(x, y, 0.0));
    let top = [(0.0, -20.0), (8.0, -20.0), (8.0, 0.0), (0.0, 8.0)].map(|(x, y)| corner(x, y, 5.0));
    let ([a0, b0, c0, d0], [a2, b2, c2, d2]) = (foot, top);
    let around = |z: f64| at(0.0, 0.0, z);

    let foot_front = draft.straight(a0, b0);
    let foot_flank = draft.straight(b0, c0);
    let foot_corner = draft.arc(around(-5.0), c0, d0, Arc::Circle);
    let foot_left = draft.straight(d0, a0);
    let [up_a, up_b, up_c, up_d] =
        [(a0, a2), (b0, b1), (c0, c1), (d0, d1)].map(|(low, high)| draft.straight(low, high));
    let brow_flank = draft.straight(b1, c1);
    let brow_corner = draft.arc(around(0.0), c1, d1, written);
    let top_front = draft.straight(a2, b2);
    let top_flank = draft.straight(b2, c2);
    let top_corner = draft.arc(around(5.0), c2, d2, written);
    let top_left = draft.straight(d2, a2);
    let round_front = draft.arc(at(8.0, -20.0, 0.0), b1, b2, Arc::Circle);
    let shared = draft.arc(at(8.0, 0.0, 0.0), c1, c2, written);
    let round_left = draft.arc(at(0.0, 8.0, 0.0), d1, d2, written);

    let (x, y, z) = (way(1.0, 0.0, 0.0), way(0.0, 1.0, 0.0), DVec3::Z);
    let mut plane = |on: DVec3, normal: DVec3, along: DVec3| {
        let placement = draft.placement(on, normal, along);
        draft.add(format!("PLANE('',#{placement})"))
    };
    let under = plane(around(-5.0), -z, x);
    let over = plane(around(5.0), z, x);
    let front = plane(at(0.0, -20.0, 0.0), -y, x);
    let left = plane(around(0.0), -x, y);
    let flank = plane(at(13.0, 0.0, 0.0), x, y);
    let wall = draft.upright_cylinder(around(-5.0), 13.0);
    let along = draft.placement(at(8.0, -128.753_346_289_1, 0.0), y, x);
    let along = draft.add(format!("CYLINDRICAL_SURFACE('',#{along},5.0)"));
    let turning = draft.placement(around(0.0), z, -x);
    let turning = draft.add(format!("TOROIDAL_SURFACE('',#{turning},8.0,5.0)"));
    let loops: [(usize, &[(usize, bool)]); 8] = [
        (
            under,
            &[
                (foot_left, false),
                (foot_corner, false),
                (foot_flank, false),
                (foot_front, false),
            ],
        ),
        (
            over,
            &[
                (top_front, true),
                (top_flank, true),
                (top_corner, true),
                (top_left, true),
            ],
        ),
        (
            front,
            &[
                (foot_front, true),
                (up_b, true),
                (round_front, true),
                (top_front, false),
                (up_a, false),
            ],
        ),
        (
            left,
            &[
                (foot_left, true),
                (up_a, true),
                (top_left, false),
                (round_left, false),
                (up_d, false),
            ],
        ),
        (
            flank,
            &[
                (foot_flank, true),
                (up_c, true),
                (brow_flank, false),
                (up_b, false),
            ],
        ),
        (
            wall,
            &[
                (foot_corner, true),
                (up_d, true),
                (brow_corner, false),
                (up_c, false),
            ],
        ),
        (
            along,
            &[
                (brow_flank, true),
                (shared, true),
                (top_flank, false),
                (round_front, false),
            ],
        ),
        (
            turning,
            &[
                (brow_corner, true),
                (round_left, true),
                (top_corner, false),
                (shared, false),
            ],
        ),
    ];
    let faces = loops.map(|(surface, edges)| draft.face(surface, true, &[edges]));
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
