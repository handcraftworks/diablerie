mod cell;
mod parts;

use super::{
  Columns,
  colors::{BACKGROUND, TEXT},
  handle::LayerHandle,
};
use cell::LayerCell;
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::{Entity, InteractiveElement, ParentElement, Styled, px};
use zopra::{component, view};

#[component]
pub fn LayerRow(layer: LayerHandle, columns: Columns, widths: &Entity<ResizableState>) {
  let order = *columns.read(cx);

  view! {
    <div
      id={("layer", layer.index)}
      class="flex w-full h-6 bg-[#262626] border-b"
      text_color={TEXT}
      border_color={BACKGROUND}
    >
      {for (i, column) in order.into_iter().enumerate() {
        <div
          class="h-full px-2 overflow-hidden"
          flex_grow_1
          flex_basis={widths.read(cx).sizes()[i]}
          min_w={px(column.min_width())}
        >
          <LayerCell column={column} layer={layer} />
        </div>
      }}
    </div>
  }
}
