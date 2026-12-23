//! A pill-shaped Button with its icon in a filled circle at the end. On
//! hover and keyboard focus the circle grows until it fills the whole
//! pill, the label changes color to stay readable on it, and the icon
//! turns an eighth. One CSS transition on the circle's scale; with
//! reduced motion it's instant.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::prelude::*;

#[component]
pub fn PillButton(
    /// The icon in the circle, a path from `icons`. An up-right arrow by default.
    #[prop(default = crate::icons::ARROW_UP_RIGHT)]
    icon: &'static str,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    /// The label, before the circle.
    children: Children,
) -> impl IntoView {
    view! {
        <Button class=format!("gap-2.5! overflow-hidden pe-[3px]! ps-4! {class}") disabled=disabled pill=true size=size variant=variant>
            <span class="relative z-10 inline-flex items-center gap-[inherit] transition-colors duration-300 group-hover/button:text-primary-foreground group-focus-visible/button:text-primary-foreground">
                {children()}
            </span>
            <span aria-hidden="true" class="relative grid size-6 place-items-center" data-slot="pill-button-icon">
                // Grows from the circle until it covers the pill.
                <span class="absolute inset-0 rounded-full bg-primary transition-[scale] duration-500 ease-out group-hover/button:scale-[20] group-focus-visible/button:scale-[20] motion-reduce:transition-none"></span>
                <span class="relative grid place-items-center text-primary-foreground transition-[rotate] duration-300 group-hover/button:rotate-45 group-focus-visible/button:rotate-45 motion-reduce:transition-none [&_svg]:size-3.5!">
                    <Icon d=icon />
                </span>
            </span>
        </Button>
    }
}
