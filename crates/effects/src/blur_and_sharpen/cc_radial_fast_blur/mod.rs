use super::tools::sweep::{Path, Pick};
use crate::Picture;
use diablerie_core::{effect::blur_and_sharpen::FastZoom, param::Param};

pub fn apply(picture: &mut Picture, zoom: &FastZoom, center: &Param, amount: &Param) {
  let center = picture.point(center);
  let [amount] = picture.numbers([amount]);
  let pick = match zoom {
    FastZoom::Standard => Pick::Average,
    FastZoom::Brightest => Pick::Brightest,
    FastZoom::Darkest => Pick::Darkest,
  };
  let path = Path { center, zoom: -amount / 100.0, is_one_way: true, pick, ..Path::default() };
  path.sweep_around(picture);
}
