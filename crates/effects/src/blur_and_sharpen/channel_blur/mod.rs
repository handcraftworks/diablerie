use super::tools::box_blur;
use crate::Picture;
use diablerie_core::effect::blur_and_sharpen::ChannelBlur;

/// three boxes look like a gaussian
const BOXES: u8 = 3;

pub fn apply(picture: &mut Picture, channel: &ChannelBlur) {
  let radius = picture.numbers([&channel.red, &channel.green, &channel.blue, &channel.alpha]);
  let radius = radius.map(|radius| radius / f32::from(BOXES));
  for _ in 0..BOXES {
    box_blur::run(picture, radius, &channel.dimensions, channel.repeat_edges);
  }
}
