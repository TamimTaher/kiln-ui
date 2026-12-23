//! A Button of frosted glass, for sitting on a photo, a gradient or a
//! video: a see-through tint, a blur of whatever is behind it, a light
//! top edge and a soft shadow. The tone picks the tint and the label's
//! color together, so the label stays readable on its backdrop. No motion
//! beyond the Button's own.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// What the glass is tinted with, and the label's color.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum GlassTone {
    /// The page's text color: for the page's own background, light or dark.
    #[default]
    Auto,
    /// White: for dark or saturated backdrops.
    Light,
    /// Black: for pale backdrops.
    Dark,
}

#[component]
pub fn GlassButton(
    #[prop(optional)] tone: GlassTone,
    #[prop(optional)] size: Size,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tint = match tone {
        GlassTone::Auto => "[--glass-button-tint:var(--foreground)]",
        GlassTone::Light => "[--glass-button-tint:white]",
        GlassTone::Dark => "[--glass-button-tint:black]",
    };
    view! {
        <Button
            class=format!(
                "border-[color-mix(in_oklch,var(--glass-button-tint)_22%,transparent)]! bg-[color-mix(in_oklch,var(--glass-button-tint)_10%,transparent)]! text-(--glass-button-tint)! shadow-[inset_0_1px_0_0_rgb(255_255_255/0.3),0_6px_16px_-6px_rgb(0_0_0/0.3)] backdrop-blur-md backdrop-saturate-150 hover:bg-[color-mix(in_oklch,var(--glass-button-tint)_18%,transparent)]! [&>span]:rounded-[inherit] {tint} {class}"
            )
            disabled=disabled
            pill=pill
            size=size
            variant=Variant::Ghost
        >
            // The light caught along the top edge.
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 rounded-[inherit] bg-linear-to-b from-white/20 to-transparent to-60%"
                data-slot="glass-button-sheen"
            ></span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
