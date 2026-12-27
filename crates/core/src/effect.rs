use super::param::Param;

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
