use super::tools::sweep::Path;
use crate::Picture;
use diablerie_core::{effect::blur_and_sharpen::CcRadialType, param::Param};
use std::f32::consts::PI;

pub fn apply(picture: &mut Picture, kind: &CcRadialType, center: &Param, amount: &Param) {
  let center = picture.point(center);
  let [amount] = picture.numbers([amount]).map(|percent| percent / 100.0);
  let turning = Path { center, angle: amount * PI, ..Path::default() };
  let zooming = Path { center, zoom: -amount / 2.0, ..Path::default() };

  let path = match kind {
    CcRadialType::StraightZoom => Path { is_one_way: true, ..zooming },
    CcRadialType::FadingZoom => Path { is_one_way: true, is_fading: true, ..zooming },
    CcRadialType::CenteredZoom => zooming,
    CcRadialType::Rotate => turning,
    CcRadialType::Scratch => Path { is_scratched: true, ..turning },
    CcRadialType::RotateFading => Path { is_one_way: true, is_fading: true, ..turning },
  };
  path.sweep_around(picture);
}
