// TODO: replace with the layers of the project
use crate::config::LAYER_COUNT;
use diablerie_core::layer::{
  BlendMode, FrameBlending, Layer, LayerQuality,
  LayerType::{self, Adjustment, Camera, Light, Null, Shape, Solid, Text},
  Props,
};
use diablerie_core::links::Links;
use gpui_kit::rgb;
use std::num::NonZeroU32;

pub fn layer(id: NonZeroU32, name: &'static str, kind: LayerType) -> Layer<'static> {
  let props = match kind {
    Adjustment => Props::ADJUSTMENT,
    Camera | Light => Props::THREE_DEE,
    Shape | Text => Props::RASTERIZE,
    _ => Props::empty(),
  };
  Layer {
    name,
    id,
    kind,
    comment: "",
    label_color: 0,
    start: 0,
    length: 1504,
    props: props | Props::VIDEO | Props::SHY,
    quality: LayerQuality::default(),
    frame_blending: FrameBlending::default(),
    blend_mode: BlendMode::default(),
    matte: None,
    links: Links::default(),
    effects: &[],
  }
}

pub fn layers() -> Vec<Layer<'static>> {
  let kinds = [
    ("Adjustment Layer 1", Adjustment),
    ("Shape Layer 1", Shape),
    ("Null 1", Null),
    ("Camera 1", Camera),
    ("Spot Light 1", Light),
    ("<empty text layer>", Text),
    ("Red Solid 1", Solid(rgb(0x00ff_0000))),
  ];
  let ids = (1..).filter_map(NonZeroU32::new);
  let layers = ids.zip(kinds.into_iter().cycle()).map(|(id, (name, kind))| layer(id, name, kind));
  layers.take(LAYER_COUNT).collect()
}
