use diablerie_core::layer::{FrameBlending, Layer, LayerQuality, LayerType, Props};

#[derive(Clone, Copy)]
pub enum Switch {
  Prop(Props),
  Quality,
  FrameBlending,
}

impl Switch {
  pub fn is_on(self, layer: &Layer) -> bool {
    match self {
      Self::Prop(prop) => layer.props.contains(prop),
      Self::Quality => matches!(layer.quality, LayerQuality::Best),
      Self::FrameBlending => !matches!(layer.frame_blending, FrameBlending::Off),
    }
  }

  /// has switch or not
  pub fn is_visible(self, layer: &Layer) -> bool {
    let kind = layer.kind;
    let Self::Prop(prop) = self else { return kind.has_pixels() };

    let mut props = Props::all();
    props.set(Props::AUDIO, matches!(kind, LayerType::Composition));
    props.set(
      Props::RASTERIZE,
      matches!(kind, LayerType::Shape | LayerType::Text | LayerType::Composition),
    );
    props.set(Props::EFFECTS | Props::MOTION_BLUR | Props::PRESERVE_TRANSPARENCY, kind.has_pixels());
    props.set(Props::LUMA_MATTE | Props::INVERTED_MATTE, layer.matte.is_some());
    props.contains(prop)
  }

  pub fn flip(self, layer: &mut Layer) {
    match (self, self.is_on(layer)) {
      (Self::Prop(prop), _) => layer.props.toggle(prop),
      (Self::Quality, true) => layer.quality = LayerQuality::Draft,
      (Self::Quality, false) => layer.quality = LayerQuality::Best,
      (Self::FrameBlending, true) => layer.frame_blending = FrameBlending::Off,
      (Self::FrameBlending, false) => layer.frame_blending = FrameBlending::FrameMix,
    }
  }
}
