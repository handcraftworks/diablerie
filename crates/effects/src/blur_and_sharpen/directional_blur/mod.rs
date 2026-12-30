use super::tools::sweep::Path;
use crate::Picture;
use diablerie_core::param::Param;

/// 0 is up
pub fn apply(picture: &mut Picture, angle: &Param, length: &Param) {
  let [angle, length] = picture.numbers([angle, length]);
  let (right, up) = angle.to_radians().sin_cos();
  let shift = [right * length, -up * length];
  Path { shift, ..Path::default() }.sweep(picture, length);
}
