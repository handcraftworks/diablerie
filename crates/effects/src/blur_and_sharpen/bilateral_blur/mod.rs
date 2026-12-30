use super::tools::edge_aware;
use crate::{Picture, shader::Shader};
use diablerie_core::param::Param;

static GRAYSCALE: Shader = Shader::new(include_str!("grayscale.wgsl"));

pub fn apply(picture: &mut Picture, radius: &Param, threshold: &Param, is_colored: bool) {
  edge_aware::run(picture, radius, threshold);
  if !is_colored {
    GRAYSCALE.run(picture, [0.0]);
  }
}
