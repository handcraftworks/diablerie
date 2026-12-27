use diablerie_core::{effect::Param, layer::Layer, links::LayerId};
use strum::{IntoStaticStr, VariantArray};

#[derive(Clone, Copy, PartialEq, IntoStaticStr, VariantArray)]
pub enum Group {
  Transform,
  Audio,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Item {
  Layer,
  Group(Group),
  Param(Group, usize),
}

#[derive(Clone, Copy)]
pub struct Row {
  pub id: LayerId,
  pub item: Item,
}

#[derive(Default)]
pub struct Open {
  layer: bool,
  transform: bool,
  audio: bool,
}

impl Group {
  pub fn param<'a>(self, layer: &Layer<'a>, index: usize) -> Option<&'a Param<'a>> {
    match self {
      Self::Transform => layer.transform.params().get(index).copied(),
      Self::Audio => layer.audio.filter(|_| index == 0),
    }
  }
}

impl Open {
  pub const fn get(&self, item: Item) -> bool {
    match item {
      Item::Layer => self.layer,
      Item::Group(Group::Transform) => self.transform,
      Item::Group(Group::Audio) => self.audio,
      Item::Param(..) => false,
    }
  }

  pub const fn toggle(&mut self, item: Item) {
    match item {
      Item::Layer => self.layer = !self.layer,
      Item::Group(Group::Transform) => self.transform = !self.transform,
      Item::Group(Group::Audio) => self.audio = !self.audio,
      Item::Param(..) => {}
    }
  }

  pub fn items(&self, layer: &Layer) -> impl Iterator<Item = Item> {
    let groups = if self.layer { Group::VARIANTS } else { &[] };
    let groups = groups.iter().filter(|group| group.param(layer, 0).is_some());
    groups.flat_map(move |&group| {
      let params = (0..).take_while(move |&i| {
        self.get(Item::Group(group)) && group.param(layer, i).is_some()
      });
      [Item::Group(group)].into_iter().chain(params.map(move |i| Item::Param(group, i)))
    })
  }
}
