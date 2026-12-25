//! Round bodies standing on the origin along Z, and round hollows opening there
//! in the foot of a round block, written by hand from the rims and the meridians
//! that bound them, the surface of any of their walls set off those by as much
//! as is asked, or its axis an ulp off theirs: another program rounds the numbers
//! of a surface and of its edges each on its own.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use glam::DVec3;

use super::hand_written::Draft;
use super::held::{instance_of, instances, the_last_of};

/// A circle about Z: its radius, nothing at a tip, and how high it stands.
#[derive(Clone, Copy, Debug)]
pub struct Rim {
    pub radius: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// Round the middle of the ball it is part of, on Z at this height.
    Ball(f64),
    Cylinder,
    Cone,
}

/// What a hollow is cut into: a cylinder standing on the origin along Z.
const BLOCK: Rim = Rim {
    radius: 8.0,
    height: 16.0,
};

/// The rims of a body from its foot up, and what stands between each and the
/// next. It is flat at its foot, and at its head where that is no tip.
#[derive(Clone, Debug)]
pub struct Turned {
    pub what: &'static str,
    pub rims: Vec<Rim>,
    pub walls: Vec<Kind>,
    /// Whether it is no body but the room left in [`BLOCK`], open at its foot,
    /// and at its head where it goes all the way up.
    pub hollow: bool,
}

/// How far the surface of a wall is written off its edges.
#[derive(Clone, Copy, Debug, Default)]
pub struct Off {
    pub radius: f64,
    pub moved: DVec3,
    /// In radians, of a cone alone: taken past nought, it opens the other way.
    pub half_angle: f64,
}

/// The faces a wall is written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Parted {
    /// One, between its whole rims.
    Whole,
    /// One, whose loop runs up a seam and back down it.
    Seamed,
    /// Two halves that meet along the plane y = 0, on one surface.
    Halved,
    /// The same, each half on a surface of its own of the same numbers.
    HalvedApart,
}

impl Parted {
    fn parts(self) -> usize {
        match self {
            Parted::Whole | Parted::Seamed => 1,
            Parted::Halved | Parted::HalvedApart => 2,
        }
    }
}

/// An edge of a loop and whether the loop runs along it.
type Used = (usize, bool);

impl Turned {
    pub fn new(what: &'static str, rims: Vec<Rim>, walls: Vec<Kind>) -> Turned {
        Turned {
            what,
            rims,
            walls,
            hollow: false,
        }
    }

    pub fn hollow(what: &'static str, rims: Vec<Rim>, walls: Vec<Kind>) -> Turned {
        Turned {
            hollow: true,
            ..Turned::new(what, rims, walls)
        }
    }

    pub fn volume(&self) -> f64 {
        match self.hollow {
            true => PI * BLOCK.radius * BLOCK.radius * BLOCK.height - self.room(),
            false => self.room(),
        }
    }

    /// What it holds between its walls.
    fn room(&self) -> f64 {
        self.between()
            .map(|(kind, low, high)| {
                let tall = high.height - low.height;
                match kind {
                    Kind::Ball(middle) => {
                        let (from, to) = (low.height - middle, high.height - middle);
                        let radius = low.radius.hypot(from);
                        PI * (radius * radius * tall - (to.powi(3) - from.powi(3)) / 3.0)
                    }
                    Kind::Cylinder => PI * low.radius * low.radius * tall,
                    Kind::Cone => {
                        let (wide, narrow) = (low.radius, high.radius);
                        PI * tall / 3.0 * (wide * wide + wide * narrow + narrow * narrow)
                    }
                }
            })
            .sum()
    }

    /// The area of its walls and of its flats.
    pub fn area(&self) -> f64 {
        let walls: f64 = self
            .between()
            .map(|(kind, low, high)| {
                let tall = high.height - low.height;
                match kind {
                    Kind::Ball(middle) => TAU * low.radius.hypot(low.height - middle) * tall,
                    Kind::Cylinder | Kind::Cone => {
                        PI * (low.radius + high.radius) * tall.hypot(low.radius - high.radius)
                    }
                }
            })
            .sum();
        let [foot, head] = [self.rims[0], self.head()].map(|rim| PI * rim.radius * rim.radius);
        if !self.hollow {
            return walls + foot + head;
        }
        let block = TAU * BLOCK.radius * (BLOCK.radius + BLOCK.height);
        let ceiling = if self.goes_through() { -head } else { head };
        block + walls - foot + ceiling
    }

    /// The faces it has, however many each of its walls is written in.
    pub fn faces(&self) -> usize {
        let flat = usize::from(self.head().radius > 0.0 && !self.goes_through());
        let past_its_walls = if self.hollow { 3 } else { 1 };
        past_its_walls + self.walls.len() + flat
    }

