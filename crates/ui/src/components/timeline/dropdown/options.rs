use super::Menu;
use crate::components::timeline::{colors::ACCENT, handle::LayerHandle};
use diablerie_core::layer::BlendMode;
use gpui_kit::component::popover::PopoverState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
  Entity, InteractiveElement, ParentElement, Pixels, StatefulInteractiveElement, Styled, px, rgb,
  uniform_list,
};
use strum::VariantArray;
use zopra::{component, view};

const OPTION_HEIGHT: Pixels = px(23.0);

#[component]
pub fn Options(menu: Menu, layer: LayerHandle, popover: &Entity<PopoverState>) {
  let count = menu.len(layer.layers.read(cx));
  let screen = window.display(cx).map_or(px(720.0), |display| display.bounds().size.height);
  let max_height = screen - px(80.0);

  if matches!(menu, Menu::BlendMode) {
    return view! {
      <div id="options" class="text-xs" max_h={max_height} overflow_y_scroll>
        {for (option, mode) in BlendMode::VARIANTS.iter().enumerate() {
          <div when={(mode.starts_group(), |this| this.mt_1().pt_1().border_t_1().border_color(rgb(0x003a_3a3a)))}>
            <MenuOption menu={menu} layer={layer} option={option} allowed={true} popover={popover} />
          </div>
        }}
      </div>
    };
  }

  let family = window.use_keyed_state(("family", usize::from(layer.id)), cx, |_, cx| layer.family(cx));
  let popover = popover.clone();
  view! {
    <div id="options" class="text-xs">
      {uniform_list("layers", count, move |options, window, cx| {
        options.map(|option| view! {
          <MenuOption
            menu={menu}
            layer={layer}
            option={option}
            allowed={menu.allows(layer, option, family.read(cx), cx)}
            popover={&popover}
          />
        }).collect()
      })
      .h((OPTION_HEIGHT * count).min(max_height))}
    </div>
  }
}

#[component]
fn MenuOption(
  menu: Menu,
  layer: LayerHandle,
  option: usize,
  allowed: bool,
  popover: &Entity<PopoverState>,
) {
  let selected = menu.selected(layer, cx) == option;
  let label = menu.label(layer.layers.read(cx), option);
  let popover = popover.clone();

  view! {
    <div
      id={option}
      class="flex items-center w-full leading-[17px] rounded-sm whitespace-nowrap"
      h={OPTION_HEIGHT}
      when={(!allowed, |this| this.opacity(0.4))}
      when={(allowed, |this| {
        this.hover(|style| style.bg(ACCENT)).on_click(move |_, window, cx| {
          menu.pick(layer, option, cx);
          popover.update(cx, |popover, cx| popover.dismiss(window, cx));
        })
      })}
    >
      <div class="w-5 flex-none text-center">{if selected { "•" } else { "" }}</div>
      {label}
    </div>
  }
}
