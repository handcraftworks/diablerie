use super::components::{timeline::topbar::TopBar, titlebar::AppTitleBar};
use gpui_kit::{ParentElement, Styled};
use zopra::{component, view};

#[component]
pub fn app() {
  view! {
    <div class="flex flex-col size-full bg-[#0a0a0a] text-[#ededed]">
      <AppTitleBar />
      <div class="flex-1" />
      <TopBar />
    </div>
  }
}
