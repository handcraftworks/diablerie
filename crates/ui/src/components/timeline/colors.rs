use gpui_kit::Rgba;

pub const ACCENT: Rgba = hex(0x002f_5d8a);
pub const BACKGROUND: Rgba = hex(0x001d_1d1d);
pub const FIELD: Rgba = hex(0x0017_1717);
pub const BLUE: Rgba = hex(0x004a_9eff);
pub const NAME: Rgba = hex(0x006a_6a6a);
pub const ROW: Rgba = hex(0x0026_2626);
pub const SELECTED: Rgba = hex(0x0040_4040);
pub const TEXT: Rgba = hex(0x00c8_c8c8);

#[expect(clippy::as_conversions, reason = "gpui's `rgb` and `f32::from` are not const")]
const fn hex(rgb: u32) -> Rgba {
  let [_, r, g, b] = rgb.to_be_bytes();
  Rgba { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 }
}
