use diablerie_core::layer::{Layer, LayerType};
use zerocopy::{Immutable, IntoBytes};

/// same fields as `Layer` in draw.wgsl
#[repr(C)]
#[derive(Immutable, IntoBytes)]
pub struct GpuLayer {
  color: [f32; 4],
  anchor: [f32; 2],
  position: [f32; 2],
  scale: [f32; 2],
  size: [f32; 2],
  rotation: [f32; 2],
  opacity: [f32; 2],
}

impl GpuLayer {
  #[expect(clippy::as_conversions, reason = "`u64::from` is not const")]
  pub const BYTES: u64 = size_of::<Self>() as u64;

  pub fn new(layer: &Layer, frame: u32, size: [u16; 2]) -> Option<Self> {
    let LayerType::Solid(color) = layer.kind else { return None };
    let transform = layer.transform;
    let scale = transform.scale.value.xy(frame);
    if scale.contains(&0.0) {
      return None;
    }

    Some(Self {
      color: [color.r, color.g, color.b, color.a],
      anchor: transform.anchor.value.xy(frame),
      position: transform.position.value.xy(frame),
      scale,
      size: size.map(f32::from),
      rotation: transform.rotation.value.xy(frame),
      opacity: transform.opacity.value.xy(frame),
    })
  }
}
