//! only mixes similar colors, so edges stay sharp

use crate::{Picture, shader::Shader};
use diablerie_core::param::Param;

static SHADER: Shader = Shader::new(include_str!("edge_aware.wgsl"));

/// from far away neighbors to the closest ones, halving every time
pub fn run(picture: &mut Picture, radius: &Param, threshold: &Param) {
  let [radius, threshold] = picture.numbers([radius, threshold]);
  let mut step = radius / 2.0;
  while step >= 0.5 {
    SHADER.run(picture, [step, threshold / 100.0]);
    step /= 2.0;
  }
}
