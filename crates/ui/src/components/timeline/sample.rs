// TODO: replace with the layers of the project
use crate::config::LAYER_COUNT;
use diablerie_core::layer::{
  BlendMode, FrameBlending, Layer, LayerQuality,
  LayerType::{self, Adjustment, Camera, Light, Null, Shape, Solid, Text},
  Props,
};
use gpui_kit::rgb;

pub fn layer(name: &'static str, kind: LayerType) -> Layer<'static> {
  let props = match kind {
    Adjustment => Props::ADJUSTMENT,
    Camera | Light => Props::THREE_DEE,
    Shape | Text => Props::RASTERIZE,
    _ => Props::empty(),
  };
  Layer {
    name,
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
    effects: &[],
  }
}

pub fn layers() -> impl Iterator<Item = Layer<'static>> {
  let kinds = [
    ("Adjustment Layer 1", Adjustment),
    ("Shape Layer 1", Shape),
    ("Null 1", Null),
    ("Camera 1", Camera),
    ("Spot Light 1", Light),
    ("<empty text layer>", Text),
    ("Red Solid 1", Solid(rgb(0x00ff_0000))),
  ];
  kinds.into_iter().cycle().take(LAYER_COUNT).map(|(name, kind)| layer(name, kind))
}
