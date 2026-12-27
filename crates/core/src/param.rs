use super::{keyframe::Value, links::LayerId};
use gpui_kit::Rgba;
use std::{
  fmt::{Display, Formatter, Result},
  num::NonZeroU32,
};

pub enum ParamType {
  /// normal number (15.0)
  Scalar(Value<f32>),
  /// Percentage slider (100.0%)
  Percent(Value<f32>),
  /// Volume (+0.0 dB)
  Decibel(Value<f32>),
  /// Revolutions + degrees (4 x 0.0°)
  Angle(Value<f32>),
  /// 2D coords
  Point2D(Value<[f32; 2]>),
  /// 3D coords
  Point3D(Value<[f32; 3]>),
  /// 2D % scale (100.0, 100.0 %)
  Scale2D(Value<[f32; 2]>),
  /// 3D % scale (100.0, 100.0, 100.0 %)
  Scale3D(Value<[f32; 3]>),
  /// color
  Color(Value<Rgba>),
  /// Checkbox
  Bool(Value<bool>),
  /// Dropdown
  Enum(Value<u16>),
  /// Layer picker
  Layer(Option<LayerId>),
  /// Multiple stuff (compositing options in keylight) (TODO)
  Multi(Option<NonZeroU32>),
  /// Mask // TODO: this part needs proper datatype
  Mask(Option<NonZeroU32>),
}

impl ParamType {
  #[must_use]
  pub fn xy(&self, frame: u32) -> [f32; 2] {
    match self {
      Self::Scalar(value) | Self::Percent(value) | Self::Angle(value) => {
        value.at(frame).map(|x| [x, 0.0])
      }
      Self::Point2D(value) | Self::Scale2D(value) => value.at(frame),
      Self::Point3D(value) | Self::Scale3D(value) => value.at(frame).map(|[x, y, _]| [x, y]),
      _ => None,
    }
    .unwrap_or_default()
  }
}

impl Display for ParamType {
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
  pub value: ParamType,
  // TODO: deal with default values
  pub default_val: Option<ParamType>,
  pub link: Option<NonZeroU32>,
}
