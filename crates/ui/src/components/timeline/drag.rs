use super::{colors::BLUE, handle::LayerHandle};
use gpui_kit::{App, InteractiveElement, IntoElement, ParentElement, Styled, div};

pub struct DraggedLayer {
  pub layer: LayerHandle,
  pub from: usize,
}

pub fn gaps(
  position: usize,
  has_top: bool,
  on_move: impl Fn(usize, usize, &mut App) + Clone + 'static,
) -> impl IntoElement {
  let gap = |gap: usize| {
    let on_move = on_move.clone();
    div()
      .flex_1()
      .border_color(BLUE)
      .drag_over(move |style, _: &DraggedLayer, _, _| {
        if gap == position { style.border_t_2() } else { style.border_b_3() }
      })
      .on_drop(move |&DraggedLayer { from, .. }: &DraggedLayer, _, cx| {
        let to = if gap > from { gap - 1 } else { gap };
        if to != from {
          on_move(from, to, cx);
        }
      })
  };

  div().flex().flex_col().size_full().children(has_top.then(|| gap(position))).child(gap(position + 1))
}

pub fn shift<T>(items: &mut [T], from: usize, to: usize) {
  if from < to {
    items[from..=to].rotate_left(1);
  } else {
    items[to..=from].rotate_right(1);
  }
}
