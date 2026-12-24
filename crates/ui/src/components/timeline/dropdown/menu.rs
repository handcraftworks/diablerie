use crate::components::timeline::handle::LayerHandle;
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

fn id(option: usize) -> Option<NonZeroU32> {
  u32::try_from(option).ok().and_then(NonZeroU32::new)
}

fn option(id: Option<NonZeroU32>) -> usize {
  id.and_then(|id| usize::try_from(id.get()).ok()).unwrap_or_default()
}

impl Menu {
  pub const fn len(self, layers: &[Layer]) -> usize {
    match self {
      Self::BlendMode => BlendMode::VARIANTS.len(),
      Self::TrackMatte | Self::Parent => layers.len() + 1,
    }
  }

  pub fn selected(self, layer: &Layer) -> usize {
    match self {
      Self::BlendMode => layer.blend_mode.index(),
      Self::TrackMatte => option(layer.matte),
      Self::Parent => option(layer.links.parent()),
    }
  }

  #[expect(clippy::disallowed_macros, reason = "only runs for the options on screen")]
  pub fn label(self, layers: &[Layer], option: usize) -> SharedString {
    match (self, option) {
      (Self::BlendMode, _) => <&str>::from(BlendMode::VARIANTS[option]).into(),
      (Self::TrackMatte, 0) => "No Matte".into(),
      (Self::Parent, 0) => "None".into(),
      _ => format!("{option}. {}", layers[option - 1].name).into(),
    }
  }

  pub fn allows(self, layer: LayerHandle, option: usize, family: &HashSet<NonZeroU32>, cx: &App) -> bool {
    let Some(id) = id(option) else { return true };
    match self {
      Self::BlendMode => true,
      Self::TrackMatte => {
        id != layer.read(cx).id && layer.layers.read(cx)[option - 1].kind.has_pixels()
      }
      Self::Parent => !family.contains(&id),
    }
  }

  pub fn pick(self, layer: LayerHandle, option: usize, cx: &mut App) {
    match self {
      Self::BlendMode => layer.update(|layer| layer.blend_mode = BlendMode::VARIANTS[option], cx),
      Self::TrackMatte => layer.update(|layer| layer.matte = id(option), cx),
      Self::Parent => layer.set_parent(id(option), cx),
    }
  }
}
