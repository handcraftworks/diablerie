//! this is the editor

#[expect(clippy::disallowed_methods, reason = "zopra's macros clone props")]
mod app;
#[expect(
  clippy::disallowed_methods,
  clippy::disallowed_types,
  reason = "zopra's macros clone props and build Vecs"
)]
mod components;
mod config;

use app::app;
use config::WINDOW_SIZE;
use gpui_kit::{
  AppContext, Bounds, Context, IntoElement, Render, TaskExt, Window, WindowBounds, WindowOptions,
  application, assets::Assets, component::TitleBar, init, open_window,
};

struct Main;

impl Render for Main {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    app(window, cx)
  }
}

pub fn run() {
  application().with_assets(Assets).run(|cx| {
    init(cx);
    let options = WindowOptions {
      window_bounds: Some(WindowBounds::Maximized(Bounds::centered(None, WINDOW_SIZE, cx))),
      ..TitleBar::window_options()
    };
    open_window(options, cx, |_, cx| cx.new(|_| Main)).detach_and_log_err(cx);
  });
}
