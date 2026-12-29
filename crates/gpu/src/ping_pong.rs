use std::mem::swap;

/// super duper cool gpu technique
pub struct PingPong<'a> {
  pub front: &'a wgpu::TextureView,
  pub back: &'a wgpu::TextureView,
}

impl<'a> PingPong<'a> {
  #[must_use]
  pub const fn new([front, back]: &'a [wgpu::TextureView; 2]) -> Self {
    Self { front, back }
  }

  pub const fn flip(&mut self) {
    swap(&mut self.front, &mut self.back);
  }
}
