use super::colors::GAP;
use gpui_kit::{App, InteractiveElement, IntoElement, ParentElement, Styled, div};

#[derive(Clone, Copy)]
pub struct Dragged<T> {
  pub item: T,
  pub from: usize,
}

#[derive(Clone, Copy)]
pub enum Direction {
  Across,
  Down,
}

pub fn gaps<T: 'static>(
  index: usize,
  direction: Direction,
  on_move: impl Fn(usize, usize, &mut App) + Clone + 'static,
) -> impl IntoElement {
  let gap = |gap: usize| {
    let on_move = on_move.clone();
    div()
      .flex_1()
      .border_color(GAP)
      .drag_over(move |style, _: &Dragged<T>, _, _| match (direction, gap == index) {
        (Direction::Across, true) => style.border_l_2(),
        (Direction::Across, false) => style.border_r_2(),
        (Direction::Down, true) => style.border_t_2(),
        (Direction::Down, false) => style.border_b_2(),
      })
      .on_drop(move |&Dragged { from, .. }: &Dragged<T>, _, cx| {
        let to = if gap > from { gap - 1 } else { gap };
        if to != from {
          on_move(from, to, cx);
        }
      })
  };

  let zones = match direction {
    Direction::Across => div().flex(),
    Direction::Down => div().flex().flex_col(),
  };
  zones.size_full().child(gap(index)).child(gap(index + 1))
}

pub fn shift<T>(items: &mut [T], from: usize, to: usize) {
  if from < to {
    items[from..=to].rotate_left(1);
  } else {
    items[to..=from].rotate_right(1);
  }
}
