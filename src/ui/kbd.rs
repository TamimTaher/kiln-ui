//! Key caps for keyboard shortcuts: one key, or a chord kept together on
//! one line. They only show the key; listening for it is your code's job.

use super::class::merge;
use leptos::prelude::*;

/// One key, as a small cap. Ignores the pointer and takes no focus. Inside
/// a tooltip it turns translucent on the tooltip's color.
#[component]
pub fn Kbd(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <kbd
            class=merge(
                "pointer-events-none inline-flex h-5 w-fit min-w-5 select-none items-center justify-center gap-1 rounded-[6px] bg-muted px-1 font-sans text-xs font-medium text-foreground in-data-[slot=tooltip-content]:bg-background/20 in-data-[slot=tooltip-content]:text-background dark:in-data-[slot=tooltip-content]:bg-background/10 [&_svg:not([class*='size-'])]:size-3",
                &class,
            )
            data-slot="kbd"
        >
            {children()}
        </kbd>
    }
}

/// The keys of one chord, with anything between them such as a plus sign.
/// Left to right on any page, so a chord keeps the order it's pressed in.
#[component]
pub fn KbdGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <kbd class=merge("inline-flex items-center gap-1", &class) data-slot="kbd-group" dir="ltr">
            {children()}
        </kbd>
    }
}
