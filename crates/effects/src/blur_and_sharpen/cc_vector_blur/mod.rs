use super::gaussian_blur;
use crate::{Picture, shader::Shader};
use diablerie_core::effect::blur_and_sharpen::{
  CcVectorBlur, Dimensions, VectorProperty, VectorType,
};

static SHADER: Shader = Shader::new(include_str!("cc_vector_blur.wgsl"));

/// a soft copy of the picture decides where the original gets smeared
pub fn apply(picture: &mut Picture, vector: &CcVectorBlur) {
  gaussian_blur::apply(picture, &vector.softness, &Dimensions::Both, true);

  let kind = match vector.kind {
    VectorType::Natural => 0.0,
    VectorType::ConstantLength => 1.0,
    VectorType::Perpendicular => 2.0,
    VectorType::DirectionCenter => 3.0,
    VectorType::DirectionFading => 4.0,
  };
  let property = match vector.property {
    VectorProperty::Red => 0.0,
    VectorProperty::Green => 1.0,
    VectorProperty::Blue => 2.0,
    VectorProperty::Alpha => 3.0,
    VectorProperty::Luminance => 4.0,
    VectorProperty::Lightness => 5.0,
    VectorProperty::Hue => 6.0,
    VectorProperty::Saturation => 7.0,
  };
  let [amount, angle, revolutions] =
    picture.numbers([&vector.amount, &vector.angle_offset, &vector.revolutions]);
  SHADER.run(picture, [amount, angle, revolutions, kind, property]);
}
