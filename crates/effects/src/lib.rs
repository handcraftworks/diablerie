//! every effect, grouped like in after effects
//!
//! to add one:
//! 1. add it to its group in `diablerie_core::effect`
//! 2. write its shader in its own folder, `shared/effect.wgsl` has what every shader can use
//! 3. run the shader in the `apply` of its group

mod blur_and_sharpen;
mod distort;
mod noise_and_grain;
mod picture;
mod shader;

pub use picture::Picture;
pub use shader::Pipelines;

use diablerie_core::effect::{Effect, EffectType};

pub fn apply(picture: &mut Picture, effect: &Effect) {
  match &effect.kind {
    EffectType::BlurAndSharpen(effect) => blur_and_sharpen::apply(picture, effect),
    EffectType::Distort(effect) => distort::apply(picture, effect),
    EffectType::NoiseAndGrain(effect) => noise_and_grain::apply(picture, effect),
  }
}
