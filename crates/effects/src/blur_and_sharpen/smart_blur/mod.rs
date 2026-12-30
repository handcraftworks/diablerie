use super::tools::edge_aware;
use crate::{Picture, shader::Shader};
use diablerie_core::{effect::blur_and_sharpen::SmartMode, param::Param};

static EDGES: Shader = Shader::new(include_str!("edges.wgsl"));

pub fn apply(picture: &mut Picture, radius: &Param, threshold: &Param, mode: &SmartMode) {
  edge_aware::run(picture, radius, threshold);
  let overlay = match mode {
    SmartMode::Normal => return,
    SmartMode::EdgeOnly => 0.0,
    SmartMode::OverlayEdge => 1.0,
  };
  let [threshold] = picture.numbers([threshold]);
  EDGES.run(picture, [threshold / 100.0, overlay]);
}
