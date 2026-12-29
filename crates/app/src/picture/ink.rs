//! The colours of a picture made for a model, as red, green, blue and how
//! opaque: dark on light, and nothing of the theme, which is the user's.

pub(super) const GROUND: [f32; 4] = [0.98, 0.98, 0.97, 1.0];
pub(super) const MATTER: [f32; 4] = [0.83, 0.86, 0.90, 1.0];
pub(super) const EDGE: [f32; 4] = [0.12, 0.14, 0.18, 1.0];
pub(super) const STROKE: [f32; 4] = [0.35, 0.55, 0.90, 1.0];
/// What is picked out.
pub(super) const LIT: [f32; 4] = [1.0, 0.72, 0.15, 1.0];

/// A name is written in the colour of its kind, on paper.
pub(super) const PAPER: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub(super) const FACE: [f32; 4] = [0.05, 0.30, 0.62, 1.0];
pub(super) const EDGE_NAME: [f32; 4] = [0.68, 0.16, 0.10, 1.0];
pub(super) const CORNER: [f32; 4] = [0.08, 0.42, 0.20, 1.0];
pub(super) const DIMENSION: [f32; 4] = [0.45, 0.12, 0.55, 1.0];

/// That colour as egui paints it.
pub(super) fn painted(ink: [f32; 4]) -> egui::Color32 {
    let [r, g, b, a] = ink.map(|channel| (channel * 255.0).round() as u8);
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}
