mod gpu_layer;
mod output;
mod painter;

use anyhow::Result;
use diablerie_core::layer::Layer;
use diablerie_gpu::Gpu;
use output::Output;
use painter::Painter;

pub struct Preview {
  gpu: Gpu,
  painter: Painter,
  output: Output,
}

impl Preview {
  pub async fn new(size: [u16; 2]) -> Result<Self> {
    let gpu = Gpu::connect().await?;
    Ok(Self { painter: Painter::new(&gpu, size), output: Output::new(&gpu, size), gpu })
  }

  pub fn render<'a>(
    &mut self,
    frame: u32,
    layers: impl ExactSizeIterator<Item = &'a Layer<'a>>,
    show: impl FnOnce(&[u8]),
  ) -> Result<()> {
    let mut encoder =
      self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

    let painted = self.painter.paint(&self.gpu, &mut encoder, frame, layers)?;
    self.output.write(&self.gpu, &mut encoder, painted);
    self.gpu.queue.submit([encoder.finish()]);
    self.output.read(&self.gpu, show)
  }
}
