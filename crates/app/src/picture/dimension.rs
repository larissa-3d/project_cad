//! A dimension as the application lays it on its sketch: the strokes it is made
//! of, and where its value is written.

use glam::{DVec2, Vec3};
use larissa_part::PartDocument;
use larissa_render::Vertex;
use larissa_sketch::DimensionTarget;

use super::eye::Eye;
use crate::screens::annotations;

pub(super) struct Laid {
    /// Two ends each.
    pub strokes: Vec<Vertex>,
    pub written_at: Vec3,
}

/// Whoever draws it gives it its own.
const PLAIN: annotations::Style = annotations::Style {
    color: [0.0, 0.0, 0.0, 1.0],
    width: 1.0,
};

impl Laid {
    /// Nothing for one the drawing has nothing to lay on any longer.
    pub fn of(
        part: &PartDocument,
        sketch: usize,
        target: DimensionTarget,
        eye: &Eye,
    ) -> Option<Self> {
        let drawing = part.sketches().get(sketch)?;
        let pixel = f64::from(eye.camera.world_units_per_pixel(eye.height as f32));
        let mut strokes = Vec::new();
        let written = annotations::push(&mut strokes, drawing, target, &PLAIN, pixel, DVec2::ZERO)?;
        Some(Self {
            strokes,
            written_at: drawing.plane.to_world(written).as_vec3(),
        })
    }

    /// The places it reaches, its value among them.
    pub fn reaches(&self) -> impl Iterator<Item = Vec3> {
        let ends = self.strokes.iter().map(|end| Vec3::from(end.position));
        ends.chain([self.written_at])
    }
}
