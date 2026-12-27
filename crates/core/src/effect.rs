use std::{
  fmt::{Display, Formatter, Result},
  num::NonZeroU32,
};

use gpui_kit::Rgba;
use super::links::LayerId;

pub enum ParamType<'a> {
    /// normal number (15.0)
    Scalar(Value<'a, f32>),
    /// Percentage slider (100.0%)
    Percent(Value<'a, f32>),
    /// Volume (+0.0 dB)
    Decibel(Value<'a, f32>),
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

impl<T> Value<'_, T> {
  pub fn first(&self) -> Option<&T> {
    match self {
      Self::Fixed(value) => Some(value),
      Self::Animated(keyframes) => keyframes.first().map(|keyframe| &keyframe.value),
    }
  }
}

impl Display for ParamType<'_> {
  fn fmt(&self, f: &mut Formatter) -> Result {
    match self {
      Self::Percent(value) => value.first().map(|v| write!(f, "{v:.0}%")),
      Self::Decibel(value) => value.first().map(|v| write!(f, "{v:+.1} dB")),
      Self::Angle(value) => {
        value.first().map(|v| write!(f, "{:.0}x{:+.1}°", (v / 360.0).trunc(), v % 360.0))
      }
      Self::Point2D(value) => value.first().map(|[x, y]| write!(f, "{x:.1}, {y:.1}")),
      Self::Point3D(value) => value.first().map(|[x, y, z]| write!(f, "{x:.1}, {y:.1}, {z:.1}")),
      Self::Scale2D(value) => value.first().map(|[x, y]| write!(f, "{x:.1}, {y:.1}%")),
      Self::Scale3D(value) => value.first().map(|[x, y, z]| write!(f, "{x:.1}, {y:.1}, {z:.1}%")),
      _ => None,
    }
    .unwrap_or(Ok(()))
  }
}

// TODO: deal with this later
pub struct Expression<'a> {
  id: NonZeroU32,
  expression: &'a str,
}

pub struct Param<'a> {
  pub id: NonZeroU32,
  pub name: &'a str,
  pub value: ParamType<'a>,
  // TODO: deal with default values
  pub default_val: Option<ParamType<'a>>,
  pub link: Option<NonZeroU32>,
}

pub struct Effect<'a> {
  name: &'a str,
  params: &'a [Param<'a>],
  visible: bool,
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
