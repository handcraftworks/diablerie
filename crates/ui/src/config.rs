use gpui_kit::{Pixels, Size, px};

// TODO: make this user changable, later
pub const WINDOW_SIZE: Size<Pixels> = Size {
  width: px(1280.0),
  height: px(720.0),
};

// TODO: use the number of layers in the project
pub const LAYER_COUNT: usize = 10_000;
