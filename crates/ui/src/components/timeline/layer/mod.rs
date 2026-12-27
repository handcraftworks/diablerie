mod cell;
mod parts;
mod property;

use super::{
  Columns,
  colors::{ACCENT, BACKGROUND, ROW, SELECTED, TEXT},
  drag::{DraggedLayer, gaps},
  handle::LayerHandle,
  row::Item,
};
use cell::LayerCell;
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
  AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
  StatefulInteractiveElement, Styled, Window, px,
};
use parts::KindIcon;
use property::{GroupCell, ParamCell};
use zopra::{component, view};

impl Render for DraggedLayer {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let (kind, name) = (self.layer.read(cx).kind, self.layer.read(cx).name);
    view! {
      <div class="flex items-center gap-1 h-6 px-2 rounded-sm text-xs" text_color={TEXT} bg={ACCENT}>
        <KindIcon kind={kind} />{name}
      </div>
    }
  }
}

#[component]
pub fn TimelineRow(
  index: usize,
  layer: LayerHandle,
  item: Item,
  columns: Columns,
  widths: &Entity<ResizableState>,
) {
  let order = *columns.read(cx);
  let position = layer.position(cx);
  let is_layer = matches!(item, Item::Layer);
  let id = if is_layer { ("layer", usize::from(layer.id)) } else { ("property", index) };
  let is_selected = layer.layers.read(cx).selection.contains(layer.row(item));

  view! {
    <div
      id={id}
      class="relative flex w-full h-6 border-b"
      bg={if is_selected { SELECTED } else { ROW }}
      text_color={TEXT}
      border_color={BACKGROUND}
      on_click={move |event, _, cx| {
        layer.layers.update(|stack| stack.select(layer.row(item), event.modifiers()), cx);
      }}
      when={(is_layer, |this| {
        this.on_drag(DraggedLayer { layer, from: position }, |&DraggedLayer { layer, from }, _, _, cx| {
          cx.new(|_| DraggedLayer { layer, from })
        })
      })}
    >
      {for (i, column) in order.columns.into_iter().enumerate() {
        <div
          class="h-full px-2 overflow-hidden"
          flex_grow_1
          flex_basis={widths.read(cx).sizes()[i]}
          min_w={px(column.min_width())}
          opacity={order.opacity(i)}
        >
          {match item {
            Item::Layer => view! { <LayerCell column={column} layer={layer} /> },
            Item::Group(group) => view! { <GroupCell column={column} layer={layer} group={group} /> },
            Item::Param(group, index) => view! {
              <ParamCell column={column} layer={layer} group={group} index={index} />
            },
          }}
        </div>
      }}
      <div class="absolute inset-0" bottom={px(-1.0)}>
        {gaps(position, is_layer, move |from, to, cx| {
          layer.layers.update(|stack| stack.move_layer(from, to), cx);
        })}
      </div>
    </div>
  }
}
