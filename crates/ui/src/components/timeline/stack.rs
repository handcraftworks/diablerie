use super::drag::shift;
use diablerie_core::{
  layer::Layer,
  links::{LayerId, LayerTree},
};

pub struct Stack {
  pub layers: LayerTree<'static>,
  order: Vec<LayerId>,
  positions: Vec<usize>,
}

fn slot(id: LayerId) -> usize {
  usize::from(id) - 1
}

impl Stack {
  pub fn new(source: impl Iterator<Item = Layer<'static>>) -> Self {
    let mut layers = LayerTree::new();
    let order: Vec<_> = source.map(|layer| layers.new_node(layer)).collect();
    let positions = (0..order.len()).collect();
    Self { layers, order, positions }
  }

  pub const fn len(&self) -> usize {
    self.order.len()
  }

  pub fn id_at(&self, position: usize) -> LayerId {
    self.order[position]
  }

  pub fn position(&self, id: LayerId) -> usize {
    self.positions[slot(id)]
  }

  pub fn move_layer(&mut self, from: usize, to: usize) {
    shift(&mut self.order, from, to);
    for position in from.min(to)..=from.max(to) {
      self.positions[slot(self.order[position])] = position;
    }
  }
}
