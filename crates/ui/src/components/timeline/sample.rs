// TODO: replace with the layers of the project
use crate::config::LAYER_COUNT;
use diablerie_core::effect::Transform;
use diablerie_core::keyframe::Value::Fixed;
use diablerie_core::layer::{
  BlendMode, FrameBlending, Layer, LayerQuality,
  LayerType::{self, Adjustment, Camera, Composition, Light, Null, Shape, Solid, Text},
  Props,
};
use diablerie_core::param::{
  Param,
  ParamType::{self, Angle, Decibel, Percent, Point2D, Scale2D},
};
use gpui_kit::rgb;
use std::num::NonZeroU32;

static LEVELS: Param = param("Audio Levels", Decibel(Fixed(0.0)));
static TRANSFORM: Transform = Transform {
  anchor: param("Anchor Point", Point2D(Fixed([960.0, 540.0]))),
  position: param("Position", Point2D(Fixed([960.0, 540.0]))),
  scale: param("Scale", Scale2D(Fixed([100.0, 100.0]))),
  rotation: param("Rotation", Angle(Fixed(0.0))),
  opacity: param("Opacity", Percent(Fixed(100.0))),
};

const fn param(name: &'static str, value: ParamType) -> Param<'static> {
  Param { id: NonZeroU32::MIN, name, value, default_val: None, link: None }
}

pub fn layer(name: &'static str, kind: LayerType) -> Layer<'static> {
  let props = match kind {
    Adjustment => Props::ADJUSTMENT,
    Camera | Light => Props::THREE_DEE,
    Shape | Text => Props::RASTERIZE,
    Composition => Props::AUDIO,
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
    transform: &TRANSFORM,
    audio: matches!(kind, Composition).then_some(&LEVELS),
    effects: &[],
  }
}

pub fn layers() -> impl Iterator<Item = Layer<'static>> {
  let kinds = [
    ("Adjustment Layer 1", Adjustment),
    ("Shape Layer 1", Shape),
    ("Comp 1", Composition),
    ("Null 1", Null),
    ("Camera 1", Camera),
    ("Spot Light 1", Light),
    ("<empty text layer>", Text),
    ("Red Solid 1", Solid(rgb(0x00ff_0000))),
  ];
  kinds.into_iter().cycle().take(LAYER_COUNT).map(|(name, kind)| layer(name, kind))
}
