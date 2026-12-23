use gpui_kit::{FontWeight, ParentElement, Styled};
use zopra::{component, ui::TitleBar, view};

#[component]
pub fn app_title_bar() {
  view! {
    <TitleBar class="border-b border-[#272a2f] bg-[#141517]">
      <div class="px-2 text-sm font-semibold text-[#d9dbe0]">"diablerie"</div>
    </TitleBar>
  }
}
