use crate::{Picture, shader::Shader};
use diablerie_core::effect::noise_and_grain::NoiseAndGrain;

static FRACTAL_NOISE: Shader = Shader::new(include_str!("fractal_noise/fractal_noise.wgsl"));

pub fn apply(picture: &mut Picture, effect: &NoiseAndGrain) {
  match effect {
    NoiseAndGrain::FractalNoise { size, complexity, contrast, evolution } => {
      FRACTAL_NOISE.run(picture, picture.numbers([size, complexity, contrast, evolution]));
    }
  }
}
