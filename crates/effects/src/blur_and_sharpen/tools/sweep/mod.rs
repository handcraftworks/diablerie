//! mixes the picture along a path

use crate::{Picture, shader::Shader};

static SHADER: Shader = Shader::new(include_str!("sweep.wgsl"));
const SAMPLES: f32 = 8.0;
const SMALLEST_STEP: f32 = 1.0 / 512.0;

/// the whole path, from its first sample to its last
#[derive(Default)]
pub struct Path {
  pub center: [f32; 2],
  pub shift: [f32; 2],
  pub angle: f32,
  pub zoom: f32,
  /// starts at the pixel, instead of going both ways
  pub is_one_way: bool,
  /// samples get weaker along the path
  pub is_fading: bool,
  /// every ring turns by a different angle
  pub is_scratched: bool,
  pub pick: Pick,
}

#[derive(Default)]
pub enum Pick {
  #[default]
  Average,
  Brightest,
  Darkest,
}

impl Path {
  /// every pass is 8 times wider than the last, so 3 passes are like 512 samples
  pub fn sweep(&self, picture: &mut Picture, pixels: f32) {
    let mut step = 1.0 / SAMPLES;
    while step * pixels.abs() > 1.0 && step > SMALLEST_STEP {
      step /= SAMPLES;
    }

    let [x, y] = self.center;
    let [right, down] = self.shift;
    let middle = if self.is_one_way { 0.0 } else { (SAMPLES - 1.0) / 2.0 };
    let fade = if self.is_fading { 3.0 } else { 0.0 };
    let pick = match self.pick {
      Pick::Average => 0.0,
      Pick::Brightest => 1.0,
      Pick::Darkest => 2.0,
    };

    while step < 1.0 {
      let [right, down, angle, zoom, fade] =
        [right, down, self.angle, self.zoom, fade].map(|whole| whole * step);
      let scratch = self.is_scratched.into();
      SHADER.run(picture, [x, y, right, down, angle, zoom, middle, fade, scratch, pick]);
      step *= SAMPLES;
    }
  }

  /// for paths that turn or zoom around their center
  pub fn sweep_around(&self, picture: &mut Picture) {
    let [width, height] = picture.size.map(f32::from);
    let [x, y] = self.center;
    let farthest = x.max(width - x).hypot(y.max(height - y));
    self.sweep(picture, farthest * self.angle.abs().max(self.zoom.abs()));
  }
}
