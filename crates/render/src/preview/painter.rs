use super::gpu_layer::GpuLayer;
use anyhow::Result;
use diablerie_core::layer::Layer;
use diablerie_effects::{self as effects, Picture, Pipelines};
use diablerie_gpu::{Gpu, PingPong, tiles};
use std::ops::Range;
use wgpu::{BindingResource, BufferUsages};
use zerocopy::IntoBytes;

/// draws the layers on top of each other
pub struct Painter {
  size: [u16; 2],
  draw: wgpu::ComputePipeline,
  effects: Pipelines,
  empty: wgpu::TextureView,
  frames: [wgpu::TextureView; 2],
  /// for the layer that is getting its effects
  pictures: [wgpu::TextureView; 2],
  original: wgpu::TextureView,
}

impl Painter {
  pub fn new(gpu: &Gpu, size: [u16; 2]) -> Self {
    Self {
      size,
      draw: gpu.pipeline(include_str!("draw.wgsl"), &[], None),
      effects: Pipelines::default(),
      empty: gpu.texture([1, 1]),
      frames: [gpu.texture(size), gpu.texture(size)],
      pictures: [gpu.texture(size), gpu.texture(size)],
      original: gpu.texture(size),
    }
  }

  /// layers are drawn together, until one with effects needs its own picture
  pub fn paint<'a>(
    &mut self,
    gpu: &Gpu,
    encoder: &mut wgpu::CommandEncoder,
    frame: u32,
    layers: impl ExactSizeIterator<Item = &'a Layer<'a>>,
  ) -> Result<&wgpu::TextureView> {
    let capacity = u64::try_from(layers.len().max(1))? * GpuLayer::BYTES;
    let buffer = gpu.buffer(capacity, BufferUsages::STORAGE | BufferUsages::COPY_DST);

    let mut stack = PingPong::new(&self.frames);
    let mut below = [&self.empty; 2];
    let mut pending = 0..0;

    for layer in layers {
      let Some(frame) = layer.local_frame(frame) else { continue };
      let Some(gpu_layer) = GpuLayer::new(layer, frame, self.size) else { continue };
      let index = pending.end;
      let place = u64::from(index) * GpuLayer::BYTES;
      gpu.queue.write_buffer(&buffer, place, gpu_layer.as_bytes());
      pending.end += 1;

      let mut effects = layer.effects.iter().filter(|effect| effect.visible).peekable();
      if effects.peek().is_none() {
        continue;
      }

      self.draw(gpu, encoder, below, &buffer, pending.start..index, stack.back);
      stack.flip();

      let mut textures = PingPong::new(&self.pictures);
      self.draw(gpu, encoder, [&self.empty; 2], &buffer, index..pending.end, textures.back);
      textures.flip();

      let mut picture = Picture {
        frame,
        size: self.size,
        gpu,
        pipelines: &mut self.effects,
        encoder: &mut *encoder,
        textures,
        original: &self.original,
      };
      for effect in effects {
        effects::apply(&mut picture, effect);
      }

      below = [stack.front, picture.textures.front];
      pending.start = pending.end;
    }

    self.draw(gpu, encoder, below, &buffer, pending, stack.back);
    Ok(stack.back)
  }

  /// draws a range of the layers on top of the frame and the picture `below`
  fn draw(
    &self,
    gpu: &Gpu,
    encoder: &mut wgpu::CommandEncoder,
    below: [&wgpu::TextureView; 2],
    layers: &wgpu::Buffer,
    range: Range<u32>,
    target: &wgpu::TextureView,
  ) {
    let [frame, picture] = below.map(BindingResource::TextureView);
    let range = gpu.uniform([range.start, range.end].as_bytes());
    let resources = [
      frame,
      picture,
      layers.as_entire_binding(),
      range.as_entire_binding(),
      BindingResource::TextureView(target),
    ];
    gpu.run(encoder, &self.draw, resources, tiles(self.size));
  }
}
