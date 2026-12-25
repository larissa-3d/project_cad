//! A file whose edges run along bare curves, written again the way
//! OpenCascade writes an edge: along a `SURFACE_CURVE`, its curve in space
//! with a `PCURVE` on each of the two faces it bounds, the same curve in that
//! face's parameters.

use std::collections::BTreeMap;

use glam::{DVec2, DVec3};

use super::geometry::{Surface, at, list, number_of, reference};
use super::held::the_last_of;
use super::text::{Exchange, parse};

/// The file with every one of its edges so. Its faces are planes and
/// cylinders whose edges run along circles and rulings, its angles in
/// radians, and each of its curves is one edge's alone.
pub fn with_its_edges_on_their_faces(text: &str) -> String {
    let exchange = parse(text).expect("the file is one of ISO 10303-21");
    let mut added = Added {
        text,
        exchange: &exchange,
        last: the_last_of(text),
        instances: String::new(),
    };
    let context = added.instance(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(2)PARAMETRIC_REPRESENTATION_CONTEXT()\
         REPRESENTATION_CONTEXT('2D SPACE',''))",
    );
    let mut rewritten = text.to_owned();
    for (edge, faces) in faces_of_each_edge(&exchange) {
        let curve = named(&exchange, edge, 3);
        let on_each = faces.map(|surface| {
            let drawn = exchange.surface(surface, 1.0).expect("a plane, a cylinder");
            let flat = added.in_the_parameters_of(&drawn, curve);
            let alone = added.instance(&format!(
                "DEFINITIONAL_REPRESENTATION('',(#{flat}),#{context})"
            ));
            added.instance(&format!("PCURVE('',#{surface},#{alone})"))
        });
        let [one, other] = on_each;
        let wrapped = added.instance(&format!(
            "SURFACE_CURVE('',#{curve},(#{one},#{other}),.PCURVE_S1.)"
        ));
        let bare = written_as(text, edge);
        let along = bare.replacen(&format!(",#{curve},"), &format!(",#{wrapped},"), 1);
        rewritten = rewritten.replacen(bare, &along, 1);
    }
    let end = "ENDSEC;\nEND-ISO-10303-21;";
    assert_eq!(rewritten.matches(end).count(), 1, "the data ends once");
    rewritten.replace(end, &format!("{}{end}", added.instances))
}

/// What the instance `number` is written as, on a line of its own.
fn written_as(text: &str, number: usize) -> &str {
    let its_own = format!("#{number}=");
    (text.lines())
        .find_map(|line| line.strip_prefix(&its_own)?.strip_suffix(';'))
        .expect("the instance has a line of its own")
}

/// The instance the value at `rank` of the instance `number` names.
fn named(exchange: &Exchange, number: usize, rank: usize) -> usize {
    let [record] = exchange.records(number).expect("an instance") else {
        panic!("#{number} is a complex instance");
    };
    reference(at(record, rank).expect("a value")).expect("an instance named")
}

fn all_named(exchange: &Exchange, number: usize, rank: usize) -> Vec<usize> {
    let [record] = exchange.records(number).expect("an instance") else {
        panic!("#{number} is a complex instance");
    };
    let values = list(at(record, rank).expect("a value")).expect("a list");
    let named = values.iter().map(reference);
    named.collect::<Result<_, _>>().expect("instances named")
}

/// The surfaces of the two faces each edge bounds.
fn faces_of_each_edge(exchange: &Exchange) -> BTreeMap<usize, [usize; 2]> {
    let mut faces: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (&face, records) in &exchange.instances {
        if records[0].name != "ADVANCED_FACE" {
            continue;
        }
        for bound in all_named(exchange, face, 1) {
            for used in all_named(exchange, named(exchange, bound, 1), 1) {
                let edge = named(exchange, used, 3);
                (faces.entry(edge).or_default()).push(named(exchange, face, 2));
            }
        }
    }
    (faces.into_iter())
        .map(|(edge, surfaces)| {
            let two = surfaces.try_into();
            (edge, two.expect("an edge bounds two faces"))
        })
        .collect()
}

