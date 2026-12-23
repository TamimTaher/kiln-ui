//! Which way the text reads, for a whole app or one region, for your own
//! code to ask with `use_direction`.
//!
//! The components here read the `dir` attribute from the page, so set `dir`
//! on the region as well: it's what flips the CSS and the arrow keys.

use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// Sets the direction within this view. It renders no element.
#[component]
pub fn DirectionProvider(direction: Direction, children: Children) -> impl IntoView {
    let owner = Owner::new();
    let view = owner.with(|| {
        provide_context(direction);
        children()
    });
    OwnedView::new_with_owner(view, owner)
}

/// The direction from the nearest `DirectionProvider`, or `Ltr`.
pub fn use_direction() -> Direction {
    use_context::<Direction>().unwrap_or_default()
}
