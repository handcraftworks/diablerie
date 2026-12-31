//! this file fucking includes the layer props
use bitflags::bitflags;
use gpui_kit::Rgba;
use strum::{IntoStaticStr, VariantArray};
use super::{
  effect::{Effect, Transform},
  links::LayerId,
  param::Param,
};

bitflags! {
    #[derive(Clone, Copy)]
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
        const PRESERVE_TRANSPARENCY = 1 << 10;
        const LUMA_MATTE = 1 << 11; /// off = alpha matte
        const INVERTED_MATTE = 1 << 12;
    }
}

#[derive(Default)]
pub enum LayerQuality {
    Wireframe = 0,
    Draft     = 1,
    #[default]
    Best      = 2,
}

#[derive(Default)]
pub enum FrameBlending {
    #[default]
    Off,
    FrameMix,
    PixelMotion,
}

// blend modes
#[derive(Clone, Copy, Default, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "title_case")]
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

impl BlendMode {
    #[must_use]
    #[expect(clippy::as_conversions, reason = "a variant is its own index")]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn starts_group(self) -> bool {
        matches!(
            self,
            Self::Darken | Self::Add | Self::Overlay | Self::Difference | Self::Hue | Self::StencilAlpha | Self::AlphaAdd
        )
    }
}

pub struct Layer<'a> {
  pub name: &'a str,
  pub kind: LayerType,
  pub comment: &'a str,
  // TODO: later think this thorugh
  pub label_color: u16,
  pub start: u32,
  pub length: u32,
  pub props: Props,
  pub quality: LayerQuality,
  pub frame_blending: FrameBlending,
  pub blend_mode: BlendMode,
  pub matte: Option<LayerId>,
  pub transform: &'a Transform<'a>,
  pub audio: Option<&'a Param<'a>>,
  pub effects: &'a [Effect<'a>],
}

impl Layer<'_> {
  /// the layer's own frame, if it's visible at this one
  #[must_use]
  pub fn local_frame(&self, frame: u32) -> Option<u32> {
    let local = frame.checked_sub(self.start)?;
    (self.props.contains(Props::VIDEO) && local < self.length).then_some(local)
  }
}

#[derive(Clone, Copy)]
pub enum LayerType {
  Shape,
  Solid(Rgba),
  Camera,
  Null,
  Light,
  Adjustment,
  Composition,
  Text,
}

impl LayerType {
  #[must_use]
  pub const fn has_pixels(self) -> bool {
    !matches!(self, Self::Camera | Self::Light)
  }
}
