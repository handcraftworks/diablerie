use super::drag::shift;
use diablerie_core::{layer::Layer, links::index};
use std::num::NonZeroU32;

pub struct Stack {
  pub layers: Vec<Layer<'static>>,
  order: Vec<usize>,
  positions: Vec<usize>,
}

impl Stack {
  pub fn new(layers: Vec<Layer<'static>>) -> Self {
    let order = (0..layers.len()).collect();
    let positions = (0..layers.len()).collect();
    Self { layers, order, positions }
  }

  pub const fn len(&self) -> usize {
    self.layers.len()
  }

  pub fn index_at(&self, position: usize) -> usize {
    self.order[position]
  }

  pub fn position(&self, id: NonZeroU32) -> usize {
    self.positions[index(id)]
  }

  pub fn move_layer(&mut self, from: usize, to: usize) {
    shift(&mut self.order, from, to);
    for position in from.min(to)..=from.max(to) {
      self.positions[self.order[position]] = position;
    }
  }
}
