//! A Button whose arrow slides in beside the label on hover or keyboard
//! focus, to say the action goes somewhere. The arrow is the button's own
//! `::after`, a 16px box in the text's color cut to an arrow by a mask, so
//! the label stays the button's only content. CSS transitions only: the
//! arrow's box opens from nothing while the arrow slides out from behind
//! the label; with reduced motion it fades in.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// Which way the arrow points, and which side it slides in on.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ArrowDirection {
    /// Back, before the label: Previous.
    Left,
    /// Forward, after the label: Next, Learn more.
    #[default]
    Right,
}

const ARROW: &str = "after:h-4 after:shrink-0 after:bg-current after:mask-[url(data:image/svg+xml,%3Csvg%20xmlns=%27http://www.w3.org/2000/svg%27%20viewBox=%270%200%2024%2024%27%20fill=%27none%27%20stroke=%27black%27%20stroke-width=%272%27%20stroke-linecap=%27round%27%20stroke-linejoin=%27round%27%3E%3Cpath%20d=%27M5%2012h14%27/%3E%3Cpath%20d=%27m12%205%207%207-7%207%27/%3E%3C/svg%3E)] after:mask-size-[1rem] after:mask-no-repeat after:content-[''] after:forced-color-adjust-none after:transition-[width,margin,mask-position,opacity] after:duration-200 after:ease-out motion-reduce:after:transition-opacity data-[state=loading]:after:invisible";

/// Hidden at rest: the arrow's box is empty, and a negative margin takes
/// back the button's gap. Hover or keyboard focus opens both.
const SLIDES: &str = "after:w-0 after:mask-right after:opacity-0 hover:after:w-4 hover:after:opacity-100 focus-visible:after:w-4 focus-visible:after:opacity-100";

/// Shown at rest, a step back; hover or keyboard focus nudges it on.
const NUDGES: &str = "after:w-4 after:mask-position-[right_0.125rem_center] hover:after:mask-right focus-visible:after:mask-right";

/// The margin that cancels the button's gap while the arrow is hidden. The
/// small sizes have a 4px gap, the others 6px.
fn closed_gap(size: Size, direction: ArrowDirection) -> &'static str {
    let small = matches!(size, Size::Xs | Size::Sm);
    match (direction, small) {
        (ArrowDirection::Right, true) => "after:-ms-1 hover:after:ms-0 focus-visible:after:ms-0",
        (ArrowDirection::Right, false) => "after:-ms-1.5 hover:after:ms-0 focus-visible:after:ms-0",
        (ArrowDirection::Left, true) => "after:-me-1 hover:after:me-0 focus-visible:after:me-0",
        (ArrowDirection::Left, false) => "after:-me-1.5 hover:after:me-0 focus-visible:after:me-0",
    }
}

/// The arrow mirrors on its own in a right-to-left layout, so forward still
/// points the way the page reads. With `href` it's a link, arrow included.
#[component]
pub fn ArrowButton(
    #[prop(optional)] direction: ArrowDirection,
    /// Shows the arrow at rest; hover still nudges it on. For touch screens.
    #[prop(optional)]
    show_arrow: bool,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let motion = if show_arrow { NUDGES.to_string() } else { format!("{SLIDES} {}", closed_gap(size, direction)) };
    let side = match direction {
        ArrowDirection::Left => "after:order-first after:-scale-x-100 rtl:after:scale-x-100",
        ArrowDirection::Right => "rtl:after:-scale-x-100",
    };
    let class = format!("{ARROW} {motion} {side} {class}");
    match href {
        Some(href) => view! { <Button class=class href=href size=size variant=variant>{children()}</Button> }.into_any(),
        None => view! { <Button class=class disabled=disabled size=size variant=variant>{children()}</Button> }.into_any(),
    }
}
