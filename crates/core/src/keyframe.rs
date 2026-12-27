mod curve;
mod track;

pub use curve::Animate;
pub use track::Track;

use curve::{Path, bezier, time_on};

pub enum Value<T> {
  Fixed(T),
  Animated(Track<T>),
}

pub struct Keyframe<T> {
  pub value: T,
  pub ease_in: Ease,
  pub ease_out: Ease,
  /// only for motion paths
  pub bend: Option<Bend<T>>,
}

/// one side of a keyframe in the graph editor
pub enum Ease {
  Hold,
  Linear,
  Bezier {
    /// units / frame
    speed: f32,
    /// part of the way to the other keyframe (0.0 -> 1.0)
    influence: f32,
  },
}

/// handles of a motion path, relative to their keyframe
pub struct Bend<T> {
  pub arrive: T,
  pub leave: T,
}

impl<T: Copy> Value<T> {
  pub const fn first(&self) -> Option<&T> {
    match self {
      Self::Fixed(value) => Some(value),
      Self::Animated(track) => track.first(),
    }
  }

  /// adds a keyframe when it's animated, like in after effects
  pub fn set(&mut self, frame: u32, value: T) {
    match self {
      Self::Fixed(fixed) => *fixed = value,
      Self::Animated(track) => track.set(frame, value),
    }
  }

  /// turns the stopwatch on
  pub fn animate(&mut self, frame: u32) {
    if let Self::Fixed(value) = self {
      *self = Self::Animated(Track::new(frame, *value));
    }
  }

  /// without its last keyframe, it's just a value again
  pub fn remove(&mut self, frame: u32) {
    if let Self::Animated(track) = self
      && let Some(keyframe) = track.remove(frame)
      && track.is_empty()
    {
      *self = Self::Fixed(keyframe.value);
    }
  }
}

impl<T: Animate> Value<T> {
  #[must_use]
  pub fn at(&self, frame: u32) -> Option<T> {
    let track = match self {
      Self::Fixed(value) => return Some(*value),
      Self::Animated(track) => track,
    };
    match track.around(frame) {
      [Some((start, from)), Some((end, to))] => {
        let frames = to_f32(end - start);
        Some(from.toward(to, frames, to_f32(frame - start) / frames))
      }
      [Some((_, only)), None] | [None, Some((_, only))] => Some(only.value),
      [None, None] => None,
    }
  }

  /// turns the stopwatch off
  pub fn freeze(&mut self, frame: u32) {
    if let Some(value) = self.at(frame) {
      *self = Self::Fixed(value);
    }
  }
}

impl<T> Keyframe<T> {
  const fn new(value: T) -> Self {
    Self { value, ease_in: Ease::Linear, ease_out: Ease::Linear, bend: None }
  }
}

impl<T: Animate> Keyframe<T> {
  /// `time` goes from 0.0 at this keyframe to 1.0 at the next
  fn toward(&self, next: &Self, frames: f32, time: f32) -> T {
    if matches!(self.ease_out, Ease::Hold) {
      return self.value;
    }

    let travelled = |distance| {
      let [start_time, start] = self.ease_out.handle(frames, distance);
      let [end_time, end] = next.ease_in.handle(frames, distance);
      let t = time_on(time, start_time, 1.0 - end_time);
      bezier(t, start, distance - end, distance)
    };

    if self.bend.is_none() && next.bend.is_none() {
      let distance = self.value.distance(next.value);
      return self.value.travel(next.value, travelled(distance));
    }
    let leave = self.bend.as_ref().map_or(T::ZERO, |bend| bend.leave);
    let arrive = next.bend.as_ref().map_or(T::ZERO, |bend| bend.arrive);
    let path = Path::new(|t| self.value.curve([leave, arrive], next.value, t));
    path.walk(travelled(path.length()))
  }
}

impl Ease {
  /// f9 in after effects
  pub const EASY: Self = Self::Bezier { speed: 0.0, influence: 1.0 / 3.0 };

  /// how far the handle reaches, in time and distance
  fn handle(&self, frames: f32, distance: f32) -> [f32; 2] {
    match self {
      Self::Hold | Self::Linear => [1.0 / 3.0, distance / 3.0],
      Self::Bezier { speed, influence } => [*influence, speed * influence * frames],
    }
  }
}

#[expect(clippy::as_conversions, clippy::cast_precision_loss, reason = "exact up to 16 million")]
const fn to_f32(frames: u32) -> f32 {
  frames as f32
}
