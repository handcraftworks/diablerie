use super::parts::{Caret, Cell, Name, Value};
use crate::components::timeline::{
  column::Column,
  handle::LayerHandle,
  row::{Group, Item},
};
use diablerie_core::effect::ParamType::{Scale2D, Scale3D};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{ParentElement, Styled, component::Sizable};
use zopra::{component, view};

#[component]
pub fn GroupCell(column: Column, layer: LayerHandle, group: Group) {
  let item = Item::Group(group);
  match (column, group) {
    (Column::SourceName, _) => view! {
      <Cell><Caret layer={layer} item={item} /><Name layer={layer} item={item} name={group.into()} /></Cell>
    },
    (Column::Switches, Group::Transform) => view! { <Cell><Value value="Reset" /></Cell> },
    _ => view! { <Cell /> },
  }
}

#[component]
pub fn ParamCell(column: Column, layer: LayerHandle, group: Group, index: usize) {
  let Some(param) = group.param(layer.read(cx), index) else { return view! { <Cell /> } };
  match column {
    Column::SourceName => view! {
      <Cell>
        <div class="w-3 flex-none" />
        <icon path="phosphor/timer.svg" xsmall />
        <Name layer={layer} item={Item::Param(group, index)} name={param.name} />
      </Cell>
    },
    Column::Switches => {
      let is_scale = matches!(param.value, Scale2D(_) | Scale3D(_));
      view! {
        <Cell>
          <div
            class="flex items-center gap-1"
            when={(is_scale, |this| this.child(view! { <icon path="phosphor/link.svg" xsmall /> }))}
          >
            <Value value={param.value.to_string()} />
          </div>
        </Cell>
      }
    }
    Column::Parent => view! { <Cell><icon path="phosphor/spiral.svg" xsmall /></Cell> },
    _ => view! { <Cell /> },
  }
}