/// What is written after the last instance of a file.
struct Added<'a> {
    text: &'a str,
    exchange: &'a Exchange,
    last: usize,
    instances: String,
}

impl Added<'_> {
    fn instance(&mut self, written: &str) -> usize {
        self.last += 1;
        self.instances += &format!("#{}={written};\n", self.last);
        self.last
    }

    fn point(&mut self, at: DVec2) -> usize {
        self.instance(&format!("CARTESIAN_POINT('',({:?},{:?}))", at.x, at.y))
    }

    fn direction(&mut self, along: DVec2) -> usize {
        self.instance(&format!("DIRECTION('',({:?},{:?}))", along.x, along.y))
    }

    fn line(&mut self, from: DVec2, along: DVec2) -> usize {
        let (origin, direction) = (self.point(from), self.direction(along.normalize()));
        let vector = self.instance(&format!("VECTOR('',#{direction},{:?})", along.length()));
        self.instance(&format!("LINE('',#{origin},#{vector})"))
    }

    /// The curve `number`, which lies on `surface`, in its parameters: a
    /// trimmed one as the whole curve underneath, one through points or poles
    /// as the same one through theirs.
    fn in_the_parameters_of(&mut self, surface: &Surface, number: usize) -> usize {
        let exchange = self.exchange;
        let seen = |point: DVec3| DVec2::from(surface.parameters(point));
        let point = |number: usize| exchange.point(number).expect("a point");
        let records = exchange.records(number).expect("a curve");
        let length = |number: usize, rank: usize| {
            let [record] = exchange.records(number).expect("an instance") else {
                panic!("#{number} is a complex instance");
            };
            number_of(at(record, rank).expect("a value")).expect("a length")
        };
        match records[0].name.as_str() {
            "TRIMMED_CURVE" => self.in_the_parameters_of(surface, named(exchange, number, 1)),
            "LINE" => {
                let (origin, vector) = (named(exchange, number, 1), named(exchange, number, 2));
                let way = (exchange.direction(named(exchange, vector, 1))).expect("a direction");
                let from = point(origin);
                let along = seen(from + way * length(vector, 2)) - seen(from);
                self.line(seen(from), along)
            }
            "CIRCLE" => {
                let placement = exchange.placement(named(exchange, number, 1));
                let (placement, radius) = (placement.expect("a placement"), length(number, 2));
                let start = placement.origin + placement.x * radius;
                match surface {
                    Surface::Plane(plane) => {
                        assert!(plane.z.dot(placement.z) > 0.0, "it runs clockwise there");
                        let center = seen(placement.origin);
                        let (center, toward) = (
                            self.point(center),
                            self.direction((seen(start) - center).normalize()),
                        );
                        let placement =
                            self.instance(&format!("AXIS2_PLACEMENT_2D('',#{center},#{toward})"));
                        self.instance(&format!("CIRCLE('',#{placement},{radius:?})"))
                    }
                    Surface::Cylinder { placement: on, .. } => {
                        let way = placement.z.dot(on.z).signum();
                        self.line(seen(start), DVec2::X * way)
                    }
                    _ => panic!("a circle on neither a plane nor a cylinder"),
                }
            }
            _ => self.through_its_points(surface, number),
        }
    }

    /// A polyline or a B-spline with its points or its poles in the
    /// parameters of `surface`, and all else it says as it says it.
    fn through_its_points(&mut self, surface: &Surface, number: usize) -> usize {
        let exchange = self.exchange;
        let records = exchange.records(number).expect("a curve");
        let through = (records.iter().flat_map(|record| &record.values))
            .find_map(|value| {
                let points = list(value).ok()?;
                let named = points.iter().map(reference);
                named.collect::<Result<Vec<_>, _>>().ok()
            })
            .expect("a curve through points");
        let mut written = written_as(self.text, number).to_owned();
        for point in through {
            let seen = surface.parameters(exchange.point(point).expect("a point"));
            let flat = self.point(DVec2::from(seen));
            for after in [',', ')'] {
                written = written.replace(&format!("#{point}{after}"), &format!("#{flat}{after}"));
            }
        }
        self.instance(&written)
    }
}
