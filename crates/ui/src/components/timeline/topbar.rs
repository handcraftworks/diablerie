use super::{
  Columns,
  colors::{ACCENT, TEXT},
  column::Column,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
  App, AppContext, Context, DragMoveEvent, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
  StatefulInteractiveElement, Styled, Window,
  component::{Sizable, resizable::ResizableState},
  px,
};
use zopra::{
  component,
  ui::{Resizable, ResizablePanel},
  view,
};

struct Ghost {
  column: Column,
  width: Pixels,
  y: Pixels,
}

impl Render for Ghost {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    view! {
      <div
        class="relative h-6 px-2 rounded-sm text-xs overflow-hidden"
        w={self.width}
        top={self.y - window.mouse_position().y}
        text_color={TEXT}
        bg={ACCENT}
      >
        <Title column={self.column} />
      </div>
    }
  }
}

fn landing(widths: &[Pixels], from: usize, x: Pixels) -> usize {
  let (mut left, mut to) = (px(0.0), from);
  for (index, &width) in widths.iter().enumerate() {
    let center = left + width / 2.0;
    if index < from && x < center {
      to -= 1;
    } else if index > from && x > center {
      to += 1;
    }
    left += width;
  }
  to
}

#[component]
pub fn TopBar(columns: Columns, widths: &Entity<ResizableState>) {
  let order = *columns.read(cx);
  let state = widths.clone();
  let on_drag_move = move |event: &DragMoveEvent<Column>, _: &mut Window, cx: &mut App| {
    let Some(from) = columns.read(cx).moving else { return };
    let to = landing(state.read(cx).sizes(), from, event.event.position.x - event.bounds.left());
    if to == from {
      return;
    }
    columns.update(|order| order.move_column(from, to), cx);
    state.update(cx, |widths, cx| {
      let width = widths.sizes()[from];
      widths.remove_panel(from, cx);
      widths.insert_panel(Some(width), Some(to), cx);
    });
  };

  view! {
    <div
      class="w-full h-6 text-[#a0a0a0] border-b border-[#0a0a0a]"
      on_drag_move={on_drag_move}
    >
      <Resizable id="timeline-columns" state={widths.clone()}>
        {for (index, column) in order.columns.into_iter().enumerate() {
          <ResizablePanel
            size={px(column.min_width())}
            size_range={px(column.min_width())..Pixels::MAX}
          >
            <div
              id={index}
              class="size-full px-2 overflow-hidden"
              opacity={order.opacity(index)}
              on_drag={(column, {
                let width = widths.read(cx).sizes().get(index).copied().unwrap_or_default();
                move |&column, _, window, cx| {
                  columns.update(|order| order.moving = Some(index), cx);
                  let y = window.mouse_position().y;
                  cx.new(|cx| {
                    cx.on_release(move |_, cx| columns.update(|order| order.moving = None, cx)).detach();
                    Ghost { column, width, y }
                  })
                }
              })}
            >
              <Title column={column} />
            </div>
          </ResizablePanel>
        }}
      </Resizable>
    </div>
  }
}

#[component]
fn Title(column: Column) {
  view! {
    <div
      class="flex items-center gap-1 h-full whitespace-nowrap"
      when={(matches!(column, Column::Number), |this| this.child(view! { <icon path="phosphor/tag.svg" xsmall /> }))}
    >
      {for (_, icon) in column.switches() { <icon path={*icon} xsmall /> }}
      {<&str>::from(column)}
    </div>
  }
}
