use super::{
  Columns,
  colors::{ACCENT, TEXT},
  column::Column,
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

#[derive(Clone, Copy)]
struct Dragged {
  column: Column,
  from: usize,
}

impl Render for Dragged {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    view! {
      <div class="h-6 px-2 rounded-sm text-xs" text_color={TEXT} bg={ACCENT}>
        <Title column={self.column} />
      </div>
    }
  }
}

#[component]
pub fn TopBar(columns: Columns, widths: &Entity<ResizableState>) {
  let order = *columns.read(cx);

  view! {
    <div class="w-full h-6 text-[#a0a0a0] border-b border-[#0a0a0a]">
      <Resizable id="timeline-columns" state={widths.clone()}>
        {for (index, column) in order.into_iter().enumerate() {
          <ResizablePanel
            size={px(column.min_width())}
            size_range={px(column.min_width())..Pixels::MAX}
          >
            <ColumnHeader column={column} index={index} columns={columns} widths={widths} />
          </ResizablePanel>
        }}
      </Resizable>
    </div>
  }
}

#[component]
fn ColumnHeader(
  column: Column,
  index: usize,
  columns: Columns,
  widths: &Entity<ResizableState>,
) {
  let widths = widths.clone();
  let drop = move |&Dragged { from, .. }: &Dragged, _: &mut Window, cx: &mut App| {
    columns.update(|columns| shift(columns, from, index), cx);
    widths.update(cx, |widths, cx| {
      let width = widths.sizes()[from];
      widths.remove_panel(from, cx);
      widths.insert_panel(Some(width), Some(index), cx);
    });
  };

  view! {
    <div
      id={index}
      class="size-full px-2 overflow-hidden"
      on_drag={(Dragged { column, from: index }, |dragged, _, _, cx| cx.new(|_| *dragged))}
      drag_over={|style, _: &Dragged, _, _| style.bg(ACCENT)}
      on_drop={drop}
    >
      <Title column={column} />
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

fn shift(columns: &mut [Column], from: usize, to: usize) {
  if from < to {
    columns[from..=to].rotate_left(1);
  } else {
    columns[to..=from].rotate_right(1);
  }
}
