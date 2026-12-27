use super::row::{Item, Row};
use diablerie_core::links::LayerId;
use std::collections::HashSet;

pub struct Selection {
  pub layers: HashSet<LayerId>,
  pub item: Item,
  pub anchor: Option<LayerId>,
}

impl Default for Selection {
  fn default() -> Self {
    Self { layers: HashSet::new(), item: Item::Layer, anchor: None }
  }
}

impl Selection {
  pub fn contains(&self, row: Row) -> bool {
    self.item == row.item && self.layers.contains(&row.id)
  }

  pub fn is_inside(&self, row: Row) -> bool {
    matches!(row.item, Item::Layer) && self.item != row.item && self.layers.contains(&row.id)
  }

  pub fn pick(&mut self, row: Row, add: bool) {
    if !add || self.item != row.item {
      self.layers.clear();
    }
    if !self.layers.remove(&row.id) {
      self.layers.insert(row.id);
    }
    self.item = row.item;
    self.anchor = Some(row.id);
  }
}
