//! A block with one feature as thin as it is asked to be — a ledge, a wall, a
//! ring of land — written to STEP, and the corner of it furthest from that
//! feature moved off the edges that end there, as another program leaves one:
//! what the slack the corner asks for makes of the feature.

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::{Body, Declined, Loop, step};

use super::text::{Exchange, Value, parse};

/// The block's far corner, the one moved.
const CORNER: DVec3 = DVec3::new(40.0, 30.0, 20.0);

/// The end face the corner is pulled out of.
const END: f64 = 30.0 * 20.0;

/// Where a post of radius 2 goes through the block clear of every feature.
const CLEAR: [f64; 2] = [35.0, 8.0];

type Made = Result<Body, Declined>;

pub struct Feature {
    pub what: &'static str,
    /// The block with the feature so many millimetres thin.
    made: fn(f64) -> Made,
}

/// A step, a land or a wall that two corners, two whole circles bounding one
/// face, or the wall behind the middle of a face tell the thinness of.
pub const PLAIN: [Feature; 7] = [
    Feature {
        what: "a ledge cut into its top",
        made: |thin| block().difference(&cuboid([-1.0, -1.0, 20.0 - thin], [15.0, 15.0, 21.0])),
    },
    Feature {
        what: "a pad raised on its top",
        made: |thin| block().union(&cuboid([5.0, 5.0, 19.0], [15.0, 15.0, 20.0 + thin])),
    },
    Feature {
        what: "a wall left between a pocket and its front",
        made: |thin| block().difference(&cuboid([5.0, thin, 5.0], [15.0, 12.0, 21.0])),
    },
    Feature {
        what: "a slit sawn into its side",
        made: |thin| block().difference(&cuboid([-1.0, 8.0, 5.0], [12.0, 8.0 + thin, 21.0])),
    },
    Feature {
        what: "a floor left under a cavity",
        made: |thin| block().difference(&cuboid([5.0, 5.0, thin], [15.0, 12.0, 12.0])),
    },
    Feature {
        what: "a step in a bore",
        made: |thin| {
            (block().difference(&post([9.0, 9.0], 3.0, -1.0, 21.0))?).difference(&post(
                [9.0, 9.0],
                3.0 + thin,
                10.0,
                21.0,
            ))
        },
    },
    Feature {
        what: "a tube standing on it",
        made: |thin| {
            (block().union(&post([9.0, 9.0], 4.0 + thin, 19.0, 26.0))?).difference(&post(
                [9.0, 9.0],
                4.0,
                8.0,
                27.0,
            ))
        },
    },
];

/// Lands no two whole circles bound and no two corners stand near one another
/// on: between two ellipses, between the two curves two posts meet a round
/// floor along, and between two pockets of which only one side is near.
pub const LANDS: [Feature; 4] = [
    Feature {
        what: "a step between two ellipses, on a slanted floor",
        made: |thin| {
            let slanted = leaning(DVec3::new(9.0, 9.0, 12.0), 30.0);
            let wide = post([9.0, 9.0], 4.0 + thin, 4.0, 21.0).difference(&under(slanted))?;
            (block().difference(&post([9.0, 9.0], 4.0, -1.0, 21.0))?).difference(&wide)
        },
    },
    Feature {
        what: "a step between two ellipses, round a leaning bore",
        made: |thin| {
            let middle = DVec3::new(11.0, 9.0, 10.0);
            let along = leaning(middle, 20.0);
            let foot = Frame {
                origin: middle - along.u.cross(along.v) * 20.0,
                ..along
            };
            let bore = |radius| raised(Contour::circle(DVec2::ZERO, radius), foot, 40.0);
            let wide = bore(3.0 + thin).difference(&under(leaning(middle, 0.0)))?;
            (block().difference(&bore(3.0))?).difference(&wide)
        },
    },
    Feature {
        what: "a step between two meets, on a round floor",
        made: |thin| {
            let across = |radius| {
                let foot = Frame {
                    origin: DVec3::new(12.0, -1.0, 8.0),
                    u: DVec3::Z,
                    v: DVec3::X,
                };
                raised(Contour::circle(DVec2::ZERO, radius), foot, 32.0)
            };
            let wide = post([12.0, 12.0], 2.0 + thin, 8.0, 21.0).difference(&across(7.0))?;
            (block().difference(&across(5.0))?)
                .difference(&post([12.0, 12.0], 2.0, 8.0, 21.0))?
                .difference(&wide)
        },
    },
    Feature {
        what: "a step along one side of a pocket let into a wider one",
        made: |thin| {
            (block().difference(&cuboid([10.0, 10.0, -1.0], [20.0, 20.0, 21.0]))?)
                .difference(&cuboid([5.0, 10.0 - thin, 12.0], [25.0, 25.0, 21.0]))
        },
    },
];

