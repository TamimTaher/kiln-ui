//! Language context for the interactive RTL examples.

use crate::ui::direction::Direction;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;

// <rtl-language>
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RtlLanguage {
    #[default]
    Arabic,
    Hebrew,
}

impl RtlLanguage {
    pub fn current() -> Self {
        use_context().unwrap_or_default()
    }

    pub fn from_code(code: &str) -> Self {
        if code == "he" { Self::Hebrew } else { Self::Arabic }
    }

    pub fn code(self) -> &'static str {
        self.text("ar", "he")
    }

    pub fn text<T>(self, arabic: T, hebrew: T) -> T {
        match self {
            Self::Arabic => arabic,
            Self::Hebrew => hebrew,
        }
    }
}
// </rtl-language>

pub fn localized(language: RtlLanguage, render: impl FnOnce() -> AnyView) -> impl IntoView {
    let owner = Owner::new();
    let demo = owner.with(move || {
        provide_context(language);
        provide_context(Direction::Rtl);
        render()
    });
    let demo = OwnedView::new_with_owner(demo, owner);
    view! {
        <div data-rtl-preview="" lang=language.code() dir="rtl" class="grid w-full min-w-0 max-w-4xl justify-items-center text-start">
            {demo}
        </div>
    }
}
