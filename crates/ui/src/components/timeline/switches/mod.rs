mod switch;

use super::{colors::FIELD, column::Column, handle::LayerHandle};
use gpui_kit::component::Sizable;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px};
pub use switch::Switch;
use zopra::{component, view};

#[component]
pub fn Switches(column: Column, layer: LayerHandle) {
  let data = layer.read(cx);

  view! {
    // hate having to optically center stuff
    <div class="flex" ml={px(-2.0)}>
      {for (switch, icon) in column.switches() {
        <div
          id={*icon}
          class="flex items-center justify-center w-4 h-6"
          on_click={move |_, _, cx| {
            cx.stop_propagation();
            layer.update(|layer| switch.flip(layer), cx);
          }}
        >
          {match (switch.is_visible(data), switch.is_on(data)) {
            (false, _) => div(),
            (true, false) => view! { <div class="size-[14px]" bg={FIELD} /> },
            (true, true) => view! { <div><icon path={*icon} xsmall /></div> },
          }}
        </div>
      }}
    </div>
  }
}
