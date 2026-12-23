//! An icon Button that switches the page between light and dark by
//! toggling the `dark` class on the root element, the class Tailwind's
//! `dark:` variant reads. It shows the theme you're in: a sun that turns
//! and shrinks away as a moon turns in. The icons follow the class, not a
//! state of their own, so every toggle on the page agrees. It doesn't
//! remember the choice: save it in `on_change`. With reduced motion the
//! icons only fade.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use crate::icons::{MOON, SUN};
use leptos::prelude::*;

const ICON: &str = "col-start-1 row-start-1 grid place-items-center transition-[rotate,scale,opacity] duration-300 ease-out motion-reduce:rotate-0 motion-reduce:scale-100 motion-reduce:transition-opacity";

#[component]
pub fn ThemeToggleButton(
    /// Called after each switch with whether the page is now dark.
    #[prop(optional, into)]
    on_change: Option<Callback<bool>>,
    /// The button's name for screen readers.
    #[prop(default = "Toggle light and dark theme".to_string(), into)]
    label: String,
    #[prop(default = Variant::Ghost)] variant: Variant,
    #[prop(default = Size::Icon)] size: Size,
    /// Adds a blur to the icon swap and a spring-like press.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let press = move |_| {
        let Some(root) = document().document_element() else { return };
        if let (Ok(dark), Some(cb)) = (root.class_list().toggle("dark"), on_change) {
            cb.run(dark);
        }
    };
    view! {
        <Button attr:aria-label=label class=class on:click=press size=size variant=variant press_motion=animated>
            <span aria-hidden="true" class="grid" data-slot="theme-toggle-button-icons">
                <span class=format!("{ICON} dark:-rotate-90 dark:scale-0 dark:opacity-0 {}", if animated { "motion-safe:dark:blur-[2px] motion-safe:transition-[rotate,scale,opacity,filter]!" } else { "" })>
                    <Icon d=SUN />
                </span>
                <span class=format!("{ICON} rotate-90 scale-0 opacity-0 dark:rotate-0 dark:scale-100 dark:opacity-100 {}", if animated { "motion-safe:blur-[2px] motion-safe:dark:blur-none motion-safe:transition-[rotate,scale,opacity,filter]!" } else { "" })>
                    <Icon d=MOON />
                </span>
            </span>
        </Button>
    }
}
