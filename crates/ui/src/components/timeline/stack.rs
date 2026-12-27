use super::{
  drag::shift,
  row::{Item, Open, Row},
  selection::Selection,
};
use diablerie_core::{
  layer::Layer,
  links::{LayerId, LayerTree},
};
use gpui_kit::Modifiers;

pub struct Stack {
  pub layers: LayerTree<'static>,
  pub selection: Selection,
  order: Vec<LayerId>,
  positions: Vec<usize>,
  open: Vec<Open>,
  rows: Vec<Row>,
}

fn slot(id: LayerId) -> usize {
  usize::from(id) - 1
}

impl Stack {
  pub fn new(source: impl Iterator<Item = Layer<'static>>) -> Self {
    let mut layers = LayerTree::new();
    let order: Vec<_> = source.map(|layer| layers.new_node(layer)).collect();
    let positions = (0..order.len()).collect();
    let open = order.iter().map(|_| Open::default()).collect();
    let mut stack =
      Self { layers, selection: Selection::default(), order, positions, open, rows: Vec::new() };
    stack.refresh();
    stack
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

  pub fn rows(&self) -> &[Row] {
    &self.rows
  }

  pub fn is_open(&self, row: Row) -> bool {
    self.open[slot(row.id)].get(row.item)
  }

  pub fn toggle(&mut self, row: Row) {
    self.open[slot(row.id)].toggle(row.item);
    self.refresh();
  }

  pub fn select(&mut self, row: Row, keys: Modifiers) {
    let Some(anchor) = self.selection.anchor.filter(|_| keys.shift && row.item == self.selection.item)
    else {
      return self.selection.pick(row, keys.control || keys.platform);
    };
    let (from, to) = (self.position(anchor), self.position(row.id));
    self.selection.layers.clear();
    self.selection.layers.extend(&self.order[from.min(to)..=from.max(to)]);
  }

  pub fn move_layer(&mut self, from: usize, to: usize) {
    shift(&mut self.order, from, to);
    for position in from.min(to)..=from.max(to) {
      self.positions[slot(self.order[position])] = position;
    }
    self.refresh();
  }

  fn refresh(&mut self) {
    self.rows.clear();
    for &id in &self.order {
      let items = self.open[slot(id)].items(self.layers[id].get());
      self.rows.push(Row { id, item: Item::Layer });
      self.rows.extend(items.map(|item| Row { id, item }));
    }
  }
}
