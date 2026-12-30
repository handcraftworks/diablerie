use crate::shader::Pipelines;
use diablerie_core::param::Param;
use diablerie_gpu::{Gpu, PingPong};
use std::mem::swap;

/// what an effect changes
pub struct Picture<'a, 'textures> {
  pub frame: u32,
  pub size: [u16; 2],
  pub gpu: &'a Gpu,
  pub pipelines: &'a mut Pipelines,
  pub encoder: &'a mut wgpu::CommandEncoder,
  pub textures: PingPong<'textures>,
  /// free to use, for effects that need two pictures at once
  pub original: &'textures wgpu::TextureView,
}

impl Picture<'_, '_> {
  pub(crate) fn numbers<const N: usize>(&self, params: [&Param; N]) -> [f32; N] {
    params.map(|param| self.point(param)[0])
  }

  pub(crate) fn point(&self, param: &Param) -> [f32; 2] {
    param.value.xy(self.frame)
  }

  /// saves what the last shader has read
  pub(crate) const fn keep_original(&mut self) {
    swap(&mut self.original, &mut self.textures.back);
  }

  /// the next shader reads the original, and the current picture is saved instead
  pub(crate) const fn swap_original(&mut self) {
    swap(&mut self.original, &mut self.textures.front);
  }
}
