//! this file fucking includes the layer props
use std::num::NonZeroU32;

use bitflags::bitflags;
use super::effect::Effect;

bitflags! {
    pub struct Props: u16 {
        const VIDEO = 1 << 0;
        const AUDIO = 1 << 1;
        const SOLO = 1 << 2;
        const LOCKED = 1 << 3;
        const SHY = 1 << 4;
        const RASTERIZE = 1 << 5;
        // QUALITY gonna be a fucking enum
        // MOTION_BLUR gonna be a fucking enum
        const EFFECTS = 1 << 6;
        const MOTION_BLUR = 1 << 7;
        const ADJUSTMENT = 1 << 8;
        const THREE_DEE = 1 << 9;
    }
}

#[derive(Default)]
pub enum LayerQuality {
    Wireframe = 0,
    Draft     = 1,
    #[default]
    Best      = 2,
}

/// motion blur
#[derive(Default)]
pub enum FrameBlending {
    #[default]
    Off,
    FrameMix,
    PixelMotion,
}

// blend modes
#[derive(Default)]
pub enum BlendMode {
    // usual
    #[default]
    Normal,
    Dissolve,
    DancingDissolve,

    // darky
    Darken,
    Multiply,
    ColorBurn,
    ClassicColorBurn,
    LinearBurn,
    DarkerColor,

    // lighty
    Add,
    Lighten,
    Screen,
    ColorDodge,
    ClassicColorDodge,
    LinearDodge,
    LighterColor,

    // contrasty
    Overlay,
    SoftLight,
    HardLight,
    LinearLight,
    VividLight,
    PinLight,
    HardMix,

    // inversion
    Difference,
    ClassicDifference,
    Exclusion,
    Subtract,
    Divide,

    // component
    Hue,
    Saturation,
    Color,
    Luminosity,

    // matte
    StencilAlpha,
    StencilLuma,
    SilhouetteAlpha,
    SilhouetteLuma,

    // utils
    AlphaAdd,
    LuminescentPremul,
}

pub struct matteProps {
    layer_id: NonZeroU32,
    transparency_preserve: bool,
    // 0 = luma, 1 = alpha
    luma_alpha: bool,
    intert: bool

}

pub struct Layer<'a> {
  name: &'a str,
  id: NonZeroU32,
  comment: &'a str,
  // TODO: later think this thorugh
  label_color: u16,
  start: u32,
  length: u32,
  props: Props,
  quality: LayerQuality,
  motion_blur: FrameBlending,
  blend_mode: BlendMode,
  matte: Option<matteProps>,
  parent_link: Option<NonZeroU32>,
  effects: &'a [Effect<'a>],
}
