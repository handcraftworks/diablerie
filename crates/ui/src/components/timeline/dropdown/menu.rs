use crate::components::timeline::{handle::LayerHandle, stack::Stack};
use diablerie_core::layer::{BlendMode, Layer};
use gpui_kit::{App, SharedString};
use std::{collections::HashSet, num::NonZeroU32};
use strum::{IntoStaticStr, VariantArray};

#[derive(Clone, Copy, IntoStaticStr)]
pub enum Menu {
  BlendMode,
  TrackMatte,
  Parent,
}

fn target(stack: &Stack, option: usize) -> Option<&Layer<'static>> {
  let position = option.checked_sub(1)?;
  (position < stack.len()).then(|| &stack.layers[stack.index_at(position)])
}

fn option(stack: &Stack, id: Option<NonZeroU32>) -> usize {
  id.map_or(0, |id| stack.position(id) + 1)
}

impl Menu {
  pub const fn len(self, stack: &Stack) -> usize {
    match self {
      Self::BlendMode => BlendMode::VARIANTS.len(),
      Self::TrackMatte | Self::Parent => stack.len() + 1,
    }
  }

  pub fn selected(self, layer: LayerHandle, cx: &App) -> usize {
    let (stack, layer) = (layer.layers.read(cx), layer.read(cx));
    match self {
      Self::BlendMode => layer.blend_mode.index(),
      Self::TrackMatte => option(stack, layer.matte),
      Self::Parent => option(stack, layer.links.parent()),
    }
  }

  #[expect(clippy::disallowed_macros, reason = "only runs for the options on screen")]
  pub fn label(self, stack: &Stack, option: usize) -> SharedString {
    match (self, option) {
      (Self::BlendMode, _) => <&str>::from(BlendMode::VARIANTS[option]).into(),
      (Self::TrackMatte, 0) => "No Matte".into(),
      (Self::Parent, 0) => "None".into(),
      _ => target(stack, option)
        .map_or_else(SharedString::default, |layer| format!("{option}. {}", layer.name).into()),
    }
  }

  pub fn allows(self, layer: LayerHandle, option: usize, family: &HashSet<NonZeroU32>, cx: &App) -> bool {
    let Some(target) = target(layer.layers.read(cx), option) else { return true };
    match self {
      Self::BlendMode => true,
      Self::TrackMatte => target.id != layer.read(cx).id && target.kind.has_pixels(),
      Self::Parent => !family.contains(&target.id),
    }
  }

  pub fn pick(self, layer: LayerHandle, option: usize, cx: &mut App) {
    let id = target(layer.layers.read(cx), option).map(|target| target.id);
    match self {
      Self::BlendMode => layer.update(|layer| layer.blend_mode = BlendMode::VARIANTS[option], cx),
      Self::TrackMatte => layer.update(|layer| layer.matte = id, cx),
      Self::Parent => layer.set_parent(id, cx),
    }
  }
}
