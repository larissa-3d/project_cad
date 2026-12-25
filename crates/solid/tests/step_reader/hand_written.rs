//! STEP files written by hand, entity by entity, to hold the reader to
//! solids whose every number is known before it reads them.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::iter::{once, repeat_n};

use glam::{DAffine3, DQuat, DVec3};

pub(super) struct Draft {
    lines: Vec<String>,
    pub(super) unit_of_angle: Angle,
    /// Whether its points and its directions are written to ten decimals,
    /// rather than in full.
    pub(super) rounded: bool,
}

/// The unit a file gives its plane angles in.
#[derive(Clone, Copy, Debug)]
pub enum Angle {
    Radian,
    Degree,
}

impl Angle {
    pub(super) fn in_a_radian(self) -> f64 {
        match self {
            Angle::Radian => 1.0,
            Angle::Degree => 1f64.to_degrees(),
        }
    }
}

impl Draft {
    pub(super) fn new() -> Draft {
        Draft {
            lines: Vec::new(),
            unit_of_angle: Angle::Radian,
            rounded: false,
        }
    }

    fn as_written(&self, vector: DVec3) -> DVec3 {
        match self.rounded {
            true => to_ten_decimals(vector),
            false => vector,
        }
    }

    pub(super) fn add(&mut self, entity: String) -> usize {
        self.lines.push(entity);
        self.lines.len()
    }

    pub(super) fn point(&mut self, at: DVec3) -> usize {
        let at = self.as_written(at);
        self.add(format!(
            "CARTESIAN_POINT('',({:?},{:?},{:?}))",
            at.x, at.y, at.z
        ))
    }

    pub(super) fn direction(&mut self, along: DVec3) -> usize {
        let along = self.as_written(along);
        self.add(format!(
            "DIRECTION('',({:?},{:?},{:?}))",
            along.x, along.y, along.z
        ))
    }

    pub(super) fn placement(&mut self, origin: DVec3, z: DVec3, x: DVec3) -> usize {
        let (origin, z, x) = (self.point(origin), self.direction(z), self.direction(x));
        self.add(format!("AXIS2_PLACEMENT_3D('',#{origin},#{z},#{x})"))
    }

    pub(super) fn vertex(&mut self, at: DVec3) -> usize {
        let point = self.point(at);
        self.add(format!("VERTEX_POINT('',#{point})"))
    }

