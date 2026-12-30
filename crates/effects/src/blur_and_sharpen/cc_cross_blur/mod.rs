use super::tools::box_blur;
use crate::{Picture, shader::Shader};
use diablerie_core::{effect::blur_and_sharpen::CrossBlend, param::Param};

static BLEND: Shader = Shader::new(include_str!("cc_cross_blur.wgsl"));

/// blurs the original in both directions, then blends the two
pub fn apply(picture: &mut Picture, radius: [&Param; 2], repeat_edges: bool, blend: &CrossBlend) {
  let [x, y] = picture.numbers(radius);
  box_blur::sideways(picture, [x; 4], repeat_edges);
  picture.keep_original();
  picture.swap_original();
  box_blur::upright(picture, [y; 4], repeat_edges);

  let blend = match blend {
    CrossBlend::Blend => 0.0,
    CrossBlend::Add => 1.0,
    CrossBlend::Screen => 2.0,
    CrossBlend::Multiply => 3.0,
    CrossBlend::Lighten => 4.0,
    CrossBlend::Darken => 5.0,
  };
  BLEND.run(picture, [blend]);
}
