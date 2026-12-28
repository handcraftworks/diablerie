use crate::param::Param;

#[expect(clippy::large_enum_variant, reason = "a layer only has a few effects")]
pub enum BlurAndSharpen<'a> {
  BilateralBlur { radius: Param<'a>, threshold: Param<'a>, is_colored: bool },
  CameraLensBlur(CameraLensBlur<'a>),
  CcCrossBlur { radius_x: Param<'a>, radius_y: Param<'a>, repeat_edges: bool, blend: CrossBlend },
  CcRadialBlur { kind: CcRadialType, center: Param<'a>, amount: Param<'a> },
  CcRadialFastBlur { zoom: FastZoom, center: Param<'a>, amount: Param<'a> },
  CcVectorBlur(CcVectorBlur<'a>),
  ChannelBlur(ChannelBlur<'a>),
  DirectionalBlur { angle: Param<'a>, length: Param<'a> },
  FastBoxBlur {
    radius: Param<'a>,
    iterations: Param<'a>,
    dimensions: Dimensions,
    repeat_edges: bool,
  },
  GaussianBlur { radius: Param<'a>, dimensions: Dimensions, repeat_edges: bool },
  RadialBlur { kind: RadialType, center: Param<'a>, amount: Param<'a> },
  Sharpen { amount: Param<'a> },
  SmartBlur { radius: Param<'a>, threshold: Param<'a>, mode: SmartMode },
  UnsharpMask { amount: Param<'a>, radius: Param<'a>, threshold: Param<'a> },
}

pub enum Dimensions {
  Both,
  Horizontal,
  Vertical,
}

pub enum RadialType {
  Spin,
  Zoom,
}

pub enum CcRadialType {
  StraightZoom,
  FadingZoom,
  CenteredZoom,
  Rotate,
  Scratch,
  RotateFading,
}

pub enum FastZoom {
  Standard,
  Brightest,
  Darkest,
}

pub enum CrossBlend {
  Blend,
  Add,
  Screen,
  Multiply,
  Lighten,
  Darken,
}

pub enum SmartMode {
  Normal,
  EdgeOnly,
  OverlayEdge,
}

pub struct ChannelBlur<'a> {
  pub red: Param<'a>,
  pub green: Param<'a>,
  pub blue: Param<'a>,
  pub alpha: Param<'a>,
  pub dimensions: Dimensions,
  pub repeat_edges: bool,
}

pub struct CameraLensBlur<'a> {
  pub radius: Param<'a>,
  pub blades: Param<'a>,
  pub roundness: Param<'a>,
  pub aspect: Param<'a>,
  pub rotation: Param<'a>,
  pub gain: Param<'a>,
  pub fringe: Param<'a>,
}

pub struct CcVectorBlur<'a> {
  pub kind: VectorType,
  pub property: VectorProperty,
  pub amount: Param<'a>,
  pub angle_offset: Param<'a>,
  pub softness: Param<'a>,
  pub revolutions: Param<'a>,
}

pub enum VectorType {
  Natural,
  ConstantLength,
  Perpendicular,
  DirectionCenter,
  DirectionFading,
}

pub enum VectorProperty {
  Red,
  Green,
  Blue,
  Alpha,
  Luminance,
  Lightness,
  Hue,
  Saturation,
}
