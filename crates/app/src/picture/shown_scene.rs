//! What a picture made for a model is made of: the matter light, its edges
//! dark so that the shape reads, the sketches where the matter does not hide
//! them, the dimensions asked for, and what is picked out lit.

use std::collections::BTreeSet;

use glam::{DVec2, DVec3, Mat4, Vec3};
use larissa_mcp::{Asked, Named, Thing};
use larissa_part::PartDocument;
use larissa_render::{SceneFrame, Vertex, ViewportRect, push_smooth_solid, srgb};
use larissa_solid::EdgeName;

use super::eye::Eye;
use super::ink;
use super::scene::{matter_of, push_drawing};
use crate::screens::annotations;
use crate::screens::part_tree::state::key_steps;
use crate::screens::viewport::is_made_from;

const EDGE_WIDTH: f32 = 2.0;
const LIT_EDGE_WIDTH: f32 = 6.0;
const STROKE_WIDTH: f32 = 1.5;
const DIMENSION_WIDTH: f32 = 1.6;

/// How far an edge is brought in front of the faces that meet along it, in
/// pixels' worth.
const PULLED_PIXELS: f32 = 4.0;

pub(super) fn of(asked: &Asked<'_>, eye: &Eye) -> SceneFrame {
    let part = asked.part;
    let mut solids = Vec::new();
    let towards = eye.camera.forward();
    push_smooth_solid(&mut solids, &matter_of(part), linear(ink::MATTER), towards);

    let measured = sketches_measured(&asked.names);
    let (mut behind, mut over) = (Vec::new(), Vec::new());
    for (rank, sketch) in part.sketches().iter().enumerate() {
        // One whose values are asked is read whole, over the matter; one
        // already made into matter is out of the way, as in the application:
        // its strokes would be taken for edges.
        if measured.contains(&rank) {
            push_drawing(&mut over, sketch);
        } else if !key_steps(part).any(|(_, step, _)| is_made_from(step, rank)) {
            push_drawing(&mut behind, sketch);
        }
    }
    for stroke in behind.iter_mut().chain(&mut over) {
        stroke.color = linear(ink::STROKE);
        stroke.width = STROKE_WIDTH;
    }
    push_dimensions(&mut over, asked, eye);

    let lit: &[Named] = if asked.lit { &asked.names } else { &[] };
    let lit_faces = faces_lit(part, lit);
    let whole = ViewportRect {
        x: 0.0,
        y: 0.0,
        width: eye.width as f32,
        height: eye.height as f32,
    };
    let lines = edges(part, lit, eye);
    let everything = [&solids, &behind, &over, &lit_faces, &lines];
    let (near, far) = depths(everything.into_iter().flatten(), eye);
    SceneFrame {
        scene_view_projection: (eye.camera).view_projection_between(eye.aspect(), near, far),
        scene_viewport: whole,
        scene_background: Vec::new(),
        scene_world_lines: behind,
        scene_veiled_matter: 0..lit_faces.len(),
        scene_surfaces: lit_faces,
        scene_solids: solids,
        scene_lines: over,
        scene_lit_lines: lines,
        cube_view_projection: Mat4::IDENTITY,
        cube_triangles: Vec::new(),
        cube_edges: Vec::new(),
        cube_viewport: ViewportRect::default(),
    }
}

/// Between which distances from the eye all of it stands, with some to spare.
fn depths<'a>(drawn: impl Iterator<Item = &'a Vertex>, eye: &Eye) -> (f32, f32) {
    let (from, forward) = (eye.camera.eye(), eye.camera.forward());
    let (near, far) = drawn
        .map(|vertex| (Vec3::from(vertex.position) - from).dot(forward))
        .fold((f32::INFINITY, 0.0_f32), |(near, far), depth| {
            (near.min(depth), far.max(depth))
        });
    let spare = eye.camera.distance() * 1e-3;
    (near.min(eye.camera.distance()) - spare, far + spare)
}

fn linear([r, g, b, a]: [f32; 4]) -> [f32; 4] {
    srgb(r, g, b, a)
}

fn sketches_measured(names: &[Named]) -> BTreeSet<usize> {
    let sketch = |named: &Named| match named.thing {
        Thing::Dimension { sketch, .. } => Some(sketch),
        _ => None,
    };
    names.iter().filter_map(sketch).collect()
}

/// The dimensions asked for, drawn as the application draws them.
fn push_dimensions(out: &mut Vec<Vertex>, asked: &Asked<'_>, eye: &Eye) {
    let color = match asked.lit {
        true => ink::LIT,
        false => ink::DIMENSION,
    };
    let style = annotations::Style {
        color: linear(color),
        width: DIMENSION_WIDTH,
    };
    let pixel = f64::from(eye.camera.world_units_per_pixel(eye.height as f32));
    for named in &asked.names {
        if let Thing::Dimension { sketch, target } = named.thing {
            let drawing = &asked.part.sketches()[sketch];
            annotations::push(out, drawing, target, &style, pixel, DVec2::ZERO);
        }
    }
}

fn faces_lit(part: &PartDocument, lit: &[Named]) -> Vec<Vertex> {
    let faces = lit.iter().filter_map(|named| match named.thing {
        Thing::Face { body, face } => Some((body, face)),
        _ => None,
    });
    faces
        .flat_map(|(body, face)| part.bodies()[body].triangles_of(face))
        .flatten()
        .map(|corner| Vertex::solid(corner.as_vec3(), linear(ink::LIT)))
        .collect()
}

/// Every edge of the matter, those picked out after the others and over them.
fn edges(part: &PartDocument, lit: &[Named], eye: &Eye) -> Vec<Vertex> {
    let lit: BTreeSet<(usize, &EdgeName)> = lit
        .iter()
        .filter_map(|named| match &named.thing {
            Thing::Edge { body, edge } => Some((*body, edge)),
            _ => None,
        })
        .collect();
    let (mut lines, mut lit_lines) = (Vec::new(), Vec::new());
    for (rank, body) in part.bodies().iter().enumerate() {
        for edge in body.drawn_edges() {
            match lit.contains(&(rank, &edge.name)) {
                true => push_edge(&mut lit_lines, &edge.points, ink::LIT, LIT_EDGE_WIDTH, eye),
                false => push_edge(&mut lines, &edge.points, ink::EDGE, EDGE_WIDTH, eye),
            }
        }
    }
    lines.extend(lit_lines);
    lines
}

fn push_edge(out: &mut Vec<Vertex>, points: &[DVec3], ink: [f32; 4], width: f32, eye: &Eye) {
    let end = |point: DVec3| -> Vec3 {
        eye.camera
            .pulled(point.as_vec3(), PULLED_PIXELS, eye.height as f32)
    };
    for pair in points.windows(2) {
        for point in pair {
            out.push(Vertex::line(end(*point), linear(ink), width));
        }
    }
}
