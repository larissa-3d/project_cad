//! The writer: an entity a line, numbered in the order it is added, given in
//! millimetres and written in the unit of the file.

use glam::DVec3;

use super::Patch;

#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    Millimetres,
    Inches,
}

impl Unit {
    fn millimetres(self) -> f64 {
        match self {
            Unit::Millimetres => 1.0,
            Unit::Inches => 25.4,
        }
    }
}

/// A vertex, its number and where it stands.
pub type Corner = (usize, DVec3);

pub struct Draft {
    lines: Vec<String>,
    unit: Unit,
}

impl Draft {
    pub fn new(unit: Unit) -> Draft {
        Draft {
            lines: Vec::new(),
            unit,
        }
    }

    pub fn add(&mut self, entity: String) -> usize {
        self.lines.push(entity);
        self.lines.len()
    }

    fn length(&self, millimetres: f64) -> f64 {
        millimetres / self.unit.millimetres()
    }

    fn point(&mut self, at: DVec3) -> usize {
        let [x, y, z] = at.to_array().map(|each| self.length(each));
        self.add(format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"))
    }

    fn direction(&mut self, along: DVec3) -> usize {
        self.add(format!(
            "DIRECTION('',({:?},{:?},{:?}))",
            along.x, along.y, along.z
        ))
    }

    fn placement(&mut self, origin: DVec3, axis: DVec3, across: DVec3) -> usize {
        let (origin, axis, across) = (
            self.point(origin),
            self.direction(axis),
            self.direction(across),
        );
        self.add(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{axis},#{across})"
        ))
    }

    /// The plane through `origin` facing `normal`.
    pub fn plane(&mut self, origin: DVec3, normal: DVec3) -> usize {
        let across = normal.any_orthonormal_vector();
        let placement = self.placement(origin, normal, across);
        self.add(format!("PLANE('',#{placement})"))
    }

    /// The cylinder of `radius` about the line along `axis` through `origin`.
    pub fn cylinder(&mut self, origin: DVec3, axis: DVec3, radius: f64) -> usize {
        let placement = self.placement(origin, axis, axis.any_orthonormal_vector());
        let radius = self.length(radius);
        self.add(format!("CYLINDRICAL_SURFACE('',#{placement},{radius:?})"))
    }

    pub fn patch(&mut self, patch: &Patch) -> usize {
        let poles = listed(&patch.poles, |&pole| format!("#{}", self.point(pole)));
        let [first, second] = &patch.knots;
        let counts = |knots: &[(f64, usize)]| joined(knots, |knot| knot.1.to_string());
        let values = |knots: &[(f64, usize)]| joined(knots, |knot| format!("{:?}", knot.0));
        let head = format!("{},{},{poles}", patch.degrees[0], patch.degrees[1]);
        let form = ".UNSPECIFIED.,.F.,.F.,.F.";
        let knots = format!(
            "{},{},{},{},.UNSPECIFIED.",
            counts(first),
            counts(second),
            values(first),
            values(second)
        );
        self.add(match &patch.weights {
            None => format!("B_SPLINE_SURFACE_WITH_KNOTS('',{head},{form},{knots})"),
            Some(weights) => format!(
                "(BOUNDED_SURFACE()B_SPLINE_SURFACE({head},{form})\
                 B_SPLINE_SURFACE_WITH_KNOTS({knots})GEOMETRIC_REPRESENTATION_ITEM()\
                 RATIONAL_B_SPLINE_SURFACE({})REPRESENTATION_ITEM('')SURFACE())",
                listed(weights, |weight| format!("{weight:?}"))
            ),
        })
    }

    pub fn vertex(&mut self, at: DVec3) -> Corner {
        let point = self.point(at);
        (self.add(format!("VERTEX_POINT('',#{point})")), at)
    }

    pub fn line(&mut self, (start, from): Corner, (end, to): Corner) -> usize {
        let origin = self.point(from);
        let along = self.direction((to - from).normalize());
        let length = self.length(from.distance(to));
        let vector = self.add(format!("VECTOR('',#{along},{length:?})"));
        let line = self.add(format!("LINE('',#{origin},#{vector})"));
        self.add(format!("EDGE_CURVE('',#{start},#{end},#{line},.T.)"))
    }

