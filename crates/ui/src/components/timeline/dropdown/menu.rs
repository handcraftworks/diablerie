use crate::components::timeline::{handle::LayerHandle, stack::Stack};
use diablerie_core::{layer::BlendMode, links::LayerId};
use gpui_kit::{App, SharedString};
use std::collections::HashSet;
use strum::{IntoStaticStr, VariantArray};

#[derive(Clone, Copy, IntoStaticStr)]
pub enum Menu {
  BlendMode,
  TrackMatte,
  Parent,
}

fn target(stack: &Stack, option: usize) -> Option<LayerId> {
  let position = option.checked_sub(1)?;
  (position < stack.len()).then(|| stack.id_at(position))
}

fn option(stack: &Stack, id: Option<LayerId>) -> usize {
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
    let stack = layer.layers.read(cx);
    match self {
      Self::BlendMode => layer.read(cx).blend_mode.index(),
      Self::TrackMatte => option(stack, layer.read(cx).matte),
      Self::Parent => option(stack, layer.id.parent(&stack.layers)),
    }
  }

  #[expect(clippy::disallowed_macros, reason = "only runs for the options on screen")]
  pub fn label(self, stack: &Stack, option: usize) -> SharedString {
    match (self, option) {
      (Self::BlendMode, _) => <&str>::from(BlendMode::VARIANTS[option]).into(),
      (Self::TrackMatte, 0) => "No Matte".into(),
      (Self::Parent, 0) => "None".into(),
      _ => target(stack, option)
        .map_or_else(SharedString::default, |id| format!("{option}. {}", stack.layers[id].get().name).into()),
    }
  }

  pub fn allows(self, layer: LayerHandle, option: usize, family: &HashSet<LayerId>, cx: &App) -> bool {
    let stack = layer.layers.read(cx);
    let Some(target) = target(stack, option) else { return true };
    match self {
      Self::BlendMode => true,
      Self::TrackMatte => target != layer.id && stack.layers[target].get().kind.has_pixels(),
      Self::Parent => !family.contains(&target),
    }
  }

  pub fn pick(self, layer: LayerHandle, option: usize, cx: &mut App) {
    let id = target(layer.layers.read(cx), option);
    match self {
      Self::BlendMode => layer.update(|layer| layer.blend_mode = BlendMode::VARIANTS[option], cx),
      Self::TrackMatte => layer.update(|layer| layer.matte = id, cx),
      Self::Parent => layer.set_parent(id, cx),
    }
  }
}
