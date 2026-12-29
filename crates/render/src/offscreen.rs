use crate::{SceneFrame, SceneRenderer};

/// Opens a device with no window to draw in, or nothing where there is no
/// graphics processor, be it a software one. It costs a noticeable wait: open
/// one and keep it.
pub fn open() -> Option<(wgpu::Device, wgpu::Queue)> {
    pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .ok()?;
        adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .ok()
    })
}

/// Draws a frame into an image, with no window and no surface.
///
/// Every pipeline of `SceneRenderer` is built with a depth test, so the pass
/// has to carry a depth buffer: without one, `wgpu` refuses the very first
/// `set_pipeline` and nothing is drawn at all.
///
/// Hands back the rows one after another, four bytes a pixel, red first — what
/// an image file wants, and what `egui` takes to make a texture.
pub fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &mut SceneRenderer,
    frame: &SceneFrame,
    size: Size,
    background: wgpu::Color,
) -> Vec<u8> {
    draw_under(
        (device, queue),
        renderer,
        frame,
        size,
        background,
        1,
        |_, _| {},
    )
}

/// The same, each pixel of the scene an average of `samples`, the count
/// `renderer` was built with, and `over` recorded after it: what is painted on
/// the finished scene, one sample a pixel and with no depth buffer.
pub fn draw_under(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &mut SceneRenderer,
    frame: &SceneFrame,
    size: Size,
    background: wgpu::Color,
    samples: u32,
    over: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView),
) -> Vec<u8> {
    let extent = wgpu::Extent3d {
        width: size.width,
        height: size.height,
        depth_or_array_layers: 1,
    };
    let texture = |label, format, sample_count, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: extent,
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let drawn_in = wgpu::TextureUsages::RENDER_ATTACHMENT;
    let target = texture(
        "offscreen_target",
        size.format,
        1,
        drawn_in | wgpu::TextureUsages::COPY_SRC,
    );
    let depth = texture(
        "offscreen_depth",
        SceneRenderer::DEPTH_FORMAT,
        samples,
        drawn_in,
    );
    let sampled =
        (samples > 1).then(|| texture("offscreen_samples", size.format, samples, drawn_in));
    let view_of =
        |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());
    let finished = view_of(&target);
    let sampled = sampled.as_ref().map(view_of);

    let tight = size.width * 4;
    let padded = padded_row(size.width);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("offscreen_readback"),
        size: u64::from(padded) * u64::from(size.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    renderer.prepare(device, queue, frame);

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("offscreen_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: sampled.as_ref().unwrap_or(&finished),
                depth_slice: None,
                resolve_target: sampled.as_ref().map(|_| &finished),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(background),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &view_of(&depth),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        renderer.paint(&mut pass);
    }
    over(&mut encoder, &finished);

    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(size.height),
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);

    readback.slice(..).map_async(wgpu::MapMode::Read, |mapped| {
        mapped.expect("the readback buffer is mapped");
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the queue drains");

    let mapped = readback
        .slice(..)
        .get_mapped_range()
        .expect("the readback buffer is mapped");
    let mut pixels = Vec::with_capacity((tight * size.height) as usize);
    for row in 0..size.height {
        let start = (row * padded) as usize;
        pixels.extend_from_slice(&mapped[start..start + tight as usize]);
    }
    pixels
}

/// How wide a row of the copy is, in bytes.
///
/// A copy out of a texture wants its rows on a 256-byte boundary, whatever the
/// picture is wide; the padding comes back with the pixels and is dropped on
/// the way out. A width that already lands on the boundary is left alone — an
/// unconditional round-up would add a whole empty row of padding to it.
fn padded_row(width: u32) -> u32 {
    let tight = width * 4;
    tight.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}

/// How big a picture is wanted, and in which arrangement of colours.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
}

impl Size {
    /// The rows of the image this describes, four bytes a pixel.
    pub fn bytes(&self) -> usize {
        (self.width * self.height * 4) as usize
    }
}

#[cfg(test)]
mod tests;
