use super::parts::{Caret, Cell, KindIcon, Name, Value};
use crate::components::timeline::{
  column::Column,
  dropdown::{Dropdown, Menu},
  handle::LayerHandle,
  row::Item,
  switches::Switches,
};
use gpui_kit::{Styled, component::Sizable};
use zopra::{component, view};

#[component]
pub fn LayerCell(column: Column, layer: LayerHandle) {
  let data = layer.read(cx);
  let has_pixels = data.kind.has_pixels();

  match column {
    Column::Visibility | Column::Switches | Column::Transparency | Column::MatteSwitches => view! {
      <Cell><Switches column={column} layer={layer} /></Cell>
    },
    Column::Number => {
      let number = layer.position(cx) + 1;
      view! {
        <Cell>
          <Caret layer={layer} item={Item::Layer} />
          <div class="size-3 bg-[#b5382f]" />
          {number.to_string()}
        </Cell>
      }
    }
    Column::SourceName => {
      let (kind, name) = (data.kind, data.name);
      view! { <Cell><KindIcon kind={kind} /><Name layer={layer} item={Item::Layer} name={name} /></Cell> }
    }
    Column::Comment => {
      let comment = data.comment;
      view! { <Cell>{comment}</Cell> }
    }
    Column::Mode => view! {
      <Cell visible={has_pixels}><Dropdown menu={Menu::BlendMode} layer={layer} /></Cell>
    },
    Column::TrackMatte => view! {
      <Cell visible={has_pixels}>
        <icon path="phosphor/spiral.svg" xsmall />
        <Dropdown menu={Menu::TrackMatte} layer={layer} />
      </Cell>
    },
    Column::Parent => view! {
      <Cell>
        <icon path="phosphor/spiral.svg" xsmall />
        <Dropdown menu={Menu::Parent} layer={layer} />
      </Cell>
    },
    // TODO: these items
    Column::Keys => view! { <Cell /> },
    Column::RenderTime => view! { <Cell>"9ms"<div class="flex-1 h-full bg-[#5bd6ae]" /></Cell> },
    Column::In => view! { <Cell><Value value="0:00:00:00" /></Cell> },
    Column::Out => view! { <Cell><Value value="0:00:50:10" /></Cell> },
    Column::Duration => view! { <Cell><Value value="0:00:50:12" /></Cell> },
    Column::Stretch => view! { <Cell><Value value="100.0%" /></Cell> },
  }
}