    pub(super) fn straight(
        &mut self,
        (start, from): (usize, DVec3),
        (end, to): (usize, DVec3),
    ) -> usize {
        let origin = self.point(from);
        let along = self.direction(to - from);
        let vector = self.add(format!("VECTOR('',#{along},{:?})", (to - from).length()));
        let line = self.add(format!("LINE('',#{origin},#{vector})"));
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{line},.T.)"))
    }

    /// The arc about `axis` from one vertex to another.
    pub(super) fn arc(
        &mut self,
        [start, end]: [(usize, DVec3); 2],
        center: DVec3,
        axis: DVec3,
    ) -> usize {
        let from = start.1 - center;
        let placement = self.placement(center, axis, from.normalize());
        let circle = self.add(format!("CIRCLE('',#{placement},{:?})", from.length()));
        self.add(format!(
            "EDGE_CURVE('',#{},#{},#{circle},.T.)",
            start.0, end.0
        ))
    }

    pub(super) fn face(
        &mut self,
        surface: usize,
        same_sense: bool,
        loops: &[&[(usize, bool)]],
    ) -> usize {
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

    pub(super) fn circle(&mut self, center: DVec3, radius: f64) -> usize {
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
    pub(super) fn arc_written(
        &mut self,
        centre: DVec3,
        start: (usize, DVec3),
        end: (usize, DVec3),
        written: Arc,
    ) -> usize {
        let axis = (start.1 - centre).cross(end.1 - centre).normalize();
        self.arc_about(axis, centre, start, end, written)
    }

    /// The arc about `centre` from one vertex to the next, turning
    /// anticlockwise about `axis`, up to half a turn. Written as a B-spline
    /// it keeps four spans to each quarter turn, so that a half circle strays
    /// no further off its circle than a quarter does.
    pub(super) fn arc_about(
        &mut self,
        axis: DVec3,
        centre: DVec3,
        (start, from): (usize, DVec3),
        (end, to): (usize, DVec3),
        written: Arc,
    ) -> usize {
        let (first, last) = (from - centre, to - centre);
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
                let sweep = (first.cross(last).dot(axis))
                    .atan2(first.dot(last))
                    .rem_euclid(TAU);
                let spans = 4 * (sweep / FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
                let span = sweep / spans as f64;
                let third = radius * span / 3.0;
                let across = axis.cross(first);
                let mut poles = vec![from];
                for point in 0..=spans {
                    let (sine, cosine) = (span * point as f64).sin_cos();
                    let at = centre + first * cosine + across * sine + axis * lifted;
                    let along = (across * cosine - first * sine) / radius * third;
                    if point > 0 {
                        poles.push(at - along);
                    }
                    if point < spans {
                        poles.push(at + along);
                    }
                }
                poles.push(to);
                let poles: Vec<String> = poles
                    .iter()
                    .map(|pole| format!("#{}", self.point(to_ten_decimals(*pole))))
                    .collect();
                let knots: Vec<String> = (0..=spans)
                    .map(|knot| format!("{:?}", ten_decimals(radius * span * knot as f64)))
                    .collect();
                let held: Vec<String> = once(4)
                    .chain(repeat_n(2, spans - 1))
                    .chain(once(4))
                    .map(|held| held.to_string())
                    .collect();
                self.add(format!(
                    "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.U.,({}),({}),\
                     .UNSPECIFIED.)",
                    poles.join(","),
                    held.join(","),
                    knots.join(",")
                ))
            }
        };
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{curve},.T.)"))
    }

    pub(super) fn level_plane(&mut self, at: DVec3) -> usize {
        let placement = self.placement(at, DVec3::Z, DVec3::X);
        self.add(format!("PLANE('',#{placement})"))
    }

    pub(super) fn upright_cylinder(&mut self, foot: DVec3, radius: f64) -> usize {
        let placement = self.placement(foot, DVec3::Z, DVec3::X);
        self.add(format!("CYLINDRICAL_SURFACE('',#{placement},{radius:?})"))
    }

    pub(super) fn file(mut self, faces: &[usize]) -> String {
        let length = self.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".into());
        let mut angle = self.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
        if let Angle::Degree = self.unit_of_angle {
            let turned = 1f64.to_radians();
            let measure = self.add(format!(
                "PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE({turned:?}),#{angle})"
            ));
            let exponents = self.add("DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.)".into());
            angle = self.add(format!(
                "(CONVERSION_BASED_UNIT('DEGREE',#{measure})NAMED_UNIT(#{exponents})\
                 PLANE_ANGLE_UNIT())"
            ));
        }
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

pub(super) fn flag(value: bool) -> &'static str {
    if value { ".T." } else { ".F." }
}

/// How an arc of a circle is written.
#[derive(Clone, Copy)]
pub enum Arc {
    Circle,
    Spline { lifted: f64 },
}

