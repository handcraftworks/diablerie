use super::{
  Columns,
  colors::{ACCENT, TEXT},
  column::Column,
  drag::{Direction, Dragged, gaps, shift},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
  App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
  StatefulInteractiveElement, Styled, Window,
  component::{Sizable, resizable::ResizableState},
  px,
};
use zopra::{
  component,
  ui::{Resizable, ResizablePanel},
  view,
};

impl Render for Dragged<Column> {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    view! {
      <div class="h-6 px-2 rounded-sm text-xs" text_color={TEXT} bg={ACCENT}>
        <Title column={self.item} />
      </div>
    }
  }
}

#[component]
pub fn TopBar(columns: Columns, widths: &Entity<ResizableState>) {
  let order = *columns.read(cx);
  let on_move = {
    let widths = widths.clone();
    move |from: usize, to: usize, cx: &mut App| {
      columns.update(|columns| shift(columns, from, to), cx);
      widths.update(cx, |widths, cx| {
        let width = widths.sizes()[from];
        widths.remove_panel(from, cx);
        widths.insert_panel(Some(width), Some(to), cx);
      });
    }
  };

  view! {
    <div class="relative w-full h-6 text-[#a0a0a0] border-b border-[#0a0a0a]">
      <Resizable id="timeline-columns" state={widths.clone()}>
        {for (index, column) in order.into_iter().enumerate() {
          <ResizablePanel
            size={px(column.min_width())}
            size_range={px(column.min_width())..Pixels::MAX}
          >
            <div
              id={index}
              class="size-full px-2 overflow-hidden"
              on_drag={(Dragged { item: column, from: index }, |dragged, _, _, cx| cx.new(|_| *dragged))}
            >
              <Title column={column} />
            </div>
          </ResizablePanel>
        }}
      </Resizable>
      <div class="absolute inset-0 flex">
        {for (index, width) in widths.read(cx).sizes().iter().enumerate() {
          <div class="h-full" flex_grow_1 flex_basis={*width}>
            {gaps::<Column>(index, Direction::Across, on_move.clone())}
          </div>
        }}
      </div>
    </div>
  }
}

#[component]
fn Title(column: Column) {
  view! {
    <div
      class="flex items-center gap-1 h-full whitespace-nowrap"
      when={(column == Column::Number, |this| this.child(view! { <icon path="phosphor/tag.svg" xsmall /> }))}
    >
      {for (_, icon) in column.switches() { <icon path={*icon} xsmall /> }}
      {<&str>::from(column)}
    </div>
  }
}