    /// The stretches of matter a line across its axis runs through, midway up a
    /// wall of it.
    pub fn stretches(&self) -> usize {
        if self.hollow { 2 } else { 1 }
    }

    /// How much matter a line square to its axis runs through, that high and
    /// passing `aside` of the axis.
    pub fn across(&self, height: f64, aside: f64) -> f64 {
        let chord = |radius_squared: f64| 2.0 * (radius_squared - aside * aside).sqrt();
        let inside = chord(self.radius_squared(height));
        match self.hollow {
            true => chord(BLOCK.radius * BLOCK.radius) - inside,
            false => inside,
        }
    }

    fn goes_through(&self) -> bool {
        self.hollow && self.head().height == BLOCK.height
    }

    /// The square of the radius of its walls at `height`.
    fn radius_squared(&self, height: f64) -> f64 {
        let (kind, low, high) = (self.between())
            .find(|(_, low, high)| (low.height..=high.height).contains(&height))
            .expect("the body stands that high");
        match kind {
            Kind::Ball(middle) => {
                let radius = low.radius.hypot(low.height - middle);
                radius * radius - (height - middle).powi(2)
            }
            Kind::Cylinder => low.radius * low.radius,
            Kind::Cone => {
                let share = (height - low.height) / (high.height - low.height);
                (low.radius + (high.radius - low.radius) * share).powi(2)
            }
        }
    }

    /// Its file, each of its walls `parted` so and its surface written as far
    /// off its edges as `off` says, in the order of the walls. Every number is
    /// written in full.
    pub fn written(&self, parted: Parted, off: &[Off]) -> String {
        assert_eq!(off.len(), self.walls.len(), "one for each wall");
        let mut draft = Draft::new();
        let parts = parted.parts();
        let ways: &[DVec3] = &[DVec3::X, DVec3::NEG_X][..parts];
        let corners: Vec<Vec<(usize, DVec3)>> = (self.rims.iter())
            .map(|rim| {
                let at = |way: &DVec3| DVec3::Z * rim.height + *way * rim.radius;
                match rim.radius > 0.0 {
                    true => ways.iter().map(|way| corner(&mut draft, at(way))).collect(),
                    false => vec![corner(&mut draft, at(&DVec3::X)); parts],
                }
            })
            .collect();
        let rims: Vec<Vec<usize>> = (self.rims.iter().zip(&corners))
            .map(|(rim, corners)| match rim.radius > 0.0 {
                true => (0..parts)
                    .map(|part| {
                        let ends = [corners[part], corners[(part + 1) % parts]];
                        draft.arc(ends, DVec3::Z * rim.height, DVec3::Z)
                    })
                    .collect(),
                false => Vec::new(),
            })
            .collect();

        let foot = draft.level_plane(DVec3::Z * self.rims[0].height);
        let block = self.hollow.then(|| Block::written(&mut draft));
        let under = self.kept_on_the_left(&reversed(&onward(&rims[0])));
        let mut faces = match &block {
            Some(block) => vec![block.wall, draft.face(foot, false, &[&block.under, &under])],
            None => vec![draft.face(foot, false, &[&under])],
        };
        for (index, ((kind, low, high), off)) in self.between().zip(off).enumerate() {
            let sides = [&corners[index], &corners[index + 1]];
            let laps = laps(
                &mut draft,
                parted,
                (kind, high),
                [&rims[index], &rims[index + 1]],
                sides,
            );
            let mut surface = kind.written(&mut draft, low, high, *off);
            for (part, lap) in laps.iter().enumerate() {
                if part > 0 && parted == Parted::HalvedApart {
                    surface = kind.written(&mut draft, low, high, *off);
                }
                let lap: Vec<Vec<Used>> =
                    lap.iter().map(|lap| self.kept_on_the_left(lap)).collect();
                let lap: Vec<&[Used]> = lap.iter().map(Vec::as_slice).collect();
                faces.push(draft.face(surface, !self.hollow, &lap));
            }
        }
        let over = self.kept_on_the_left(&onward(rims.last().expect("a body has rims")));
        if !over.is_empty() && !self.goes_through() {
            let head = draft.level_plane(DVec3::Z * self.head().height);
            faces.push(draft.face(head, !self.hollow, &[&over]));
        }
        if let Some(block) = block {
            let top = draft.level_plane(DVec3::Z * BLOCK.height);
            faces.push(match self.goes_through() {
                true => draft.face(top, true, &[&block.over, &over]),
                false => draft.face(top, true, &[&block.over]),
            });
        }
        draft.file(&faces)
    }

