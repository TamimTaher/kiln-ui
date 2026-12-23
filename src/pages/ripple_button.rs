use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::ripple_button::RippleButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ripple-button",
    group: BUTTONS_SECTION,
    title: "Ripple Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Sends a ripple out from the exact point it was pressed, as feedback that the press landed, when a tap should feel answered.",
    intro: "Each press starts a circle where the finger or pointer landed, and it spreads to cover the button as it fades. A keyboard press starts it from the center. Use it where people should feel their press was taken: a primary action, a toolbar, or a touch screen with no hover to lean on. The ripple is a CSS keyframe animation; a press only writes where it landed into two CSS variables and restarts the animation, so nothing re-renders. It's left out entirely under reduced motion.",
    file: "src/ui/ripple_button.rs",
    source: include_str!("../ui/ripple_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::ripple_button::RippleButton;

view! { <RippleButton>"Save changes"</RippleButton> }"#,
    a11y: "The ripple is decoration and hidden from assistive tech: the button is announced and activated as any Button. It starts from the center on Enter and Space, so keyboard presses get the same feedback.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("overlapping", "Overlapping ripples", "Press rapidly to start several ripples. Each fades from the point where it began."),
        ("color", "Color", "`ripple_color` is the ripple's color, any CSS color, drawn at about a third of its strength. By default it's the label's color, which reads on every variant. Here an outline button ripples in the primary color and a ghost button in the destructive one."),
        ("duration", "Duration", "`duration` is how long one ripple takes to spread and fade, in milliseconds; the default is 600. A short one suits small, frequent actions, and a long one gives a large button a slower, softer wave."),
    ],
    demo_source: include_str!("ripple_button.rs"),
    render,
    api: &[(
        "RippleButton",
        &[
            ("ripple_color", "Option<String>", "currentColor", "The ripple's color."),
            ("duration", "Option<u32>", "600", "One ripple, in milliseconds."),
            ("overlapping", "bool", "false", "Lets each press create and finish its own ripple."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("--ripple-button-x / -y", "CSS variable", "50%", "Where the last press landed."),
        ],
    )],
};

demos!(hero, overlapping, color, duration);

// <overlapping>
fn overlapping() -> impl IntoView {
    view! { <RippleButton overlapping=true size=Size::Lg>"Start a ripple"</RippleButton> }
}
// </overlapping>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <RippleButton>"Save changes"</RippleButton>
            <RippleButton variant=Variant::Outline>"Cancel"</RippleButton>
        </div>
    }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <RippleButton ripple_color="var(--primary)" variant=Variant::Outline>"Add to cart"</RippleButton>
            <RippleButton ripple_color="var(--destructive)" variant=Variant::Ghost>"Remove item"</RippleButton>
        </div>
    }
}
// </color>

// <duration>
fn duration() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <RippleButton duration=350u32 size=Size::Sm variant=Variant::Secondary>"Quick"</RippleButton>
            <RippleButton duration=1200u32 size=Size::Lg>"Slow and wide"</RippleButton>
        </div>
    }
}
// </duration>
