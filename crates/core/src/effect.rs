use std::num::NonZeroU32;

pub enum ParamType {
    /// normal number (15.0)
    Scalar(f32),
    /// Percentage slider (100.0%)
    Percent(f32),
    /// Revolutions + degrees (4 x 0.0°)
    Angle(f32),
    /// 2D coords
    Point2D([f32; 2]),
    /// 3D coords
    Point3D([f32; 3]),
    /// 2D % scale (100.0, 100.0 %)
    Scale2D([f32; 2]),
    /// 3D % scale (100.0, 100.0, 100.0 %)
    Scale3D([f32; 3]),
    /// color
    Color([f32; 4]),
    /// Checkbox
    Bool(bool),
    /// Dropdown
    Enum(u16),
    /// Layer picker
    Layer(Option<NonZeroU32>),
    /// Multiple stuff (compositing options in keylight) (TODO)
    Multi(Option<NonZeroU32>),
    /// Mask // TODO: this part needs proper datatype
    Mask(Option<NonZeroU32>),
}

// TODO: deal with this later
pub struct Expression<'a> {
  id: NonZeroU32,
  expression: &'a str,
}

pub struct Param<'a> {
  id: NonZeroU32,
  animation: Option<bool>,
  name: &'a str,
  value: ParamType,
  // TODO: deal with default values
  default_val: Option<ParamType>,
  link: Option<NonZeroU32>,
}


pub struct Effect<'a> {
  name: &'a str,
  params: &'a [Param<'a>],
  visible: bool,
}

// by default, it has transform effect
