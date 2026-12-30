use super::tools::box_blur;
use crate::Picture;
use diablerie_core::{effect::blur_and_sharpen::Dimensions, param::Param};

pub fn apply(
  picture: &mut Picture,
  [radius, iterations]: [&Param; 2],
  dimensions: &Dimensions,
  repeat_edges: bool,
) {
  let [radius, mut iterations] = picture.numbers([radius, iterations]);
  while iterations >= 1.0 {
    box_blur::run(picture, [radius; 4], dimensions, repeat_edges);
    iterations -= 1.0;
  }
}
