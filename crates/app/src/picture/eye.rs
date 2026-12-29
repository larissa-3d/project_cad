//! Whence a picture is taken: which way each view looks, and how far back it
//! stands for the whole part to be in it, with room round it for the names.

use glam::{DVec3, Vec2, Vec3};
use larissa_mcp::{Named, Thing, View};
use larissa_part::PartDocument;
use larissa_render::camera::view_angles_towards;
use larissa_render::{CubeFace, CubeZone, OrbitCamera};

use super::dimension::Laid;
use super::scene::push_drawing;

/// Whence a picture is taken, and how big it is in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub camera: OrbitCamera,
    pub width: u32,
    pub height: u32,
}

/// How many times its own reach the part is looked at from. From so far it is
/// seen as good as flat: a wall seen end on shows as a line, and what stands
/// behind is no smaller.
const AFAR: f32 = 300.0;

/// How much of the picture the part takes, either way: the rest is for names.
const FILLED: Vec2 = Vec2::new(0.62, 0.66);

/// How many times the picture is framed for the dimensions on it: their
/// arrows and what they stand off keep their size in pixels, so that they reach
/// elsewhere on the part each time it is seen from further.
const FRAMED: usize = 3;

impl Eye {
    /// It frames the part, and the dimensions among `names`.
    pub fn of(part: &PartDocument, names: &[Named], view: View, width: u32, height: u32) -> Self {
        let shown = shown_points(part);
        let mut eye = Self::framing(&shown, view, width, height);
        let dimensions = || {
            names.iter().filter_map(|named| match named.thing {
                Thing::Dimension { sketch, target } => Some((sketch, target)),
                _ => None,
            })
        };
        if dimensions().next().is_none() {
            return eye;
        }
        for _ in 0..FRAMED {
            let laid = dimensions()
                .filter(|(sketch, _)| !eye.sees_end_on(part, *sketch))
                .filter_map(|(sketch, target)| Laid::of(part, sketch, target, &eye));
            let reached = laid.flat_map(|laid| laid.reaches().collect::<Vec<_>>());
            let shown: Vec<Vec3> = shown.iter().copied().chain(reached).collect();
            eye = Self::framing(&shown, view, width, height);
        }
        eye
    }

    fn framing(shown: &[Vec3], view: View, width: u32, height: u32) -> Self {
        let mut camera = OrbitCamera::default().seeing_through(2.0 / AFAR);
        let (yaw, pitch) = view_angles_towards(looks_from(view).direction());
        camera.set_view_angles(yaw, pitch);
        let mut eye = Self {
            camera,
            width,
            height,
        };
        let (low, high) = shown.iter().fold(
            (Vec3::INFINITY, Vec3::NEG_INFINITY),
            |(low, high), point| (low.min(*point), high.max(*point)),
        );
        if low.x > high.x {
            return eye;
        }
        let reach = ((high - low).length() * 0.5).max(f32::EPSILON);
        eye.camera.focus_on((low + high) * 0.5, reach, eye.aspect());
        // Seen from a corner, the middle of a part is not that of its picture.
        let (low, high) = eye.spans(shown);
        let size = Vec2::new(width as f32, height as f32);
        let off = (low + high) * 0.25 * size * Vec2::new(-1.0, 1.0);
        eye.camera.pan(off, size.y);
        let (low, high) = eye.spans(shown);
        let most = low.abs().max(high.abs()).max(Vec2::splat(1e-3));
        // Through a narrower angle, never from nearer: the end of a long part
        // seen end on would come behind the eye.
        let closer = (FILLED / most).min_element();
        let half_seen = eye.camera.world_units_per_pixel(size.y) * size.y * 0.5;
        let half_angle = (half_seen / eye.camera.distance() / closer).atan();
        eye.camera = eye.camera.seeing_through(half_angle * 2.0);
        eye
    }

    /// The corners of what the points take of the picture, from -1 to 1.
    fn spans(&self, points: &[Vec3]) -> (Vec2, Vec2) {
        let projected = self.camera.view_projection(self.aspect());
        points
            .iter()
            .map(|point| projected.project_point3(*point).truncate())
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), at| {
                (low.min(at), high.max(at))
            })
    }

    /// Whether the plane of a sketch is seen as a line, its values with it.
    pub(super) fn sees_end_on(&self, part: &PartDocument, sketch: usize) -> bool {
        const END_ON: f64 = 0.15;
        let towards = self.camera.forward().as_dvec3();
        let normal = part.sketches()[sketch].plane.normal();
        normal.dot(towards).abs() < END_ON
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// Where a place of the part shows, in pixels from the top left, and how
    /// far it stands along the way one looks.
    pub(super) fn shows(&self) -> impl Fn(DVec3) -> (egui::Pos2, f64) + use<> {
        let projected = self.camera.view_projection(self.aspect()).as_dmat4();
        let half = glam::DVec2::new(f64::from(self.width), f64::from(self.height)) * 0.5;
        move |place| {
            let clip = projected * place.extend(1.0);
            let at = egui::pos2(
                (half.x * (1.0 + clip.x / clip.w)) as f32,
                (half.y * (1.0 - clip.y / clip.w)) as f32,
            );
            (at, clip.w)
        }
    }

    /// What a pixel covers of the part, at that depth.
    pub(super) fn a_pixel_at(&self, depth: f64) -> f64 {
        let at_the_middle = self.camera.world_units_per_pixel(self.height as f32);
        f64::from(at_the_middle / self.camera.distance()) * depth
    }
}

fn looks_from(view: View) -> CubeZone {
    match view {
        View::Front => CubeZone::Face(CubeFace::MinusY),
        View::Top => CubeZone::Face(CubeFace::PlusZ),
        View::Side => CubeZone::Face(CubeFace::PlusX),
        View::ThreeQuarter => CubeZone::opening_corner(),
    }
}

/// The corners of what is drawn, the matter and the strokes of the sketches.
fn shown_points(part: &PartDocument) -> Vec<Vec3> {
    let mut strokes = Vec::new();
    for sketch in part.sketches() {
        push_drawing(&mut strokes, sketch);
    }
    let matter = part.bodies().iter().flat_map(|body| body.triangles());
    let strokes = strokes.iter().map(|vertex| Vec3::from(vertex.position));
    strokes
        .chain(matter.flatten().map(DVec3::as_vec3))
        .collect()
}