/// A number as CTC-04 writes one.
pub(super) fn ten_decimals(number: f64) -> f64 {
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

/// A manifold solid whose closed shell lists no face, in a file that holds none.
pub fn a_solid_listing_no_face() -> String {
    Draft::new().file(&[])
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
        .map(|(index, written)| {
            draft.arc_written(top, corners[index], corners[(index + 1) % 4], *written)
        })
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
    let foot_corner = draft.arc_written(around(-5.0), c0, d0, Arc::Circle);
    let foot_left = draft.straight(d0, a0);
    let [up_a, up_b, up_c, up_d] =
        [(a0, a2), (b0, b1), (c0, c1), (d0, d1)].map(|(low, high)| draft.straight(low, high));
    let brow_flank = draft.straight(b1, c1);
    let brow_corner = draft.arc_written(around(0.0), c1, d1, written);
    let top_front = draft.straight(a2, b2);
    let top_flank = draft.straight(b2, c2);
    let top_corner = draft.arc_written(around(5.0), c2, d2, written);
    let top_left = draft.straight(d2, a2);
    let round_front = draft.arc_written(at(8.0, -20.0, 0.0), b1, b2, Arc::Circle);
    let shared = draft.arc_written(at(8.0, 0.0, 0.0), c1, c2, written);
    let round_left = draft.arc_written(at(0.0, 8.0, 0.0), d1, d2, written);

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

/// Where the rod of [`a_bent_rod`] goes past its first bend.
#[derive(Clone, Copy, Debug)]
pub enum Past {
    /// Straight on along -X for 10.
    Straight,
    /// Up into a second bend of the same radius, square to the first.
    Bent,
}

/// A round rod of radius 5 running 10 along Y, bent a quarter turn at a radius
/// of 8 about the Z axis towards -X, then `past`; the whole stood by `stand`.
/// Each of its four rims is written in `arcs` equal arcs from a first corner:
/// with four of them, or on the second bend with two, a corner of the rim
/// stands on the inner equator of the ring it bounds.
pub fn a_bent_rod(past: Past, arcs: usize, stand: DAffine3) -> String {
    let mut draft = Draft::new();
    let (radius, bend, long) = (5.0, 8.0, 10.0);
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    let at = |point: DVec3| stand.transform_point3(point);
    let along = |way: DVec3| stand.transform_vector3(way);
    let bent = matches!(past, Past::Bent);
    let (last, onward, first) = if bent {
        (DVec3::new(-bend, bend, bend), z, x)
    } else {
        (DVec3::new(-long, bend, 0.0), -x, z)
    };
    let rims = [
        (DVec3::new(bend, -long, 0.0), y, z),
        (DVec3::new(bend, 0.0, 0.0), y, z),
        (DVec3::new(0.0, bend, 0.0), -x, z),
        (last, onward, first),
    ]
    .map(|(center, onward, first)| {
        let aside = onward.cross(first);
        let corners: Vec<(usize, DVec3)> = [first, aside, -first, -aside]
            .into_iter()
            .step_by(4 / arcs)
            .map(|way| at(center + way * radius))
            .map(|corner| (draft.vertex(corner), corner))
            .collect();
        (0..arcs)
            .map(|arc| {
                let ends = [corners[arc], corners[(arc + 1) % arcs]];
                draft.arc(ends, at(center), along(onward))
            })
            .collect::<Vec<usize>>()
    });
    let ahead =
        |rim: usize| -> Vec<(usize, bool)> { rims[rim].iter().map(|arc| (*arc, true)).collect() };
    let back = |rim: usize| -> Vec<(usize, bool)> {
        rims[rim].iter().rev().map(|arc| (*arc, false)).collect()
    };
    let mut seat = |origin: DVec3, axis: DVec3, first: DVec3| {
        draft.placement(at(origin), along(axis), along(first))
    };
    let seats = [
        seat(DVec3::new(bend, -long, 0.0), -y, x),
        seat(DVec3::new(bend, -long, 0.0), y, x),
        seat(DVec3::ZERO, z, x),
        if bent {
            seat(DVec3::new(0.0, bend, bend), -y, x)
        } else {
            seat(DVec3::new(0.0, bend, 0.0), -x, y)
        },
        seat(last, onward, first),
    ];
    let rod = format!("CYLINDRICAL_SURFACE('',#{},{radius:?})", seats[1]);
    let ring = |seat: usize| format!("TOROIDAL_SURFACE('',#{seat},{bend:?},{radius:?})");
    let onto = if bent {
        ring(seats[3])
    } else {
        format!("CYLINDRICAL_SURFACE('',#{},{radius:?})", seats[3])
    };
    let surfaces = [
        format!("PLANE('',#{})", seats[0]),
        rod,
        ring(seats[2]),
        onto,
        format!("PLANE('',#{})", seats[4]),
    ]
    .map(|surface| draft.add(surface));
    let faces = [
        draft.face(surfaces[0], true, &[&back(0)]),
        draft.face(surfaces[1], true, &[&ahead(0), &back(1)]),
        draft.face(surfaces[2], true, &[&ahead(1), &back(2)]),
        draft.face(surfaces[3], true, &[&ahead(2), &back(3)]),
        draft.face(surfaces[4], true, &[&ahead(3)]),
    ];
    draft.file(&faces)
}

/// The quarter between X and Y of a disc of radius 8 and height 10 about the Z
/// axis, bored at 3, the top rim of the bore rounded at 0.8. The round is a
/// ring whose inner equator is the edge it leaves the bore along; its axis
/// leans from Z by `lean` along Y, a rounding's worth or nothing.
pub fn a_quarter_of_a_rounded_bore(lean: f64) -> String {
    let mut draft = Draft::new();
    let (bore, wide, height, round) = (3.0, 8.0, 10.0, 0.8);
    let (low, outer) = (height - round, bore + round);
    let up = DVec3::Z;
    let ways = [DVec3::X, DVec3::Y];
    let mut ends_of = |radius: f64, height: f64| {
        ways.map(|way| way * radius + up * height)
            .map(|at| (draft.vertex(at), at))
    };
    let (foot, rim, top) = (
        ends_of(bore, 0.0),
        ends_of(bore, low),
        ends_of(outer, height),
    );
    let (far_foot, far_top) = (ends_of(wide, 0.0), ends_of(wide, height));
    let [foot_arc, rim_arc, top_arc, far_foot_arc, far_top_arc] = [
        (foot, 0.0),
        (rim, low),
        (top, height),
        (far_foot, 0.0),
        (far_top, height),
    ]
    .map(|(ends, height)| draft.arc(ends, up * height, up));
    let [foot_line, wall_line, far_line, top_line] = [
        (foot, far_foot),
        (foot, rim),
        (far_foot, far_top),
        (top, far_top),
    ]
    .map(|(from, to)| [0, 1].map(|side| draft.straight(from[side], to[side])));
    let meridian = [0, 1].map(|side| {
        let center = ways[side] * outer + up * low;
        draft.arc([rim[side], top[side]], center, -ways[side].cross(up))
    });
    let mut flat = |origin: DVec3, facing: DVec3, first: DVec3| {
        let seat = draft.placement(origin, facing, first);
        draft.add(format!("PLANE('',#{seat})"))
    };
    let flats = [
        flat(DVec3::ZERO, -up, DVec3::X),
        flat(up * height, up, DVec3::X),
        flat(DVec3::ZERO, -DVec3::Y, DVec3::X),
        flat(DVec3::ZERO, -DVec3::X, DVec3::Y),
    ];
    let near = draft.upright_cylinder(DVec3::ZERO, bore);
    let far = draft.upright_cylinder(DVec3::ZERO, wide);
    let seat = draft.placement(up * low, DVec3::new(0.0, lean, 1.0), DVec3::X);
    let ring = draft.add(format!("TOROIDAL_SURFACE('',#{seat},{outer:?},{round:?})"));
    let under = [
        (foot_arc, true),
        (foot_line[1], true),
        (far_foot_arc, false),
        (foot_line[0], false),
    ];
    let over = [
        (top_arc, false),
        (top_line[0], true),
        (far_top_arc, true),
        (top_line[1], false),
    ];
    let along_x = [
        (foot_line[0], true),
        (far_line[0], true),
        (top_line[0], false),
        (meridian[0], false),
        (wall_line[0], false),
    ];
    let along_y = [
        (foot_line[1], false),
        (wall_line[1], true),
        (meridian[1], true),
        (top_line[1], true),
        (far_line[1], false),
    ];
    let bored = [
        (foot_arc, false),
        (wall_line[0], true),
        (rim_arc, true),
        (wall_line[1], false),
    ];
    let outside = [
        (far_foot_arc, true),
        (far_line[1], true),
        (far_top_arc, false),
        (far_line[0], false),
    ];
    let rounded = [
        (rim_arc, false),
        (meridian[0], true),
        (top_arc, true),
        (meridian[1], false),
    ];
    let faces = [
        draft.face(flats[0], true, &[&under]),
        draft.face(flats[1], true, &[&over]),
        draft.face(flats[2], true, &[&along_x]),
        draft.face(flats[3], true, &[&along_y]),
        draft.face(near, false, &[&bored]),
        draft.face(far, true, &[&outside]),
        draft.face(ring, true, &[&rounded]),
    ];
    draft.file(&faces)
}

/// The half of the ball of radius 5 about the origin that stands along +Y, its
/// sphere written about `axis`: one square to Y has both its poles on the rim
/// of the flat. The rim is one circle, its corner at (5, 0, 0).
pub fn half_a_ball(axis: DVec3) -> String {
    let mut draft = Draft::new();
    let corner = DVec3::X * 5.0;
    let corner = (draft.vertex(corner), corner);
    let rim = draft.arc([corner, corner], DVec3::ZERO, DVec3::Y);
    let flat = draft.placement(DVec3::ZERO, DVec3::NEG_Y, DVec3::X);
    let flat = draft.add(format!("PLANE('',#{flat})"));
    let seat = draft.placement(DVec3::ZERO, axis, axis.any_orthonormal_vector());
    let ball = draft.add(format!("SPHERICAL_SURFACE('',#{seat},5.)"));
    let faces = [
        draft.face(flat, true, &[&[(rim, false)]]),
        draft.face(ball, true, &[&[(rim, true)]]),
    ];
    draft.file(&faces)
}

/// The half of the ball of radius 9 about (512, -323, 415) that stands along
/// +Y, its sphere written about Z: its poles stand on the rim of the flat, which
/// is two half circles joined at them, the one at the south pole `off` from
/// where the circle runs, along -X.
pub fn half_a_ball_in_two_arcs_joined_at_its_poles(off: f64) -> String {
    let mut draft = Draft::new();
    let (center, radius) = (DVec3::new(512.0, -323.0, 415.0), 9.0);
    let north = center + DVec3::Z * radius;
    let south = center - DVec3::Z * radius - DVec3::X * off;
    let [north, south] = [north, south].map(|pole| (draft.vertex(pole), pole));
    let mut half = |from: (usize, DVec3), to: (usize, DVec3)| {
        let seat = draft.placement(center, DVec3::Y, DVec3::X);
        let circle = draft.add(format!("CIRCLE('',#{seat},{radius:?})"));
        draft.add(format!(
            "EDGE_CURVE('',#{},#{},#{circle},.T.)",
            from.0, to.0
        ))
    };
    let (by_the_east, by_the_west) = (half(north, south), half(south, north));
    let flat = draft.placement(center, DVec3::NEG_Y, DVec3::X);
    let flat = draft.add(format!("PLANE('',#{flat})"));
    let seat = draft.placement(center, DVec3::Z, DVec3::X);
    let ball = draft.add(format!("SPHERICAL_SURFACE('',#{seat},{radius:?})"));
    let faces = [
        draft.face(flat, true, &[&[(by_the_west, false), (by_the_east, false)]]),
        draft.face(ball, true, &[&[(by_the_east, true), (by_the_west, true)]]),
    ];
    draft.file(&faces)
}

/// A pin of radius 5 standing on the ground up to 10 under half a ball of the
/// same radius, whose sphere is written about `axis`: a level one has both its
/// poles on the rim the ball stands on. The rim is four quarters of a circle,
/// from X.
pub fn a_pin_under_half_a_ball(axis: DVec3) -> String {
    let mut draft = Draft::new();
    let (radius, up) = (5.0, DVec3::Z);
    let middle = up * 10.0;
    let foot = draft.circle(DVec3::ZERO, radius);
    let corners = [DVec3::X, DVec3::Y, DVec3::NEG_X, DVec3::NEG_Y]
        .map(|way| middle + way * radius)
        .map(|corner| (draft.vertex(corner), corner));
    let rim = [0, 1, 2, 3].map(|arc| draft.arc([corners[arc], corners[(arc + 1) % 4]], middle, up));
    let ground = draft.level_plane(DVec3::ZERO);
    let wall = draft.upright_cylinder(DVec3::ZERO, radius);
    let seat = draft.placement(middle, axis, axis.any_orthonormal_vector());
    let ball = draft.add(format!("SPHERICAL_SURFACE('',#{seat},{radius:?})"));
    let under = rim.map(|arc| (arc, true));
    let mut over = rim.map(|arc| (arc, false));
    over.reverse();
    let faces = [
        draft.face(ground, false, &[&[(foot, false)]]),
        draft.face(wall, true, &[&[(foot, true)], &over]),
        draft.face(ball, true, &[&under]),
    ];
    draft.file(&faces)
}
