use crate::{Picture, shader::Shader};
use diablerie_core::{effect::blur_and_sharpen::Dimensions, param::Param};

const SOURCE: &str = include_str!("gaussian_blur.wgsl");
static SIDEWAYS: Shader = Shader::with(SOURCE, &[("is_vertical", 0.0)]);
static UPRIGHT: Shader = Shader::with(SOURCE, &[("is_vertical", 1.0)]);

/// the workgroup size of the shader
const STRIP: u32 = 256;

/// also leaves the unblurred picture in `original`
pub fn apply(picture: &mut Picture, radius: &Param, dimensions: &Dimensions, repeat_edges: bool) {
  let [width, height] = picture.size.map(u32::from);
  let [radius] = picture.numbers([radius]);
  let [x, y] = match dimensions {
    Dimensions::Both => [radius, radius],
    Dimensions::Horizontal => [radius, 0.0],
    Dimensions::Vertical => [0.0, radius],
  };

  let edges = repeat_edges.into();
  SIDEWAYS.run_groups(picture, [x, edges], [width.div_ceil(STRIP), height]);
  picture.keep_original();
  UPRIGHT.run_groups(picture, [y, edges], [height.div_ceil(STRIP), width]);
}
