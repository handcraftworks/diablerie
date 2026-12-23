use gpui_kit::{
  InteractiveElement, ParentElement, Pixels, StatefulInteractiveElement, Styled, component::Sizable,
  px,
};
use zopra::{
  component,
  ui::{Resizable, ResizablePanel},
  view,
};

struct Column {
  icons: &'static [&'static str],
  label: &'static str,
  min_width: f32,
}

const fn icons(icons: &'static [&'static str], label: &'static str, min_width: f32) -> Column {
  Column { icons, label, min_width }
}

const fn text(label: &'static str, min_width: f32) -> Column {
  icons(&[], label, min_width)
}

static COLUMNS: [Column; 16] = [
  icons(
    &[
      "phosphor/eye.svg",
      "phosphor/speaker-high.svg",
      "phosphor/circle.svg", // solo
      "phosphor/lock.svg",
    ],
    "",
    76.0,
  ),
  icons(&["phosphor/tag.svg"], "#", 40.0),
  text("Source Name", 92.0),
  text("Comment", 72.0),
  icons(
    &[
      "phosphor/ghost.svg", // shy
      "phosphor/sun.svg", // rasterize
      "phosphor/line-segment.svg", // quality
      "phosphor/function.svg", // effects
      "phosphor/film-strip.svg", // frame blending
      "phosphor/intersect.svg", // motion blur
      "phosphor/circle-half.svg", // adjustment
      "phosphor/cube.svg", // 3d
    ],
    "",
    140.0,
  ),
  text("Mode", 52.0),
  text("T", 24.0),
  text("Track Matte", 84.0),
  icons(&["phosphor/dice-one.svg", "phosphor/square-half.svg"], "", 44.0),
  text("Parent & Link", 92.0),
  text("Keys", 44.0),
  text("Render Time", 88.0),
  text("In", 64.0),
  text("Out", 64.0),
  text("Duration", 68.0),
  text("Stretch", 60.0),
];

#[component]
pub fn TopBar() {
  let min_width = px(COLUMNS.iter().map(|column| column.min_width).sum());

  view! {
    <div
      id="timeline-topbar"
      class="w-full h-6 text-xs text-[#a0a0a0] bg-[#1d1d1d] border-b border-[#0a0a0a]"
      overflow_x_scroll
    >
      <div class="size-full" min_w={min_width}>
        <Resizable id="timeline-columns">
          {for column in &COLUMNS {
            <ResizablePanel
              size={px(column.min_width)}
              size_range={px(column.min_width)..Pixels::MAX}
            >
              <div class="flex items-center gap-1 h-full px-2 overflow-hidden whitespace-nowrap">
                {for icon in column.icons { <icon path={*icon} xsmall /> }}
                {column.label}
              </div>
            </ResizablePanel>
          }}
        </Resizable>
      </div>
    </div>
  }
}
