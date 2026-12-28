pub mod blur_and_sharpen;
pub mod distort;
pub mod noise_and_grain;

use super::param::Param;
use blur_and_sharpen::BlurAndSharpen;
use distort::Distort;
use noise_and_grain::NoiseAndGrain;

pub struct Effect<'a> {
  pub kind: EffectType<'a>,
  pub visible: bool,
}

#[expect(clippy::large_enum_variant, reason = "a layer only has a few effects")]
pub enum EffectType<'a> {
  BlurAndSharpen(BlurAndSharpen<'a>),
  Distort(Distort<'a>),
  NoiseAndGrain(NoiseAndGrain<'a>),
}

// by default, it has transform effect
pub struct Transform<'a> {
  pub anchor: Param<'a>,
  pub position: Param<'a>,
  pub scale: Param<'a>,
  pub rotation: Param<'a>,
  pub opacity: Param<'a>,
}

impl<'a> Transform<'a> {
  #[must_use]
  pub const fn params(&self) -> [&Param<'a>; 5] {
    [&self.anchor, &self.position, &self.scale, &self.rotation, &self.opacity]
  }
}
