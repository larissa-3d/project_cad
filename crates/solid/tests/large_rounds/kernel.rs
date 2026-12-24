use glam::{DVec2, DVec3};
use larissa_solid::profile::{Contour, Frame, Profile, Run};
use larissa_solid::turning::{Axis, Turn};
use larissa_solid::{Body, Loop};

/// The angle about the vertical every turn starts at, off the axes.
pub const START: f64 = 0.3;

/// Upright about the vertical axis through `by`.
pub fn upright(by: DVec3) -> Frame {
    Frame {
        origin: by,
        u: DVec3::new(START.cos(), START.sin(), 0.0),
        v: DVec3::Z,
    }
}

/// Upside down about the vertical axis through `by`: a body whose top is an arc
/// stands on it.
pub fn upside_down(by: DVec3) -> Frame {
    Frame {
        v: DVec3::NEG_Z,
        ..upright(by)
    }
}

/// The body, once the exact kernel is seen to hold it: one that fell back onto
/// its triangles would be read off them.
fn exact(body: Body) -> Body {
    assert!(body.is_exact(), "the exact kernel does not hold the body");
    body
}

/// `outline` turned by `angle` about the axis of `frame`'s second direction
/// through its origin, sampled at its corners and the middle of each arc.
pub fn turned(outline: Contour, frame: Frame, angle: f64) -> Body {
    let mut points = outline.corners.clone();
    points.extend(outline.runs.iter().zip(&outline.corners).filter_map(
        |(run, corner)| match run {
            Run::Round { center, turn } => {
                Some(*center + DVec2::from_angle(turn / 2.0).rotate(*corner - *center))
            }
            _ => None,
        },
    ));
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&points),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let axis = Axis {
        origin: DVec2::ZERO,
        direction: DVec2::Y,
    };
    let turn = Turn::of(axis, angle, 0.0, &profile);
    let body = Body::default()
        .tool_turned(&profile, frame, &turn)
        .unwrap_or_else(|declined| panic!("the exact kernel turns the profile: {declined:?}"));
    exact(body)
}

/// `outline` raised `height` square to `frame`.
pub fn raised(outline: Contour, frame: Frame, height: f64) -> Body {
    let profile = Profile {
        exact: Some((outline, Vec::new())),
        sampled: Loop::straight(&[]),
        sampled_holes: Vec::new(),
        triangles: &[],
    };
    let body = Body::default()
        .tool_raised(&profile, frame, frame.u.cross(frame.v) * height)
        .unwrap_or_else(|declined| panic!("the exact kernel raises the outline: {declined:?}"));
    exact(body)
}

pub fn cut(body: &Body, tool: &Body) -> Body {
    let left = body
        .difference(tool)
        .unwrap_or_else(|declined| panic!("the exact kernel cuts the body: {declined:?}"));
    exact(left)
}

/// The volume between the triangles the body is drawn with.
pub fn drawn_volume(body: &Body) -> f64 {
    body.triangles()
        .iter()
        .map(|[a, b, c]| a.cross(*b).dot(*c) / 6.0)
        .sum()
}

/// A ray in the half-plane a turn has swept by `around` from its start, from
/// `from` along `towards`, each as far out from the axis and as high.
pub struct Ray {
    pub from: DVec2,
    pub towards: DVec2,
}

impl Ray {
    /// The area of the round face the ray meets first.
    pub fn area_met(&self, body: &Body, frame: Frame, around: f64) -> f64 {
        let out = frame.u * around.cos() + frame.v.cross(frame.u) * around.sin();
        let laid = |place: DVec2| out * place.x + frame.v * place.y;
        let hit = body
            .ray_hit(frame.origin + laid(self.from), laid(self.towards))
            .expect("the ray meets the body");
        assert!(!body.is_flat(hit.face), "the ray meets a flat face");
        body.area_of(hit.face).expect("the face has an area")
    }
}