/// Walls whose two faces look at each other away from the middle of both.
pub const WALLS: [Feature; 3] = [
    Feature {
        what: "a wall left where a pocket passes the end of a notch",
        made: |thin| {
            (block().difference(&cuboid([-1.0, -1.0, -1.0], [18.0, 10.0, 21.0]))?)
                .difference(&cuboid([16.0, 10.0 + thin, 5.0], [30.0, 22.0, 21.0]))
        },
    },
    Feature {
        what: "a wall left where a closed cavity passes the end of a notch",
        made: |thin| {
            (block().difference(&cuboid([-1.0, -1.0, -1.0], [18.0, 10.0, 21.0]))?)
                .difference(&cuboid([16.0, 10.0 + thin, 5.0], [30.0, 22.0, 15.0]))
        },
    },
    Feature {
        what: "a wall left where a shaft passes behind a groove",
        made: |thin| {
            (block().difference(&cuboid([-1.0, -1.0, 14.0], [30.0, 10.0, 18.0]))?)
                .difference(&cuboid([5.0, 10.0 + thin, -1.0], [9.0, 22.0, 21.0]))
        },
    },
];

/// One face with two walls behind it, or one floor two bores are let in to:
/// the first thick, the middle of the face being there where it is a wall, and
/// the second thin.
pub const BESIDE_A_THICK_ONE: [Feature; 3] = [
    Feature {
        what: "a wall left between a notch and the second of two pockets",
        made: |thin| {
            (block().difference(&cuboid([-1.0, -1.0, -1.0], [18.0, 10.0, 21.0]))?)
                .difference(&cuboid([2.0, 14.0, 5.0], [12.0, 22.0, 21.0]))?
                .difference(&cuboid([16.0, 10.0 + thin, 5.0], [30.0, 22.0, 21.0]))
        },
    },
    Feature {
        what: "a step in the second of two bores let in as deep",
        made: |thin| {
            let mut made = block();
            for (at, step) in [([9.0, 9.0], 1.5), ([24.0, 9.0], thin)] {
                made = (made.difference(&post(at, 3.0, -1.0, 21.0))?).difference(&post(
                    at,
                    3.0 + step,
                    10.0,
                    21.0,
                ))?;
            }
            Ok(made)
        },
    },
    Feature {
        what: "a wall left between a cavity and the second of two pockets over it",
        made: |thin| {
            (block().difference(&cuboid([4.0, 4.0, 3.0], [30.0, 24.0, 8.0]))?)
                .difference(&cuboid([6.0, 6.0, 12.0], [20.0, 22.0, 21.0]))?
                .difference(&cuboid([24.0, 21.0, 8.0 + thin], [29.0, 29.0, 21.0]))
        },
    },
];

/// The block written to STEP as it was drawn, and with its corner `off` along
/// x, what that is to be opened as, and the edge that takes the blame.
pub struct Written {
    pub drawn: String,
    pub moved: String,
    /// What the block encloses more, its corner moved: the pyramid it raises
    /// on the end face.
    pub raised: f64,
    /// The first the file lists of the edges ending at the corner square to
    /// x, which are off it by the same.
    pub edge: usize,
}

impl Feature {
    pub fn written(&self, thin: f64, off: f64) -> Written {
        let made = (self.made)(thin).unwrap_or_else(|declined| {
            panic!("no block with {} {thin:e} thin: {declined:?}", self.what)
        });
        Written::of(&made, off)
    }
}

impl Written {
    /// `made` is the block with whatever was made of it away from its corner.
    pub fn of(made: &Body, off: f64) -> Written {
        let drawn = step::of(made, 1.0).expect("a body of ours is written");
        let (point, edge) = corner(&drawn);
        Written {
            moved: with_its_point_at(&drawn, point, CORNER + DVec3::X * off),
            drawn,
            raised: END * off / 3.0,
            edge,
        }
    }
}