    /// A loop as it runs round a wall of the body, or the other way where the
    /// matter stands on the other side of that wall.
    fn kept_on_the_left(&self, lap: &[Used]) -> Vec<Used> {
        match self.hollow {
            true => reversed(lap),
            false => lap.to_vec(),
        }
    }

    fn between(&self) -> impl Iterator<Item = (Kind, Rim, Rim)> {
        (self.walls.iter().zip(self.rims.windows(2))).map(|(kind, pair)| (*kind, pair[0], pair[1]))
    }

    fn head(&self) -> Rim {
        *self.rims.last().expect("a body has rims")
    }
}

/// The block a hollow is cut into: its wall, and the loops round its foot and
/// its top.
struct Block {
    wall: usize,
    under: Vec<Used>,
    over: Vec<Used>,
}

impl Block {
    fn written(draft: &mut Draft) -> Block {
        let [low, high] =
            [0.0, BLOCK.height].map(|height| draft.circle(DVec3::Z * height, BLOCK.radius));
        let round = draft.upright_cylinder(DVec3::ZERO, BLOCK.radius);
        Block {
            wall: draft.face(round, true, &[&[(low, true)], &[(high, false)]]),
            under: vec![(low, false)],
            over: vec![(high, true)],
        }
    }
}

fn onward(edges: &[usize]) -> Vec<Used> {
    edges.iter().map(|edge| (*edge, true)).collect()
}

fn reversed(lap: &[Used]) -> Vec<Used> {
    lap.iter().rev().map(|(edge, way)| (*edge, !way)).collect()
}

impl Kind {
    pub fn keyword(self) -> &'static str {
        match self {
            Kind::Ball(_) => "SPHERICAL_SURFACE",
            Kind::Cylinder => "CYLINDRICAL_SURFACE",
            Kind::Cone => "CONICAL_SURFACE",
        }
    }

    fn written(self, draft: &mut Draft, low: Rim, high: Rim, off: Off) -> usize {
        let foot = match self {
            Kind::Ball(middle) => middle,
            Kind::Cylinder | Kind::Cone => low.height,
        };
        let slope = (low.radius - high.radius).abs() / (high.height - low.height);
        let half_angle = slope.atan() + off.half_angle;
        let along = match self {
            Kind::Cone if (high.radius < low.radius) != (half_angle < 0.0) => DVec3::NEG_Z,
            Kind::Ball(_) | Kind::Cylinder | Kind::Cone => DVec3::Z,
        };
        let seat = draft.placement(DVec3::Z * foot + off.moved, along, DVec3::X);
        let keyword = self.keyword();
        draft.add(match self {
            Kind::Ball(middle) => {
                let radius = low.radius.hypot(low.height - middle) + off.radius;
                format!("{keyword}('',#{seat},{radius:?})")
            }
            Kind::Cylinder => {
                let radius = low.radius + off.radius;
                format!("{keyword}('',#{seat},{radius:?})")
            }
            Kind::Cone => {
                let radius = low.radius + off.radius;
                let half_angle = half_angle.abs();
                format!("{keyword}('',#{seat},{radius:?},{half_angle:?})")
            }
        })
    }

    /// The edge up a wall of this kind from a corner of one rim to another
    /// corner, on the next or past the tip.
    fn side(self, draft: &mut Draft, from: (usize, DVec3), to: (usize, DVec3)) -> usize {
        match self {
            Kind::Ball(middle) => {
                let middle = DVec3::Z * middle;
                draft.arc([from, to], middle, DVec3::NEG_Y * from.1.x.signum())
            }
            Kind::Cylinder | Kind::Cone => draft.straight(from, to),
        }
    }
}

fn corner(draft: &mut Draft, at: DVec3) -> (usize, DVec3) {
    (draft.vertex(at), at)
}

/// The loops of each part of a wall, anticlockwise seen from outside. The two
/// halves of a ball up to its tip share one half circle over it; the sides of
/// any other wall run from rim to rim, or to the tip.
fn laps(
    draft: &mut Draft,
    parted: Parted,
    (kind, high): (Kind, Rim),
    [under, over]: [&Vec<usize>; 2],
    [low, top]: [&Vec<(usize, DVec3)>; 2],
) -> Vec<Vec<Vec<Used>>> {
    let parts = parted.parts();
    if parted == Parted::Whole {
        let mut laps = vec![vec![(under[0], true)]];
        laps.extend(over.first().map(|rim| vec![(*rim, false)]));
        return vec![laps];
    }
    if let (Kind::Ball(_), 2, true) = (kind, parts, high.radius == 0.0) {
        let across = kind.side(draft, low[0], low[1]);
        return vec![
            vec![vec![(under[0], true), (across, false)]],
            vec![vec![(under[1], true), (across, true)]],
        ];
    }
    let sides: Vec<usize> = (0..parts)
        .map(|part| kind.side(draft, low[part], top[part]))
        .collect();
    (0..parts)
        .map(|part| {
            let mut lap = vec![(under[part], true), (sides[(part + 1) % parts], true)];
            lap.extend(over.get(part).map(|arc| (*arc, false)));
            lap.push((sides[part], false));
            vec![lap]
        })
        .collect()
}

