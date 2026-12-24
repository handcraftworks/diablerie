use super::Layers;
use diablerie_core::{
  layer::Layer,
  links::{descendants, set_parent},
};
use gpui_kit::App;
use std::{collections::HashSet, iter::once, num::NonZeroU32};

#[derive(Clone, Copy)]
pub struct LayerHandle {
  pub layers: Layers,
  pub index: usize,
}

impl LayerHandle {
  pub fn read(self, cx: &App) -> &Layer<'static> {
    &self.layers.read(cx)[self.index]
  }

  pub fn update(self, change: impl FnOnce(&mut Layer<'static>), cx: &mut App) {
    self.layers.update(|layers| change(&mut layers[self.index]), cx);
  }

  pub fn set_parent(self, parent: Option<NonZeroU32>, cx: &mut App) {
    let id = self.read(cx).id;
    self.layers.update(|layers| set_parent(layers, id, parent), cx);
  }

  pub fn family(self, cx: &App) -> HashSet<NonZeroU32> {
    let id = self.read(cx).id;
    once(id).chain(descendants(self.layers.read(cx), id)).collect()
  }
}
