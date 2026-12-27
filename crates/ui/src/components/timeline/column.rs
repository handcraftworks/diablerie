use super::drag::shift;
use super::switches::Switch::{self, FrameBlending, Prop, Quality};
use diablerie_core::layer::Props;
use std::array::from_fn;
use strum::{IntoStaticStr, VariantArray};

// all cols
#[derive(Clone, Copy, PartialEq, Eq, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "title_case")]
pub enum Column {
  #[strum(serialize = "")]
  Visibility,
  #[strum(serialize = "#")]
  Number,
  SourceName,
  Comment,
  #[strum(serialize = "")]
  Switches,
  Mode,
  #[strum(serialize = "")]
  Transparency,
  TrackMatte,
  #[strum(serialize = "")]
  MatteSwitches,
  #[strum(serialize = "Parent & Link")]
  Parent,
  Keys,
  RenderTime,
  In,
  Out,
  Duration,
  Stretch,
}

#[derive(Clone, Copy)]
pub struct Order {
  pub columns: [Column; Column::VARIANTS.len()],
  pub moving: Option<usize>,
}

impl Default for Order {
  fn default() -> Self {
    Self { columns: from_fn(|i| Column::VARIANTS[i]), moving: None }
  }
}

impl Order {
  pub fn move_column(&mut self, from: usize, to: usize) {
    shift(&mut self.columns, from, to);
    self.moving = Some(to);
  }

  pub fn opacity(&self, index: usize) -> f32 {
    if self.moving == Some(index) { 0.4 } else { 1.0 }
  }
}

impl Column {
  pub const fn min_width(self) -> f32 {
    match self {
      Self::Transparency => 30.0,
      Self::MatteSwitches | Self::Keys => 44.0,
      Self::Stretch => 60.0,
      Self::Number => 64.0,
      Self::Comment => 72.0,
      Self::Visibility | Self::In | Self::Out | Self::Duration => 76.0,
      Self::RenderTime => 88.0,
      Self::Mode => 92.0,
      Self::Parent => 96.0,
      Self::TrackMatte => 116.0,
      Self::SourceName => 136.0,
      Self::Switches => 140.0,
    }
  }

  pub const fn switches(self) -> &'static [(Switch, &'static str)] {
    match self {
      Self::Visibility => &[
        (Prop(Props::VIDEO), "phosphor/eye.svg"),
        (Prop(Props::AUDIO), "phosphor/speaker-high.svg"),
        (Prop(Props::SOLO), "phosphor/circle.svg"),
        (Prop(Props::LOCKED), "phosphor/lock.svg"),
      ],
      Self::Switches => &[
        (Prop(Props::SHY), "phosphor/ghost.svg"),
        (Prop(Props::RASTERIZE), "phosphor/sun.svg"),
        (Quality, "phosphor/line-segment.svg"),
        (Prop(Props::EFFECTS), "phosphor/function.svg"),
        (FrameBlending, "phosphor/film-strip.svg"),
        (Prop(Props::MOTION_BLUR), "phosphor/intersect.svg"),
        (Prop(Props::ADJUSTMENT), "phosphor/circle-half.svg"),
        (Prop(Props::THREE_DEE), "phosphor/cube.svg"),
      ],
      Self::Transparency => &[(Prop(Props::PRESERVE_TRANSPARENCY), "phosphor/text-t.svg")],
      Self::MatteSwitches => &[
        (Prop(Props::LUMA_MATTE), "phosphor/dice-one.svg"),
        (Prop(Props::INVERTED_MATTE), "phosphor/square-half.svg"),
      ],
      _ => &[],
    }
  }
}
