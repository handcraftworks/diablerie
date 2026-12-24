mod colors;
mod column;
mod dropdown;
mod handle;
mod layer;
mod sample;
mod switches;
mod topbar;

use gpui_kit::component::resizable::ResizableState;
use gpui_kit::{
  InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, px, uniform_list,
};
use colors::BACKGROUND;
use column::{Column, Order};
use diablerie_core::layer::Layer;
use handle::LayerHandle;
use layer::LayerRow;
use sample::layers;
use strum::VariantArray;
use topbar::TopBar;
use zopra::{
  component,
  hooks::{Signal, use_signal},
  view,
};

type Layers = Signal<Vec<Layer<'static>>>;
type Columns = Signal<Order>;

#[component]
pub fn Timeline() {
  let widths = window.use_state(cx, |_, _| ResizableState::default());
  let columns = use_signal(Column::default_order());
  let layers = use_signal(layers());
  let count = layers.read(cx).len();
  let min_width = px(Column::VARIANTS.iter().map(|column| column.min_width()).sum());

  view! {
    <div
      id="timeline"
      class="w-full h-64 text-xs"
      bg={BACKGROUND}
      overflow_x_scroll
      restrict_scroll_to_axis
    >
      <div class="flex flex-col size-full" min_w={min_width}>
        <TopBar columns={columns} widths={&widths} />
        {uniform_list("layers", count, move |rows, window, cx| {
          rows.map(|index| view! { <LayerRow layer={LayerHandle { layers, index }} columns={columns} widths={&widths} /> }).collect()
        })
        .flex_1()}
      </div>
    </div>
  }
}
