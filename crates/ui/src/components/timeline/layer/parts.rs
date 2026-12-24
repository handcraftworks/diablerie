use diablerie_core::layer::LayerType;
use gpui_kit::{ParentElement, Styled, component::Sizable, white};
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
pub fn Time(value: &'static str) {
  view! { <div class="text-[#4a9eff]">{value}</div> }
}
