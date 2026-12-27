mod cell;
mod parts;

use super::{
  Columns,
  colors::{ACCENT, BACKGROUND, TEXT},
  drag::{DraggedLayer, gaps},
  handle::LayerHandle,
};
use cell::LayerCell;
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::{
  AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
  StatefulInteractiveElement, Styled, Window, px,
};
use parts::KindIcon;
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
pub fn LayerRow(layer: LayerHandle, columns: Columns, widths: &Entity<ResizableState>) {
  let order = *columns.read(cx);
  let position = layer.position(cx);

  view! {
    <div
      id={("layer", usize::from(layer.id))}
      class="relative flex w-full h-6 bg-[#262626] border-b"
      text_color={TEXT}
      border_color={BACKGROUND}
      on_drag={(DraggedLayer { layer, from: position }, |&DraggedLayer { layer, from }, _, _, cx| {
        cx.new(|_| DraggedLayer { layer, from })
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
          <LayerCell column={column} layer={layer} />
        </div>
      }}
      <div class="absolute inset-0" bottom={px(-1.0)}>
        {gaps(position, move |from, to, cx| {
          layer.layers.update(|stack| stack.move_layer(from, to), cx);
        })}
      </div>
    </div>
  }
}
