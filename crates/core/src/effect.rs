use std::num::NonZeroU32;

use gpui_kit::Rgba;
use super::links::LayerId;

pub enum ParamType<'a> {
    /// normal number (15.0)
    Scalar(Value<'a, f32>),
    /// Percentage slider (100.0%)
    Percent(Value<'a, f32>),
    /// Revolutions + degrees (4 x 0.0°)
    Angle(Value<'a, f32>),
    /// 2D coords
    Point2D(Value<'a, [f32; 2]>),
    /// 3D coords
    Point3D(Value<'a, [f32; 3]>),
    /// 2D % scale (100.0, 100.0 %)
    Scale2D(Value<'a, [f32; 2]>),
    /// 3D % scale (100.0, 100.0, 100.0 %)
    Scale3D(Value<'a, [f32; 3]>),
    /// color
    Color(Value<'a, Rgba>),
    /// Checkbox
    Bool(Value<'a, bool>),
    /// Dropdown
    Enum(Value<'a, u16>),
    /// Layer picker
    Layer(Option<LayerId>),
    /// Multiple stuff (compositing options in keylight) (TODO)
    Multi(Option<NonZeroU32>),
    /// Mask // TODO: this part needs proper datatype
    Mask(Option<NonZeroU32>),
}

/// graphing
pub struct Handle {
  /// units / sec
  speed: f32,
  /// part of segment (0.0 -> 1.0)
  influence: f32,
}

pub enum Easing {
  Hold,
  Linear,
  Bezier { leave: Handle, arrive: Handle },
}

pub struct Keyframe<T> {
  frame: u32,
  value: T,
  easing: Easing,
}

pub enum Value<'a, T> {
  Fixed(T),
  Animated(&'a [Keyframe<T>]),
}

// TODO: deal with this later
pub struct Expression<'a> {
  id: NonZeroU32,
  expression: &'a str,
}

pub struct Param<'a> {
  id: NonZeroU32,
  name: &'a str,
  value: ParamType<'a>,
  // TODO: deal with default values
  default_val: Option<ParamType<'a>>,
  link: Option<NonZeroU32>,
}

pub struct Effect<'a> {
  name: &'a str,
  params: &'a [Param<'a>],
  visible: bool,
}

// by default, it has transform effect
pub struct Transform<'a> {
  anchor: Param<'a>,
  position: Param<'a>,
  scale: Param<'a>,
  rotation: Param<'a>,
  opacity: Param<'a>,
}
