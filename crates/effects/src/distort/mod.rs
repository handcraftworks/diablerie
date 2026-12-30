use crate::{Picture, shader::Shader};
use diablerie_core::effect::distort::Distort;

static TURBULENT_DISPLACE: Shader =
  Shader::new(include_str!("turbulent_displace/turbulent_displace.wgsl"));

pub fn apply(picture: &mut Picture, effect: &Distort) {
  match effect {
    Distort::TurbulentDisplace { amount, size, evolution } => {
      TURBULENT_DISPLACE.run(picture, picture.numbers([amount, size, evolution]));
    }
  }
}
