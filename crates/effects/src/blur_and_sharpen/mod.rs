mod bilateral_blur;
mod camera_lens_blur;
mod cc_cross_blur;
mod cc_radial_blur;
mod cc_radial_fast_blur;
mod cc_vector_blur;
mod channel_blur;
mod directional_blur;
mod fast_box_blur;
mod gaussian_blur;
mod radial_blur;
mod smart_blur;
mod tools;
mod unsharp_mask;

use crate::{Picture, shader::Shader};
use diablerie_core::effect::blur_and_sharpen::BlurAndSharpen;

static SHARPEN: Shader = Shader::new(include_str!("sharpen/sharpen.wgsl"));

pub fn apply(picture: &mut Picture, effect: &BlurAndSharpen) {
  match effect {
    BlurAndSharpen::BilateralBlur { radius, threshold, is_colored } => {
      bilateral_blur::apply(picture, radius, threshold, *is_colored);
    }
    BlurAndSharpen::CameraLensBlur(lens) => camera_lens_blur::apply(picture, lens),
    BlurAndSharpen::CcCrossBlur { radius_x, radius_y, repeat_edges, blend } => {
      cc_cross_blur::apply(picture, [radius_x, radius_y], *repeat_edges, blend);
    }
    BlurAndSharpen::CcRadialBlur { kind, center, amount } => {
      cc_radial_blur::apply(picture, kind, center, amount);
    }
    BlurAndSharpen::CcRadialFastBlur { zoom, center, amount } => {
      cc_radial_fast_blur::apply(picture, zoom, center, amount);
    }
    BlurAndSharpen::CcVectorBlur(vector) => cc_vector_blur::apply(picture, vector),
    BlurAndSharpen::ChannelBlur(channel) => channel_blur::apply(picture, channel),
    BlurAndSharpen::DirectionalBlur { angle, length } => {
      directional_blur::apply(picture, angle, length);
    }
    BlurAndSharpen::FastBoxBlur { radius, iterations, dimensions, repeat_edges } => {
      fast_box_blur::apply(picture, [radius, iterations], dimensions, *repeat_edges);
    }
    BlurAndSharpen::GaussianBlur { radius, dimensions, repeat_edges } => {
      gaussian_blur::apply(picture, radius, dimensions, *repeat_edges);
    }
    BlurAndSharpen::RadialBlur { kind, center, amount } => {
      radial_blur::apply(picture, kind, center, amount);
    }
    BlurAndSharpen::Sharpen { amount } => SHARPEN.run(picture, picture.numbers([amount])),
    BlurAndSharpen::SmartBlur { radius, threshold, mode } => {
      smart_blur::apply(picture, radius, threshold, mode);
    }
    BlurAndSharpen::UnsharpMask { amount, radius, threshold } => {
      unsharp_mask::apply(picture, amount, radius, threshold);
    }
  }
}
