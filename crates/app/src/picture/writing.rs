//! The names written over a picture, each with the line to what it is of: laid
//! out and painted by egui, on the device the scene is drawn with.

use std::collections::HashMap;

use egui::{FontId, LayerId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, vec2};
use larissa_mcp::{Asked, Named, Thing};
use larissa_part::PartDocument;

use super::eye::Eye;
use super::ink;
use super::labels::{Label, Placed, nearest_of, place};
use crate::wording::dimension::{degrees, short};

const TEXT_SIZE: f32 = 15.0;
const MARGIN: Vec2 = vec2(4.0, 1.0);
const ROUNDED: f32 = 3.0;
const LINE_WIDTH: f32 = 1.2;
const TIP_RADIUS: f32 = 3.0;
const LIT_TIP_RADIUS: f32 = 6.0;

/// Writes the names of a picture, kept from one to the next with its font.
pub(super) struct Writer {
    context: egui::Context,
    renderer: egui_wgpu::Renderer,
}

/// Names laid out, ready to go over the scene.
pub(super) struct Written {
    pub placed: Placed,
    shapes: Vec<egui::ClippedPrimitive>,
    screen: egui_wgpu::ScreenDescriptor,
}

impl Writer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let options = egui_wgpu::RendererOptions {
            dithering: false,
            ..Default::default()
        };
        Self {
            context: egui::Context::default(),
            renderer: egui_wgpu::Renderer::new(device, format, options),
        }
    }

    pub fn write(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        asked: &Asked<'_>,
        eye: &Eye,
    ) -> Written {
        let size = vec2(eye.width as f32, eye.height as f32);
        self.context.begin_pass(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        });
        let painter = self.context.layer_painter(LayerId::background());
        let texts: HashMap<&str, (String, [f32; 4])> = (asked.names.iter())
            .map(|named| (named.name.as_str(), as_written(asked.part, named)))
            .collect();
        let laid_out = |name: &str| {
            let (text, ink) = &texts[name];
            let font = FontId::proportional(TEXT_SIZE);
            painter.layout_no_wrap(text.clone(), font, ink::painted(*ink))
        };
        let measured = |name: &str| laid_out(name).size() + MARGIN * 2.0;
        let placed = place(asked.part, eye, &asked.names, &measured);
        for label in &placed.labels {
            paint_line(&painter, label, texts[label.name.as_str()].1, asked.lit);
        }
        for label in &placed.labels {
            let ink = ink::painted(texts[label.name.as_str()].1);
            painter.rect(
                label.rect,
                ROUNDED,
                ink::painted(ink::PAPER),
                Stroke::new(1.0, ink),
                StrokeKind::Inside,
            );
            painter.galley(label.rect.min + MARGIN, laid_out(&label.name), ink);
        }
        let mut output = self.context.end_pass();
        for (id, deltas) in std::mem::take(&mut output.textures_delta.set) {
            for delta in deltas {
                self.renderer.update_texture(device, queue, id, &delta);
            }
        }
        for id in std::mem::take(&mut output.textures_delta.free) {
            self.renderer.free_texture(&id);
        }
        Written {
            placed,
            shapes: self.context.tessellate(output.shapes, 1.0),
            screen: egui_wgpu::ScreenDescriptor {
                size_in_pixels: [eye.width, eye.height],
                pixels_per_point: 1.0,
            },
        }
    }

    /// Records the names over what `view` already shows.
    pub fn paint(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        written: &Written,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
    ) {
        self.renderer
            .update_buffers(device, queue, encoder, &written.shapes, &written.screen);
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("names"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        self.renderer.render(
            &mut pass.forget_lifetime(),
            &written.shapes,
            &written.screen,
        );
    }
}

/// A line to what is not under its name, a dot at its end; a corner, which has
/// no size of its own, is a dot of its own.
fn paint_line(painter: &Painter, label: &Label, ink: [f32; 4], lit: bool) {
    let is_under_its_name = label.rect.contains(label.tip);
    if is_under_its_name {
        return;
    }
    let color = ink::painted(ink);
    let from = nearest_of(label.rect, label.tip);
    painter.line_segment([from, label.tip], Stroke::new(LINE_WIDTH, color));
    if lit && ink == ink::CORNER {
        painter.circle_filled(label.tip, LIT_TIP_RADIUS, ink::painted(ink::LIT));
    }
    painter.circle_filled(label.tip, TIP_RADIUS, color);
}

/// What is written for a name, and in which colour: a dimension has its value
/// after it.
fn as_written(part: &PartDocument, Named { name, thing }: &Named) -> (String, [f32; 4]) {
    match thing {
        Thing::Face { .. } => (name.clone(), ink::FACE),
        Thing::Edge { .. } => (name.clone(), ink::EDGE_NAME),
        Thing::Corner { .. } => (name.clone(), ink::CORNER),
        Thing::Dimension { sketch, target } => {
            let laid = part.sketches()[*sketch].dimension_of(*target);
            let read = part.measured(*sketch, *target);
            let value = laid.map(|laid| read.filter(|_| laid.driven).unwrap_or(laid.value));
            let value = value.map(|value| match target.is_angle() {
                true => degrees(value),
                false => short(value),
            });
            let value = value.map_or(String::new(), |value| format!(" = {value}"));
            (format!("{name}{value}"), ink::DIMENSION)
        }
    }
}
