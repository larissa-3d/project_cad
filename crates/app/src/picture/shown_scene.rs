//! What a picture made for a model is made of: the matter light, its edges
//! dark so that the shape reads, the sketches where the matter does not hide
//! them, the dimensions asked for, and what is picked out lit.

use std::collections::{BTreeSet, HashSet};

use glam::{DVec3, Mat4, Vec3};
use larissa_mcp::{Asked, Named, Thing};
use larissa_part::PartDocument;
use larissa_render::{SceneFrame, Vertex, ViewportRect, push_smooth_solid, srgb};
use larissa_solid::EdgeName;

use super::dimension::Laid;
use super::eye::Eye;
use super::ink;
use super::labels::Placed;
use super::scene::{matter_of, push_drawing};
use super::things::Things;

const EDGE_WIDTH: f32 = 2.0;
const LIT_EDGE_WIDTH: f32 = 6.0;
const STROKE_WIDTH: f32 = 1.5;
const DIMENSION_WIDTH: f32 = 1.6;

/// How far what is in sight of an edge is brought in front of the faces that
/// meet along it, in pixels' worth. It would come through thin matter: nothing
/// that is hidden is drawn.
const PULLED_PIXELS: f32 = 4.0;

pub(super) fn of(asked: &Asked<'_>, things: &Things<'_>, placed: &Placed) -> SceneFrame {
    let (part, eye) = (asked.part, things.eye);
    let mut solids = Vec::new();
    let towards = eye.camera.forward();
    push_smooth_solid(&mut solids, &matter_of(part), linear(ink::MATTER), towards);

    let (mut behind, mut over) = (Vec::new(), Vec::new());
    for rank in &asked.sketches {
        push_drawing(&mut behind, &part.sketches()[*rank]);
    }
    if let Some(rank) = asked.sketch {
        push_drawing(&mut over, &part.sketches()[rank]);
    }
    for stroke in behind.iter_mut().chain(&mut over) {
        stroke.color = linear(ink::STROKE);
        stroke.width = STROKE_WIDTH;
    }
    let hidden: HashSet<&String> = placed.hidden.iter().chain(&placed.not_drawn).collect();
    let shown: Vec<&Named> = (asked.names.iter())
        .filter(|named| !hidden.contains(&named.name))
        .collect();
    push_dimensions(&mut over, asked, &shown, eye);

    let lit: &[&Named] = if asked.lit { &shown } else { &[] };
    let lit_faces = faces_lit(part, lit);
    let whole = ViewportRect {
        x: 0.0,
        y: 0.0,
        width: eye.width as f32,
        height: eye.height as f32,
    };
    let lines = edges(things, lit);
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

/// The dimensions asked for, drawn as the application draws them.
fn push_dimensions(out: &mut Vec<Vertex>, asked: &Asked<'_>, shown: &[&Named], eye: &Eye) {
    let color = match asked.lit {
        true => ink::LIT,
        false => ink::DIMENSION,
    };
    for named in shown {
        if let Thing::Dimension { sketch, target } = named.thing {
            let laid = Laid::of(asked.part, sketch, target, eye);
            let strokes = laid.into_iter().flat_map(|laid| laid.strokes);
            out.extend(strokes.map(|mut end| {
                end.color = linear(color);
                end.width = DIMENSION_WIDTH;
                end
            }));
        }
    }
}

fn faces_lit(part: &PartDocument, lit: &[&Named]) -> Vec<Vertex> {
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

/// What is in sight of every edge of the matter, those picked out after the
/// others and over them.
fn edges(things: &Things<'_>, lit: &[&Named]) -> Vec<Vertex> {
    let lit: BTreeSet<(usize, &EdgeName)> = lit
        .iter()
        .filter_map(|named| match &named.thing {
            Thing::Edge { body, edge } => Some((*body, edge)),
            _ => None,
        })
        .collect();
    let (mut lines, mut lit_lines) = (Vec::new(), Vec::new());
    for (body, name, edge) in things.edges() {
        let is_lit = lit.contains(&(body, name));
        for points in edge.in_sight() {
            match is_lit {
                true => push_edge(
                    &mut lit_lines,
                    &points,
                    ink::LIT,
                    LIT_EDGE_WIDTH,
                    things.eye,
                ),
                false => push_edge(&mut lines, &points, ink::EDGE, EDGE_WIDTH, things.eye),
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
