use crate::{Picture, shader::Shader};
use diablerie_core::effect::blur_and_sharpen::CameraLensBlur;

const SOURCE: &str = include_str!("camera_lens_blur.wgsl");
static WIDE: Shader = Shader::with(SOURCE, &[("is_fill", 0.0)]);
static FILL: Shader = Shader::with(SOURCE, &[("is_fill", 1.0)]);

/// a wide blur with gaps between its samples, then a small one that fills them
pub fn apply(picture: &mut Picture, lens: &CameraLensBlur) {
  let params = picture.numbers([
    &lens.radius,
    &lens.blades,
    &lens.roundness,
    &lens.aspect,
    &lens.rotation,
    &lens.gain,
    &lens.fringe,
  ]);
  WIDE.run(picture, params);
  FILL.run(picture, params);
}
