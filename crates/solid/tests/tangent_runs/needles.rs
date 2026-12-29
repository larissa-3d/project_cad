//! Voids shut in a block as needles: what a thin cylinder and a cone have in
//! common, the cylinder all but along one of the cone's rulings and holding
//! its apex. One edge bounds such a void besides the apex, where the cone
//! leaves the cylinder, and it shoots out along that ruling in a spike. The
//! kernel makes such a void right, its edge on both surfaces and its triangles
//! enclosing what it holds, but reads its `volume()` wrong, below nought at
//! times: only the change a step makes in the volume says anything here.

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile};
use larissa_solid::soundness::{closed, enclosed};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Declined, Loop};

use super::in_the_way::block_less;
use super::{Blend, Part, circle, off_the_outline, tool};

/// How finely a needle is summed: along the cylinder, out from its axis and
/// round it.
const ALONG: usize = 300;
const OUT: usize = 16;
const ROUND: usize = 48;

/// A cone of one nappe from its apex, and a cylinder from the middle of its
/// foot, each `high` along its axis.
#[derive(Clone, Copy, Debug)]
pub struct Needle {
    pub apex: DVec3,
    pub axis: DVec3,
    pub half_angle: f64,
    pub cone_high: f64,
    pub foot: DVec3,
    pub along: DVec3,
    pub radius: f64,
    pub high: f64,
}

/// The frame at `origin` whose normal runs along `normal`.
fn facing(origin: DVec3, normal: DVec3) -> Frame {
    let u = normal.any_orthonormal_vector();
    let v = normal.cross(u);
    Frame { origin, u, v }
}

impl Needle {
    /// The needle ending at `tip`, its cylinder of `radius` running along
    /// `along` and leaning by `lean` off the cone's nearest ruling, no more
    /// than 6 long.
    pub fn ending_at(tip: DVec3, along: DVec3, [radius, lean, half_angle]: [f64; 3]) -> Needle {
        let along = along.normalize();
        let side = along.any_orthonormal_vector();
        let long = (1.8 * radius / lean).min(6.0);
        let ruling = along * lean.cos() + side * lean.sin();
        let axis = along * (lean + half_angle).cos() + side * (lean + half_angle).sin();
        let apex = tip - ruling * long;
        let middle = tip - side * radius;
        Needle {
            apex,
            axis,
            half_angle,
            cone_high: 1.2 * long * half_angle.cos() + radius,
            foot: middle - along * (long + 2.0 * radius),
            along,
            radius,
            high: long + 4.0 * radius,
        }
    }

    /// The needle as a tool of `part`: the cylinder less what the cone leaves
    /// of it.
    fn made(&self, part: &Body) -> Result<Body, Declined> {
        let (foot, high) = (facing(self.foot, self.along), self.high);
        let shaft = tool(part, foot, circle(DVec2::ZERO, self.radius), [0.0, high]);
        let across = self.axis.any_orthonormal_vector();
        let frame = Frame {
            origin: self.apex,
            u: across,
            v: self.axis,
        };
        let wide = self.cone_high * self.half_angle.tan();
        let section = vec![
            DVec2::ZERO,
            DVec2::new(wide, self.cone_high),
            DVec2::new(0.0, self.cone_high),
        ];
        let profile = Profile {
            exact: Some((Contour::straight(section.clone()), Vec::new())),
            sampled: Loop::straight(&section),
            sampled_holes: Vec::new(),
            triangles: &[],
        };
        let about = Axis {
            origin: DVec2::ZERO,
            direction: DVec2::Y,
        };
        let turn = Turn::of(about, TAU, 0.0, &profile);
        let cone = part.tool_turned(&profile, frame, &turn)?;
        shaft.difference(&shaft.difference(&cone)?)
    }

    /// The rounded block of 20 by 16 by 6 with this needle shut in it, and the
    /// points its edge is drawn through and its triangles meet at. Held to be
    /// the needle its arithmetic says, by the matter its triangles enclose.
    pub fn in_a_block(&self) -> (Part, Vec<DVec3>) {
        let mut part = block_less(&[]);
        let needle = (self.made(&part.body))
            .unwrap_or_else(|declined| panic!("{self:?}: not made, {declined:?}"));
        let triangles = needle.triangles();
        let (drawn, summed) = (enclosed(&triangles), self.summed());
        assert!(
            closed(&triangles) == Ok(()) && (drawn - summed).abs() <= 0.1 * summed,
            "{self:?}: the kernel makes it {drawn} large, where its arithmetic gives {summed}"
        );
        part.body = (part.body.difference(&needle))
            .unwrap_or_else(|declined| panic!("{self:?}: not cut, {declined:?}"));
        part.volume = part.body.volume();
        let edges = needle
            .drawn_edges()
            .into_iter()
            .flat_map(|edge| edge.points);
        (part, edges.chain(triangles.into_iter().flatten()).collect())
    }

    /// The matter of the needle, summed off its own arithmetic: the points of
    /// the cylinder within the cone.
    fn summed(&self) -> f64 {
        let Frame { u, v, .. } = facing(self.foot, self.along);
        let cell = self.high / ALONG as f64 * self.radius / OUT as f64 * TAU / ROUND as f64;
        (0..ALONG * OUT * ROUND)
            .map(|step| {
                let [along, out, round] = [step / (OUT * ROUND), step / ROUND % OUT, step % ROUND]
                    .map(|rank| rank as f64 + 0.5);
                let out = out * self.radius / OUT as f64;
                let way = DVec2::from_angle(round * TAU / ROUND as f64) * out;
                let up = self.along * (along * self.high / ALONG as f64);
                let from = self.foot + up + u * way.x + v * way.y - self.apex;
                let high = from.dot(self.axis);
                let held = high < self.cone_high && high > from.length() * self.half_angle.cos();
                if held { out * cell } else { 0.0 }
            })
            .sum()
    }
}

/// Whether a point stands in the matter a blend of `value` takes off `part`.
pub fn taken_off_at(part: &Part, blend: Blend, value: f64, at: DVec3) -> bool {
    let (back, inside) = off_the_outline(&part.outline, at.truncate());
    let under = part.rim - at.z;
    inside && under > 0.0 && under < blend.depth(value, back)
}
