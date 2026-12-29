//! The pictures of a part drawn for a model, with no window: the port
//! `larissa_mcp::Pictures`, on a device opened at the first one.

use std::panic::{AssertUnwindSafe, catch_unwind};

use eframe::icon_data::IconDataExt;
use larissa_mcp::{Asked, NoPicture, Pictures, Taken, View};
use larissa_part::{PartDocument, Picture};
use larissa_render::{SceneRenderer, Size, srgb};

use super::eye::Eye;
use super::things::Things;
use super::writing::Writer;
use super::{FORMAT, Painter, ink, shown_scene};

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 750;

/// How many samples a pixel of the scene is an average of: thin dark edges on
/// a light ground are read by their smoothness.
const SAMPLES: u32 = 4;

#[derive(Default)]
pub struct Photographer {
    studio: Studio,
}

#[derive(Default)]
enum Studio {
    /// Nothing was drawn yet.
    #[default]
    Closed,
    /// There is no graphics processor, which was looked for once.
    Absent,
    Open(Box<Bench>),
}

/// Everything a picture takes, kept from one to the next.
struct Bench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: SceneRenderer,
    writer: Writer,
    painter: Painter,
}

impl Photographer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Does `work` on the bench, opened if it was not. What panics on a device
    /// lost or refusing costs the picture and the bench, never the server; the
    /// next picture opens another.
    fn at_the_bench<T>(
        &mut self,
        work: impl FnOnce(&mut Bench) -> Result<T, NoPicture>,
    ) -> Result<T, NoPicture> {
        let studio = &mut self.studio;
        let worked = catch_unwind(AssertUnwindSafe(|| {
            if matches!(studio, Studio::Closed) {
                *studio = Bench::open().map_or(Studio::Absent, |bench| Studio::Open(bench.into()));
            }
            match studio {
                Studio::Open(bench) => work(bench),
                Studio::Closed | Studio::Absent => Err(NoPicture::NoGpu),
            }
        }));
        worked.unwrap_or_else(|_| {
            // What was left half done may panic again as it is let go of.
            let broken = std::mem::take(&mut self.studio);
            let _ = catch_unwind(AssertUnwindSafe(|| drop(broken)));
            Err(NoPicture::Failed)
        })
    }
}

impl Pictures for Photographer {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        self.at_the_bench(|bench| {
            let views = asked.views.iter();
            views.map(|view| bench.picture(asked, *view)).collect()
        })
    }

    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture> {
        self.at_the_bench(|bench| bench.painter.take(part).ok_or(NoPicture::Failed))
            .ok()
    }
}

impl Bench {
    fn open() -> Option<Self> {
        let (device, queue) = larissa_render::open()?;
        Some(Self {
            renderer: SceneRenderer::new(&device, FORMAT, SAMPLES),
            writer: Writer::new(&device, FORMAT),
            painter: Painter::on(device.clone(), queue.clone()),
            device,
            queue,
        })
    }

    fn picture(&mut self, asked: &Asked<'_>, view: View) -> Result<Taken, NoPicture> {
        let eye = Eye::of(asked.part, &asked.names, view, WIDTH, HEIGHT);
        let things = Things::of(asked.part, &eye);
        let on = (&self.device, &self.queue);
        let written = self.writer.write(on, asked, &things);
        let [r, g, b, a] = ink::GROUND;
        let [r, g, b, a] = srgb(r, g, b, a).map(f64::from);
        let writer = &mut self.writer;
        let rgba = larissa_render::draw_under(
            on,
            &mut self.renderer,
            &shown_scene::of(asked, &things, &written.placed),
            Size {
                width: WIDTH,
                height: HEIGHT,
                format: FORMAT,
            },
            wgpu::Color { r, g, b, a },
            SAMPLES,
            |encoder, view| writer.paint(on, &written, encoder, view),
        );
        let image = egui::IconData {
            rgba,
            width: WIDTH,
            height: HEIGHT,
        };
        let png = image.to_png_bytes().map_err(|_| NoPicture::Failed)?;
        let labels = written.placed.labels.into_iter();
        Ok(Taken {
            view,
            png,
            written: labels.map(|label| label.name).collect(),
            hidden: written.placed.hidden,
            left_off: written.placed.left_off,
            not_drawn: written.placed.not_drawn,
        })
    }
}
