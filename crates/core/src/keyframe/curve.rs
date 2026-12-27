use std::array::from_fn;

const LINES: usize = 32;

pub struct Path<T>([T; LINES + 1]);

impl<T: Animate> Path<T> {
  pub fn new(point: impl Fn(f32) -> T) -> Self {
    Self(from_fn(|line| point(part_of_lines(line))))
  }

  pub fn length(&self) -> f32 {
    self.0.array_windows().map(|[from, to]| from.distance(*to)).sum()
  }

  pub fn walk(&self, mut distance: f32) -> T {
    let mut lines = self.0.array_windows();
    let last = lines.next_back();
    for [from, to] in lines {
      let length = from.distance(*to);
      if distance <= length {
        return from.travel(*to, distance);
      }
      distance -= length;
    }
    last.map_or(T::ZERO, |[from, to]| from.travel(*to, distance))
  }
}

#[expect(clippy::as_conversions, clippy::cast_precision_loss, reason = "small numbers")]
const fn part_of_lines(line: usize) -> f32 {
  line as f32 / LINES as f32
}

pub fn bezier(t: f32, start_handle: f32, end_handle: f32, end: f32) -> f32 {
  let rest = 1.0 - t;
  3.0 * rest * rest * t * start_handle + 3.0 * rest * t * t * end_handle + t * t * t * end
}

pub fn time_on(time: f32, start_handle: f32, end_handle: f32) -> f32 {
  let (mut low, mut high) = (0.0, 1.0);
  let mut t = time;
  for _ in 0..20 {
    let error = bezier(t, start_handle, end_handle, 1.0) - time;
    if error.abs() < 1e-6 {
      break;
    }
    if error < 0.0 {
      low = t;
    } else {
      high = t;
    }
    let jump = t - error / slope(t, start_handle, end_handle);
    t = if low < jump && jump < high { jump } else { f32::midpoint(low, high) };
  }
  t
}

fn slope(t: f32, start_handle: f32, end_handle: f32) -> f32 {
  let rest = 1.0 - t;
  let middle = end_handle - start_handle;
  3.0 * (rest * rest * start_handle + 2.0 * rest * t * middle + t * t * (1.0 - end_handle))
}

pub trait Animate: Copy {
  const ZERO: Self;

  fn distance(self, to: Self) -> f32;
  #[must_use]
  fn travel(self, to: Self, distance: f32) -> Self;
  #[must_use]
  fn curve(self, handles: [Self; 2], to: Self, t: f32) -> Self;
}

impl Animate for f32 {
  const ZERO: Self = 0.0;

  fn distance(self, to: Self) -> f32 {
    to - self
  }

  fn travel(self, _to: Self, distance: f32) -> Self {
    self + distance
  }

  fn curve(self, [leave, arrive]: [Self; 2], to: Self, t: f32) -> Self {
    self + bezier(t, leave, to - self + arrive, to - self)
  }
}

impl<const N: usize> Animate for [f32; N] {
  const ZERO: Self = [0.0; N];

  fn distance(self, to: Self) -> f32 {
    self.iter().zip(to).map(|(from, to)| (to - from).powi(2)).sum::<f32>().sqrt()
  }

  fn travel(self, to: Self, distance: f32) -> Self {
    let whole = self.distance(to);
    if whole == 0.0 {
      return self;
    }
    from_fn(|i| self[i] + (to[i] - self[i]) * distance / whole)
  }

  fn curve(self, [leave, arrive]: [Self; 2], to: Self, t: f32) -> Self {
    from_fn(|i| self[i].curve([leave[i], arrive[i]], to[i], t))
  }
}
