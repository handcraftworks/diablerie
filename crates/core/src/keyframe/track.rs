use super::Keyframe;

#[expect(clippy::disallowed_types, reason = "keyframes are added while editing")]
pub struct Track<T> {
  frames: Vec<u32>,
  keyframes: Vec<Keyframe<T>>,
}

impl<T> Track<T> {
  pub fn new(frame: u32, value: T) -> Self {
    Self { frames: [frame].into(), keyframes: [Keyframe::new(value)].into() }
  }

  pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, &Keyframe<T>)> {
    self.frames.iter().copied().zip(&self.keyframes)
  }

  pub fn get_mut(&mut self, frame: u32) -> Option<&mut Keyframe<T>> {
    let index = self.frames.binary_search(&frame).ok()?;
    self.keyframes.get_mut(index)
  }

  pub fn set(&mut self, frame: u32, value: T) {
    match self.get_mut(frame) {
      Some(keyframe) => keyframe.value = value,
      None => self.insert(frame, Keyframe::new(value)),
    }
  }

  pub fn shift(&mut self, from: u32, to: u32) {
    if let Some(keyframe) = self.remove(from) {
      self.remove(to);
      self.insert(to, keyframe);
    }
  }

  pub(super) fn remove(&mut self, frame: u32) -> Option<Keyframe<T>> {
    let index = self.frames.binary_search(&frame).ok()?;
    self.frames.remove(index);
    Some(self.keyframes.remove(index))
  }

  pub(super) const fn is_empty(&self) -> bool {
    self.frames.is_empty()
  }

  pub(super) const fn first(&self) -> Option<&T> {
    match self.keyframes.as_slice() {
      [first, ..] => Some(&first.value),
      [] => None,
    }
  }

  pub(super) fn around(&self, frame: u32) -> [Option<(u32, &Keyframe<T>)>; 2] {
    let next = self.frames.partition_point(|&other| other <= frame);
    let at = |index| Some((*self.frames.get(index)?, self.keyframes.get(index)?));
    [next.checked_sub(1).and_then(at), at(next)]
  }

  fn insert(&mut self, frame: u32, keyframe: Keyframe<T>) {
    let index = self.frames.partition_point(|&other| other < frame);
    self.frames.insert(index, frame);
    self.keyframes.insert(index, keyframe);
  }
}
