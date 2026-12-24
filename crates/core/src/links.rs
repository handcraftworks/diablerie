use std::{iter::successors, num::NonZeroU32};

use super::layer::Layer;

#[derive(Clone, Copy, Default)]
pub struct Links {
  parent: Option<NonZeroU32>,
  first_child: Option<NonZeroU32>,
  previous: Option<NonZeroU32>,
  next: Option<NonZeroU32>,
}

impl Links {
  #[must_use]
  pub const fn parent(self) -> Option<NonZeroU32> {
    self.parent
  }
}

#[expect(clippy::as_conversions, reason = "u32 always fits in usize")]
#[must_use]
pub const fn index(id: NonZeroU32) -> usize {
  id.get() as usize - 1
}

pub fn set_parent(layers: &mut [Layer], id: NonZeroU32, parent: Option<NonZeroU32>) {
  let old = layers[index(id)].links;

  if let Some(previous) = old.previous {
    layers[index(previous)].links.next = old.next;
  } else if let Some(parent) = old.parent {
    layers[index(parent)].links.first_child = old.next;
  }
  if let Some(next) = old.next {
    layers[index(next)].links.previous = old.previous;
  }

  let next = parent.and_then(|parent| layers[index(parent)].links.first_child.replace(id));
  if let Some(next) = next {
    layers[index(next)].links.previous = Some(id);
  }
  layers[index(id)].links = Links { parent, previous: None, next, ..old };
}

pub fn descendants(layers: &[Layer], root: NonZeroU32) -> impl Iterator<Item = NonZeroU32> {
  let links = |id: NonZeroU32| layers[index(id)].links;
  successors(links(root).first_child, move |&id| {
    links(id).first_child.or_else(|| {
      successors(Some(id), |&id| links(id).parent)
        .take_while(|&id| id != root)
        .find_map(|id| links(id).next)
    })
  })
}
