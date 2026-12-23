use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

const INFO: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 11v5M12 8h.01";

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Side {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    // Each side falls back to the opposite one when there is no room.
    fn class(self) -> &'static str {
        match self {
            Side::Top => "mb-2 [position-area:top] [position-try-fallbacks:flip-block]",
            Side::Bottom => "mt-2 [position-area:bottom] [position-try-fallbacks:flip-block]",
            Side::Left => "mr-2 [position-area:left] [position-try-fallbacks:flip-inline]",
            Side::Right => "ml-2 [position-area:right] [position-try-fallbacks:flip-inline]",
        }
    }
}

const NOTE: &str = "m-0 max-w-64 rounded-lg border-0 bg-foreground px-3 py-1.5 text-xs \
    text-background shadow-lg [&_a]:underline [&_a]:underline-offset-2";

/// A note that opens when its button is clicked or tapped, so it works on
/// touch screens. A second click, a click elsewhere or Escape closes it.
///
/// No JavaScript of its own: the browser's Popover API opens and closes it,
/// and CSS anchor positioning places it. Both need a current browser.
#[component]
pub fn ToggleTooltip(
    /// What the note explains, such as "Info about Sales". It names both the
    /// button and the note for screen readers.
    #[prop(into)]
    label: String,
    #[prop(optional)] side: Side,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(default = Size::Icon)] size: Size,
    /// What the button shows. An info icon when left out.
    #[prop(optional, into)]
    trigger: Option<ViewFn>,
    /// Set an id to open the note from another control: give that control
    /// `attr:popovertarget` with the same id.
    #[prop(optional, into)]
    id: Option<String>,
    /// Extra classes for the note.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let id = id.unwrap_or_else(|| {
        format!("toggle-tooltip-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
    });
    let anchor = format!("--{id}");
    view! {
        <Button
            variant=variant
            size=size
            attr:aria-label=label.clone()
            attr:popovertarget=id.clone()
            attr:style=format!("anchor-name: {anchor}")
        >
            {match trigger {
                Some(trigger) => trigger.run(),
                None => view! { <Icon d=INFO /> }.into_any(),
            }}
        </Button>
        <div
            popover="auto"
            id=id
            role="dialog"
            aria-label=label
            style=format!("position-anchor: {anchor}")
            class=format!("{NOTE} {} {class}", side.class())
        >
            {children()}
        </div>
    }
}