/// Which of the two world axes a diagonal runs along, as far along either, its
/// direction is written an ulp longer on, and an ulp shorter on the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Longer {
    First,
    Second,
}

/// `text` with the axis of each of its surfaces of `keyword`, along a diagonal
/// of two world axes, written an ulp nearer the `longer` of them. The circles
/// about it keep theirs.
pub fn leaning(text: &str, keyword: &str, longer: Longer) -> String {
    let axes: Vec<usize> = (instances(text, keyword).into_iter())
        .map(|surface| {
            let seat = arguments(text, named(&arguments(text, surface)[1]));
            named(&seat[2])
        })
        .collect();
    assert!(!axes.is_empty(), "no {keyword} to lean");
    let lines: Vec<String> = (text.lines())
        .map(|line| match line.starts_with('#') {
            true if axes.contains(&instance_of(line)) => {
                let axis = instance_of(line);
                let [x, y, z] = leant(triple(&arguments(text, axis)), longer).to_array();
                format!("#{axis}=DIRECTION('',({x:?},{y:?},{z:?}));")
            }
            _ => line.to_owned(),
        })
        .collect();
    lines.join("\n") + "\n"
}

fn leant(axis: DVec3, longer: Longer) -> DVec3 {
    const TIED: f64 = 1e-15;
    let tied: Vec<usize> = (0..3)
        .filter(|&along| (axis[along].abs() - FRAC_1_SQRT_2).abs() <= TIED)
        .collect();
    let [first, second] = tied[..] else {
        panic!("{axis} runs along no diagonal of two world axes");
    };
    let (long, short) = match longer {
        Longer::First => (first, second),
        Longer::Second => (second, first),
    };
    let mut leant = axis;
    leant[long] = FRAC_1_SQRT_2.next_up().copysign(axis[long]);
    leant[short] = FRAC_1_SQRT_2.next_down().copysign(axis[short]);
    leant
}

/// `text` with the widest of its surfaces of `keyword` written `off` where it
/// stands, on a placement of its own.
pub fn loosened(text: &str, keyword: &str, off: Off) -> String {
    let radius = |surface: &usize| number(&arguments(text, *surface)[2]);
    let wall = (instances(text, keyword).into_iter())
        .max_by(|one, other| radius(one).total_cmp(&radius(other)))
        .expect("a wall to loosen");
    let written = arguments(text, wall);
    let mut numbers = format!("{:?}", number(&written[2]) + off.radius);
    if let Some(half_angle) = written.get(3) {
        numbers += &format!(",{:?}", number(half_angle) + off.half_angle);
    }
    let seat = arguments(text, named(&written[1]));
    let [x, y, z] = (triple(&arguments(text, named(&seat[1]))) + off.moved).to_array();
    let (axis, out) = (&seat[2], &seat[3]);
    let [at, placed] = [1, 2].map(|more| the_last_of(text) + more);
    let opening = format!("#{wall}=");
    let lines: Vec<String> = (text.lines())
        .map(|line| match line.starts_with(&opening) {
            true => format!(
                "#{at}=CARTESIAN_POINT('',({x:?},{y:?},{z:?}));\n\
                 #{placed}=AXIS2_PLACEMENT_3D('',#{at},{axis},{out});\n\
                 #{wall}={keyword}('',#{placed},{numbers});"
            ),
            false => line.to_owned(),
        })
        .collect();
    lines.join("\n") + "\n"
}

/// What the instance of this number is written with, between commas.
pub fn arguments(text: &str, instance: usize) -> Vec<String> {
    let opening = format!("#{instance}=");
    let line = (text.lines().find(|line| line.starts_with(&opening))).expect("it is in the file");
    let (_, written) = line.split_once('(').expect("an instance opens a bracket");
    let bare = |argument: &str| argument.trim_matches(['(', ')', ';']).to_owned();
    written.split(',').map(bare).collect()
}

pub fn named(reference: &str) -> usize {
    let number = reference.trim_start_matches('#').parse();
    number.expect("a reference to an instance")
}

pub fn number(written: &str) -> f64 {
    written.parse().expect("a number")
}

/// The three numbers of a point or of a direction, its name before them.
pub fn triple(arguments: &[String]) -> DVec3 {
    DVec3::from_array([1, 2, 3].map(|place| number(&arguments[place])))
}