/// `made` written to STEP, its corner at `at` moved `by`.
pub fn with_its_corner_moved(made: &Body, at: DVec3, by: DVec3) -> String {
    let drawn = step::of(made, 1.0).expect("a body of ours is written");
    let exchange = parse(&drawn).expect("a file of ours is read back");
    let corners: Vec<usize> = (exchange.instances.iter())
        .filter(|(_, records)| records[0].name == "VERTEX_POINT")
        .map(|(&vertex, _)| reference(&exchange, vertex, 1))
        .filter(|&point| exchange.point(point) == Ok(at))
        .collect();
    let [corner] = corners[..] else {
        panic!("{} corners are written at {at}, not one", corners.len());
    };
    with_its_point_at(&drawn, corner, at + by)
}

/// The file with its point `#point` written at `at`, and its uncertainty wide
/// enough that the reader does not refuse the edges there for standing off
/// their faces first.
fn with_its_point_at(file: &str, point: usize, at: DVec3) -> String {
    let [mut placed, mut declared] = [false; 2];
    let moved: Vec<String> = file
        .lines()
        .map(|line| {
            if line.starts_with(&format!("#{point}=")) {
                placed = true;
                return format!(
                    "#{point}=CARTESIAN_POINT('',({:?},{:?},{:?}));",
                    at.x, at.y, at.z
                );
            }
            match line.split_once("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(") {
                Some((before, after)) => {
                    declared = true;
                    let (_, after) = after.split_once(')').expect("the measure closes");
                    format!("{before}UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-05){after}")
                }
                None => line.to_owned(),
            }
        })
        .collect();
    assert!(
        placed && declared,
        "the file writes its points or its uncertainty another way"
    );
    moved.join("\n")
}

/// The post of radius 2 through the block clear of its feature.
pub fn clear_post() -> Body {
    post(CLEAR, 2.0, -1.0, 27.0)
}

/// The number of the point the file writes the block's far corner at, and of
/// the first edge ending there that runs square to x.
fn corner(file: &str) -> (usize, usize) {
    let exchange = parse(file).expect("a file of ours is read back");
    let at_corner = |vertex: usize| {
        let point = reference(&exchange, vertex, 1);
        (exchange.point(point) == Ok(CORNER)).then_some(point)
    };
    let mut found = None;
    let mut square = Vec::new();
    for (&number, records) in &exchange.instances {
        if records[0].name != "EDGE_CURVE" {
            continue;
        }
        let ends = [1, 2].map(|rank| reference(&exchange, number, rank));
        let Some(rank) = ends.iter().position(|&end| at_corner(end).is_some()) else {
            continue;
        };
        found = at_corner(ends[rank]);
        let other = exchange.point(reference(&exchange, ends[1 - rank], 1));
        if other.expect("a vertex stands on a point").x == CORNER.x {
            square.push(number);
        }
    }
    assert_eq!(
        square.len(),
        2,
        "two edges of the block's end at its corner"
    );
    (found.expect("a point at the block's corner"), square[0])
}

fn reference(exchange: &Exchange, number: usize, rank: usize) -> usize {
    match exchange.instances[&number][0].values[rank] {
        Value::Reference(to) => to,
        ref other => panic!("#{number} refers to {other:?}"),
    }
}

pub fn block() -> Body {
    cuboid([0.0; 3], CORNER.to_array())
}

pub fn cuboid(low: [f64; 3], high: [f64; 3]) -> Body {
    let (low, high) = (DVec3::from(low), DVec3::from(high));
    let outline = Contour::rectangle(low.truncate(), high.truncate());
    raised(outline, level(low.z), high.z - low.z)
}

/// A round post standing upright.
pub fn post(at: [f64; 2], radius: f64, low: f64, high: f64) -> Body {
    raised(
        Contour::circle(DVec2::from(at), radius),
        level(low),
        high - low,
    )
}

fn level(height: f64) -> Frame {
    Frame {
        origin: DVec3::Z * height,
        u: DVec3::X,
        v: DVec3::Y,
    }
}

/// The frame at `origin` whose normal leans from upright towards x.
pub fn leaning(origin: DVec3, degrees: f64) -> Frame {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Frame {
        origin,
        u: DVec3::new(cos, 0.0, -sin),
        v: DVec3::Y,
    }
}

/// All there is under the plane of `frame` within a block's length of it.
fn under(frame: Frame) -> Body {
    let outline = Contour::rectangle(DVec2::splat(-40.0), DVec2::splat(40.0));
    raised(outline, frame, -40.0)
}

pub fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    Body::default()
        .tool_raised(&profile, frame, frame.u.cross(frame.v) * height)
        .expect("the exact kernel raises the tool")
}
