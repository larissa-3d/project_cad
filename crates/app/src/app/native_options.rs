use crate::MSAA_SAMPLES;

/// The window the application opens: its title, the name the system knows it
/// by, its first size, and what the renderer needs of its surface.
pub fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Larissa 3D")
            .with_app_id("larissa-3d")
            .with_inner_size([1280.0, 800.0]),
        multisampling: MSAA_SAMPLES,
        // Asked for by the renderer, which is where the format is decided: a
        // solid part needs its near faces to hide its far ones.
        depth_buffer: larissa_render::SceneRenderer::DEPTH_BITS,
        ..Default::default()
    }
}
