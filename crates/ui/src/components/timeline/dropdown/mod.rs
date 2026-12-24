mod menu;
mod options;

use super::{
  colors::{FIELD, TEXT},
  handle::LayerHandle,
};
use gpui_kit::component::{Sizable, popover::Popover};
use gpui_kit::{ParentElement, StyleRefinement, Styled};
pub use menu::Menu;
use options::Options;
use zopra::{component, view};

#[component]
pub fn Dropdown(menu: Menu, layer: LayerHandle) {
  let label = menu.label(layer.layers.read(cx), menu.selected(layer.read(cx)));

  view! {
    <div
      base={Popover::new(<&str>::from(menu))}
      trigger={view! {
        <button id={<&str>::from(menu)} class="w-full h-[19px] px-1 rounded-sm" bg={FIELD} xsmall>
          <div class="flex items-center w-full text-xs" text_color={TEXT}>
            <div class="flex-1 min-w-0 truncate">{label}</div>
            <icon path="phosphor/caret-down.svg" xsmall />
          </div>
        </button>
      }}
      trigger_style={StyleRefinement::default().flex_1().min_w_0()}
      class="p-1 w-[208px]"
      content={move |_, window, cx| {
        let popover = cx.entity();
        view! { <Options menu={menu} layer={layer} popover={&popover} /> }
      }}
    />
  }
}
