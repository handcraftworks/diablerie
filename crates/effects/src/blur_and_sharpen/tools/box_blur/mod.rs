//! averages a line of pixels around every pixel, just as fast for any radius

use crate::{Picture, shader::Shader};
use diablerie_core::effect::blur_and_sharpen::Dimensions;

const SOURCE: &str = include_str!("box_blur.wgsl");
static SIDEWAYS: Shader = Shader::with(SOURCE, &[("is_vertical", 0.0)]);
static UPRIGHT: Shader = Shader::with(SOURCE, &[("is_vertical", 1.0)]);

/// the workgroup size of the shader
const LINES: u32 = 64;

/// `radius` is for red, green, blue and alpha
pub fn run(picture: &mut Picture, radius: [f32; 4], dimensions: &Dimensions, repeat_edges: bool) {
  if !matches!(dimensions, Dimensions::Vertical) {
    sideways(picture, radius, repeat_edges);
  }
  if !matches!(dimensions, Dimensions::Horizontal) {
    upright(picture, radius, repeat_edges);
  }
}

pub fn sideways(picture: &mut Picture, [r, g, b, a]: [f32; 4], repeat_edges: bool) {
  let [_, height] = picture.size.map(u32::from);
  SIDEWAYS.run_groups(picture, [r, g, b, a, repeat_edges.into()], [height.div_ceil(LINES), 1]);
}

pub fn upright(picture: &mut Picture, [r, g, b, a]: [f32; 4], repeat_edges: bool) {
  let [width, _] = picture.size.map(u32::from);
  UPRIGHT.run_groups(picture, [r, g, b, a, repeat_edges.into()], [width.div_ceil(LINES), 1]);
}
