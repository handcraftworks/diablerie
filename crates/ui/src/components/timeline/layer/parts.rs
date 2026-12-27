use crate::components::timeline::{
  colors::{BLUE, NAME, TEXT},
  handle::LayerHandle,
  row::Item,
};
use diablerie_core::layer::LayerType;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
  InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
  component::Sizable, white,
};
use zopra::{Children, component, view};

#[component]
pub fn Cell(visible: Option<bool>, children: Children) {
  let content = if visible.unwrap_or(true) { children() } else { Vec::new() };
  view! { <div class="flex items-center gap-1 size-full whitespace-nowrap" children={content} /> }
}

#[component]
pub fn KindIcon(kind: LayerType) {
  let path = match kind {
    LayerType::Adjustment | LayerType::Null => return view! { <div class="size-3" bg={white()} /> },
    LayerType::Solid(color) => return view! { <div class="size-3" bg={color} /> },
    LayerType::Shape => "phosphor/star.svg",
    LayerType::Camera => "phosphor/video-camera.svg",
    LayerType::Light => "phosphor/lightbulb.svg",
    LayerType::Composition => "phosphor/film-strip.svg",
    LayerType::Text => "phosphor/text-t.svg",
  };
  view! { <div><icon path={path} xsmall /></div> }
}

#[component]
pub fn Value(value: SharedString) {
  view! { <div text_color={BLUE}>{value}</div> }
}

#[component]
pub fn Caret(layer: LayerHandle, item: Item) {
  let is_open = layer.layers.read(cx).is_open(layer.row(item));
  let path = if is_open { "phosphor/caret-down.svg" } else { "phosphor/caret-right.svg" };
  view! {
    <div
      id="caret"
      class="flex flex-none items-center h-full"
      on_click={move |_, _, cx| {
        cx.stop_propagation();
        layer.layers.update(|stack| stack.toggle(layer.row(item)), cx);
      }}
    >
      <icon path={path} xsmall />
    </div>
  }
}

#[component]
pub fn Name(layer: LayerHandle, item: Item, name: &'static str) {
  let selection = &layer.layers.read(cx).selection;
  let (is_selected, is_inside) =
    (selection.contains(layer.row(item)), selection.is_inside(layer.row(item)));
  view! {
    <div
      class="px-1 border border-transparent"
      when={(is_selected, |this| this.bg(NAME))}
      when={(is_inside, |this| this.border_color(TEXT))}
    >
      {name}
    </div>
  }
}
