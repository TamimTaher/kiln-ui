//! A Button whose label tips away on hover and keyboard focus while a
//! second face swings in over it, with its own label and colors: "Buy" to
//! "$12", "Follow" to "Thanks". The back is decoration for pointer and
//! keyboard users, so the name stays the front label. Both labels are
//! laid out, so the width fits the longer one. CSS transitions only; with
//! reduced motion the faces cross-fade.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// The front label tips away first; the back waits for it, and the other
/// way around on the way out.
const FRONT: &str = "col-start-1 row-start-1 inline-flex items-center justify-center gap-[inherit] transition-[transform,opacity] delay-150 duration-150 ease-in group-hover/button:opacity-0 group-hover/button:delay-0 group-focus-visible/button:opacity-0 group-focus-visible/button:delay-0";
const BACK: &str = "pointer-events-none absolute -inset-px grid place-items-center rounded-[inherit] opacity-0 transition-[transform,opacity] duration-200 ease-out group-hover/button:opacity-100 group-hover/button:delay-150 group-focus-visible/button:opacity-100 group-focus-visible/button:delay-150";

#[component]
pub fn FlipButton(
    /// The back face's label.
    #[prop(into)]
    back: String,
    /// Flips around the vertical axis, like a door, instead of like a calendar.
    #[prop(optional)]
    sideways: bool,
    /// The back face's colors as classes. Contrasts with the variant by default.
    #[prop(optional, into)]
    back_class: Option<String>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    /// The front label; it names the button.
    children: Children,
) -> impl IntoView {
    let back_class = back_class.unwrap_or_else(|| {
        match variant {
            Variant::Default => "bg-secondary text-secondary-foreground",
            _ => "bg-primary text-primary-foreground",
        }
        .to_string()
    });
    let (front_turn, back_turn) = if sideways {
        (
            "motion-safe:group-hover/button:[transform:perspective(20rem)_rotateY(90deg)] motion-safe:group-focus-visible/button:[transform:perspective(20rem)_rotateY(90deg)]",
            "motion-safe:[transform:perspective(20rem)_rotateY(-90deg)] motion-safe:group-hover/button:[transform:perspective(20rem)_rotateY(0deg)] motion-safe:group-focus-visible/button:[transform:perspective(20rem)_rotateY(0deg)]",
        )
    } else {
        (
            "motion-safe:group-hover/button:[transform:perspective(20rem)_rotateX(90deg)] motion-safe:group-focus-visible/button:[transform:perspective(20rem)_rotateX(90deg)]",
            "motion-safe:[transform:perspective(20rem)_rotateX(-90deg)] motion-safe:group-hover/button:[transform:perspective(20rem)_rotateX(0deg)] motion-safe:group-focus-visible/button:[transform:perspective(20rem)_rotateX(0deg)]",
        )
    };
    view! {
        <Button class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled size=size variant=variant>
            <span class="grid">
                <span class=format!("{FRONT} {front_turn}") data-slot="flip-button-front">{children()}</span>
                // Unseen: makes room for the back label when it's the longer one.
                <span aria-hidden="true" class="invisible col-start-1 row-start-1">{back.clone()}</span>
            </span>
            <span aria-hidden="true" class=format!("{BACK} {back_turn} {back_class}") data-slot="flip-button-back">{back}</span>
        </Button>
    }
}
