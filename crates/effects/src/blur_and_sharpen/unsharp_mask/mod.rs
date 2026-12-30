use super::gaussian_blur;
use crate::{Picture, shader::Shader};
use diablerie_core::{effect::blur_and_sharpen::Dimensions, param::Param};

static SHADER: Shader = Shader::new(include_str!("unsharp_mask.wgsl"));

pub fn apply(picture: &mut Picture, amount: &Param, radius: &Param, threshold: &Param) {
  gaussian_blur::apply(picture, radius, &Dimensions::Both, true);
  SHADER.run(picture, picture.numbers([amount, threshold]));
}
