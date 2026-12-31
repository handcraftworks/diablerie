use anyhow::Result;
use diablerie_gpu::{Gpu, tiles};
use wgpu::{BindingResource, BufferUsages};

/// turns the painted frame into pixels the cpu can read
pub struct Output {
  size: [u16; 2],
  finish: wgpu::ComputePipeline,
  canvas: wgpu::Buffer,
  readable: wgpu::Buffer,
}

impl Output {
  pub fn new(gpu: &Gpu, size: [u16; 2]) -> Self {
    let bytes = u64::from(size[0]) * u64::from(size[1]) * 4;
    Self {
      size,
      finish: gpu.pipeline(include_str!("finish.wgsl"), &[], None),
      canvas: gpu.buffer(bytes, BufferUsages::STORAGE | BufferUsages::COPY_SRC),
      readable: gpu.buffer(bytes, BufferUsages::MAP_READ | BufferUsages::COPY_DST),
    }
  }

  pub fn write(
    &self,
    gpu: &Gpu,
    encoder: &mut wgpu::CommandEncoder,
    painted: &wgpu::TextureView,
  ) {
    let resources = [BindingResource::TextureView(painted), self.canvas.as_entire_binding()];
    gpu.run(encoder, &self.finish, resources, tiles(self.size));
    encoder.copy_buffer_to_buffer(&self.canvas, 0, &self.readable, 0, None);
  }

  /// waits until the graphics card is done
  pub fn read(&self, gpu: &Gpu, show: impl FnOnce(&[u8])) -> Result<()> {
    self.readable.map_async(wgpu::MapMode::Read, .., |_| {});
    gpu.device.poll(wgpu::PollType::wait_indefinitely())?;

    show(&self.readable.get_mapped_range(..)?);
    self.readable.unmap();
    Ok(())
  }
}
