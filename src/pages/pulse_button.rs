use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::pulse_button::PulseButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pulse-button",
    group: BUTTONS_SECTION,
    title: "Pulse Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Sends soft rings out from the button's edge, one after another, to draw the eye to the next step.",
    intro: "Two rings leave the button's edge in turn, widen and fade, like ripples around a stone. They say: this one, next. Use it for a moment, not forever: the button a tour is pointing at, a call waiting to be answered, a feature someone hasn't tried. Turn it off with `pulsing` once it has been pressed, or it turns into noise. Each ring is a box shadow that spreads and fades in a CSS animation, so it follows the button's shape and takes no room in the layout. There are no rings with reduced motion.",
    file: "src/ui/pulse_button.rs",
    source: include_str!("../ui/pulse_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::pulse_button::PulseButton;

view! { <PulseButton pulsing=unseen>"See what's new"</PulseButton> }"#,
    a11y: "The rings are decoration and hidden from assistive tech, so they tell a screen reader user nothing: if the button matters now, say so in text near it. Motion that never stops is tiring and, for some people, hard to read beside, so stop the rings once they've done their job. Reduced motion removes them.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("until", "Until It's Pressed", "Pass a signal as `pulsing` and turn it off in the press handler: the rings stop once the button has been found. The reset link starts them again."),
        ("tune", "Color, Speed and Reach", "`color` is the rings' color, `duration` one ring's life in milliseconds (1800 by default) and `spread` how far it travels in pixels (12). A quick, tight ring is urgent; a slow, wide one is calm."),
    ],
    demo_source: include_str!("pulse_button.rs"),
    render,
    api: &[(
        "PulseButton",
        &[
            ("pulsing", "MaybeProp<bool>", "true", "Whether the rings run."),
            ("color", "Option<String>", "var(--primary)", "The rings' color."),
            ("duration", "Option<u32>", "1800", "One ring, in milliseconds."),
            ("spread", "Option<u32>", "12", "How far a ring travels, in pixels."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
        ],
    )],
};

demos!(hero, until, tune);

// <hero>
fn hero() -> impl IntoView {
    view! { <PulseButton size=Size::Lg>"See what's new"</PulseButton> }
}
// </hero>

// <until>
fn until() -> impl IntoView {
    let unseen = RwSignal::new(true);
    view! {
        <div class="flex flex-col items-center gap-3">
            <PulseButton on:click=move |_| unseen.set(false) pulsing=unseen>"Take the tour"</PulseButton>
            <button class="text-sm text-muted-foreground underline underline-offset-4" on:click=move |_| unseen.set(true) type="button">
                "Start pulsing again"
            </button>
        </div>
    }
}
// </until>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-8">
            <PulseButton color="var(--destructive)" duration=1000u32 pill=true spread=8u32 variant=Variant::Destructive>"Answer call"</PulseButton>
            <PulseButton color="var(--accent)" duration=2800u32 spread=20u32 variant=Variant::Outline>"Try the new editor"</PulseButton>
        </div>
    }
}
// </tune>
