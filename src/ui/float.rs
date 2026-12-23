//! A small element pinned to a corner or edge of its parent, centered on
//! that spot so half of it hangs outside: a count on a bell, a dot on an
//! avatar, a remove button on a photo.

use super::class::merge;
use leptos::prelude::*;

/// The corner or edge it sits on. Start and end follow the reading direction.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum FloatPlacement {
    TopStart,
    TopCenter,
    #[default]
    TopEnd,
    MiddleStart,
    MiddleCenter,
    MiddleEnd,
    BottomStart,
    BottomCenter,
    BottomEnd,
}

impl FloatPlacement {
    pub fn name(self) -> &'static str {
        match self {
            Self::TopStart => "top-start",
            Self::TopCenter => "top-center",
            Self::TopEnd => "top-end",
            Self::MiddleStart => "middle-start",
            Self::MiddleCenter => "middle-center",
            Self::MiddleEnd => "middle-end",
            Self::BottomStart => "bottom-start",
            Self::BottomCenter => "bottom-center",
            Self::BottomEnd => "bottom-end",
        }
    }

    // The insets are logical but `translate` is physical, so the start and
    // end placements flip the half-outside shift under `rtl:`.
    fn class(self) -> &'static str {
        match self {
            Self::TopStart => "inset-s-0 top-0 -translate-1/2 rtl:translate-x-1/2",
            Self::TopCenter => "top-0 left-1/2 -translate-1/2",
            Self::TopEnd => "inset-e-0 top-0 translate-x-1/2 -translate-y-1/2 rtl:-translate-x-1/2",
            Self::MiddleStart => "inset-s-0 top-1/2 -translate-1/2 rtl:translate-x-1/2",
            Self::MiddleCenter => "top-1/2 left-1/2 -translate-1/2",
            Self::MiddleEnd => "inset-e-0 top-1/2 translate-x-1/2 -translate-y-1/2 rtl:-translate-x-1/2",
            Self::BottomStart => "inset-s-0 bottom-0 -translate-x-1/2 translate-y-1/2 rtl:translate-x-1/2",
            Self::BottomCenter => "bottom-0 left-1/2 -translate-x-1/2 translate-y-1/2",
            Self::BottomEnd => "inset-e-0 bottom-0 translate-x-1/2 translate-y-1/2 rtl:-translate-x-1/2",
        }
    }
}

/// Put it inside a `relative` parent. Mark it `attr:aria-hidden="true"` when
/// the control it decorates already says the same in its name.
#[component]
pub fn Float(#[prop(optional)] placement: FloatPlacement, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="float"
            data-placement=placement.name()
            class=merge(&format!("pointer-events-auto absolute z-10 {}", placement.class()), &class)
        >
            {children()}
        </div>
    }
}
