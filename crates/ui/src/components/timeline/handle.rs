use super::{
  Layers,
  row::{Item, Row},
};
use diablerie_core::{
  layer::Layer,
  links::{LayerId, set_parent},
};
use gpui_kit::App;
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub struct LayerHandle {
  pub layers: Layers,
  pub id: LayerId,
}

impl LayerHandle {
  pub fn read(self, cx: &App) -> &Layer<'static> {
    self.layers.read(cx).layers[self.id].get()
  }

  pub const fn row(self, item: Item) -> Row {
    Row { id: self.id, item }
  }

  pub fn position(self, cx: &App) -> usize {
    self.layers.read(cx).position(self.id)
  }

  pub fn update(self, change: impl FnOnce(&mut Layer<'static>), cx: &mut App) {
    self.layers.update(|stack| change(stack.layers[self.id].get_mut()), cx);
  }

  pub fn set_parent(self, parent: Option<LayerId>, cx: &mut App) {
    self.layers.update(|stack| set_parent(&mut stack.layers, self.id, parent), cx);
  }

  pub fn family(self, cx: &App) -> HashSet<LayerId> {
    self.id.descendants(&self.layers.read(cx).layers).collect()
  }
}
