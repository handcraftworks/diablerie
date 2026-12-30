use super::tools::sweep::Path;
use crate::Picture;
use diablerie_core::{effect::blur_and_sharpen::RadialType, param::Param};
use std::f32::consts::PI;

pub fn apply(picture: &mut Picture, kind: &RadialType, center: &Param, amount: &Param) {
  let center = picture.point(center);
  let [amount] = picture.numbers([amount]).map(|percent| percent / 100.0);
  let path = match kind {
    RadialType::Spin => Path { center, angle: amount * PI, ..Path::default() },
    RadialType::Zoom => Path { center, zoom: amount, ..Path::default() },
  };
  path.sweep_around(picture);
}