    /// The arc from one corner to the other the way that turns about `axis`,
    /// the whole circle where they are one.
    pub fn arc(&mut self, centre: DVec3, axis: DVec3, from: Corner, to: Corner) -> usize {
        let across = (from.1 - centre).normalize();
        let placement = self.placement(centre, axis, across);
        let radius = self.length(from.1.distance(centre));
        let circle = self.add(format!("CIRCLE('',#{placement},{radius:?})"));
        self.add(format!(
            "EDGE_CURVE('',#{},#{},#{circle},.T.)",
            from.0, to.0
        ))
    }

    /// A face named `name`, bounded by one loop of edges each run along its
    /// curve or against it.
    pub fn face(
        &mut self,
        name: &str,
        surface: usize,
        same_sense: bool,
        lap: &[(usize, bool)],
    ) -> usize {
        self.face_with_holes(name, surface, same_sense, &[lap])
    }

    /// The same, bounded by several loops, the outer one first.
    pub fn face_with_holes(
        &mut self,
        name: &str,
        surface: usize,
        same_sense: bool,
        laps: &[&[(usize, bool)]],
    ) -> usize {
        let mut bounds = Vec::new();
        for (rank, lap) in laps.iter().enumerate() {
            let used: Vec<usize> = (lap.iter())
                .map(|&(edge, along)| {
                    self.add(format!("ORIENTED_EDGE('',*,*,#{edge},{})", flag(along)))
                })
                .collect();
            let edges = self.add(format!("EDGE_LOOP('',{})", numbers(&used)));
            let bound = if rank == 0 {
                "FACE_OUTER_BOUND"
            } else {
                "FACE_BOUND"
            };
            bounds.push(self.add(format!("{bound}('',#{edges},.T.)")));
        }
        self.add(format!(
            "ADVANCED_FACE('{name}',{},#{surface},{})",
            numbers(&bounds),
            flag(same_sense)
        ))
    }

    /// The file of the one solid `faces` close.
    pub fn file(mut self, faces: &[usize]) -> String {
        let length = match self.unit {
            Unit::Millimetres => {
                self.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".into())
            }
            Unit::Inches => {
                let metre = self.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.))".into());
                let inch = self.add(format!(
                    "LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.0254),#{metre})"
                ));
                let powers = self.add("DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.)".into());
                self.add(format!(
                    "(CONVERSION_BASED_UNIT('INCH',#{inch})LENGTH_UNIT()NAMED_UNIT(#{powers}))"
                ))
            }
        };
        let angle = self.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
        let solid_angle =
            self.add("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())".into());
        let uncertainty = self.add(format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({:?}),#{length},\
             'distance_accuracy_value','')",
            self.length(1e-7)
        ));
        let context = self.add(format!(
            "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty}))\
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle},#{solid_angle}))\
             REPRESENTATION_CONTEXT('',''))"
        ));
        let shell = self.add(format!("CLOSED_SHELL('',{})", numbers(faces)));
        let solid = self.add(format!("MANIFOLD_SOLID_BREP('',#{shell})"));
        self.add(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{context})"
        ));
        let data: String = (self.lines.iter().enumerate())
            .map(|(rank, line)| format!("#{}={line};\n", rank + 1))
            .collect();
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a hand-written solid'),'2;1');\n\
             FILE_NAME('patches.step','2026-12-30T00:00:00',(''),(''),'','','');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n\
             {data}ENDSEC;\nEND-ISO-10303-21;\n"
        )
    }
}

fn flag(value: bool) -> &'static str {
    if value { ".T." } else { ".F." }
}

fn joined<T>(each: &[T], written: impl FnMut(&T) -> String) -> String {
    let each: Vec<String> = each.iter().map(written).collect();
    format!("({})", each.join(","))
}

fn listed<T>(rows: &[Vec<T>], mut written: impl FnMut(&T) -> String) -> String {
    joined(rows, |row| joined(row, &mut written))
}

fn numbers(each: &[usize]) -> String {
    joined(each, |number| format!("#{number}"))
}
