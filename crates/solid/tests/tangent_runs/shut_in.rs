//! Voids shut in a part, clear of the run: a ball and a ring, each one whole
//! face with no edge round it, and a box, which has edges.

use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

use super::{Part, along, circle, ground, square, tool};

#[derive(Clone, Copy, Debug)]
pub enum Void {
    Ball { radius: f64 },
    Ring { major: f64, minor: f64 },
    Box { half: f64 },
}

/// A ball of 1.5, a ring of 3 and 1 lying flat, and a box 2 wide.
pub const VOIDS: [Void; 3] = [
    Void::Ball { radius: 1.5 },
    Void::Ring {
        major: 3.0,
        minor: 1.0,
    },
    Void::Box { half: 1.0 },
];

impl Void {
    fn volume(self) -> f64 {
        match self {
            Void::Ball { radius } => 4.0 / 3.0 * PI * radius.powi(3),
            Void::Ring { major, minor } => TAU * major * PI * minor * minor,
            Void::Box { half } => 8.0 * half.powi(3),
        }
    }

    fn curved(self) -> f64 {
        match self {
            Void::Ball { radius } => 4.0 * PI * radius * radius,
            Void::Ring { major, minor } => TAU * major * TAU * minor,
            Void::Box { .. } => 0.0,
        }
    }

    /// The void about `centre` as a tool of `part`.
    fn made(self, part: &Body, centre: DVec3) -> Body {
        let section = match self {
            Void::Ball { radius } => Contour {
                corners: vec![DVec2::NEG_Y * radius, DVec2::Y * radius],
                runs: vec![
                    Run::Round {
                        center: DVec2::ZERO,
                        turn: PI,
                    },
                    Run::Straight,
                ],
            },
            Void::Ring { major, minor } => circle(DVec2::X * major, minor),
            Void::Box { half } => {
                let span = [centre.z - half, centre.z + half];
                return tool(part, ground(), square(centre.truncate(), half), span);
            }
        };
        // A turn reads which side of its axis the section lies off its samples.
        let sampled: Vec<DVec2> = (0..section.runs.len())
            .flat_map(|run| (0..32).map(move |step| (run, f64::from(step) / 32.0)))
            .map(|(run, share)| along(&section, run, share))
            .collect();
        let profile = Profile {
            exact: Some((section, Vec::new())),
            sampled: Loop::straight(&sampled),
            sampled_holes: Vec::new(),
            triangles: &[],
        };
        let upright = Frame {
            origin: centre,
            u: DVec3::X,
            v: DVec3::Z,
        };
        let about = Axis {
            origin: DVec2::ZERO,
            direction: DVec2::Y,
        };
        part.tool_turned(&profile, upright, &Turn::of(about, TAU, 0.0, &profile))
            .expect("the void is turned")
    }
}

impl Part {
    /// The part, standing on the ground, with `void` shut in it about `centre`:
    /// what it holds, by closed form, and the void's faces under numbers of
    /// their own.
    pub fn around(&self, void: Void, centre: DVec3) -> Part {
        let hollow = void.made(&self.body, centre);
        let body = (self.body.difference(&hollow))
            .unwrap_or_else(|declined| panic!("{void:?}: not cut, {declined:?}"));
        let part = Part {
            body,
            volume: self.volume - void.volume(),
            curved: self.curved + void.curved(),
            outline: self.outline.clone(),
            ..*self
        };
        let what = format!("{void:?} shut in, before any blend");
        part.is_sound(&what);
        part.written(&what);
        assert!(!self.numbers_made(&part.body).is_empty(), "{what}: no face");
        part
    }
}
