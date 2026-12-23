use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::shine_button::ShineButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shine-button",
    group: BUTTONS_SECTION,
    title: "Shine Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A glint of light sweeps across the button once, at a slant, when it's hovered, like light catching polished metal.",
    intro: "Hover the button and a thin slanted streak of light runs across it once, from the start edge to the end, and is gone. Leave and come back and it runs again. It's a small reward for pointing at the right thing, and it stays out of the way otherwise. Use it for primary actions that should feel a little polished: buy, subscribe, download. The glint waits off the start edge and a CSS transition, switched on only by hover, carries it across; leaving puts it straight back, so it never sweeps backward. It's hidden with reduced motion.",
    file: "src/ui/shine_button.rs",
    source: include_str!("../ui/shine_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::shine_button::ShineButton;

view! { <ShineButton>"Buy now"</ShineButton> }"#,
    a11y: "The glint is decoration and hidden from assistive tech; the label stays above it at full contrast. Keyboard focus sets it off as hover does. Reduced motion removes it.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("variants", "Variants", "The glint takes the label's color, so it's light on the default button and dark on the outline and secondary ones."),
        ("tune", "Color and Speed", "`shine_color` sets the glint's color, here gold. `duration` is one sweep in milliseconds; the default is 700."),
    ],
    demo_source: include_str!("shine_button.rs"),
    render,
    api: &[(
        "ShineButton",
        &[
            ("shine_color", "Option<String>", "45% of the label's color", "The glint's color."),
            ("duration", "Option<u32>", "700", "One sweep, in milliseconds."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, variants, tune);

// <hero>
fn hero() -> impl IntoView {
    view! { <ShineButton size=Size::Lg>"Buy now"</ShineButton> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ShineButton variant=Variant::Outline>"Outline"</ShineButton>
            <ShineButton variant=Variant::Secondary>"Secondary"</ShineButton>
            <ShineButton pill=true>"Pill"</ShineButton>
        </div>
    }
}
// </variants>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ShineButton shine_color="rgb(250 204 21 / 0.7)">"Go premium"</ShineButton>
            <ShineButton duration=1400u32 size=Size::Lg variant=Variant::Outline>"A slower sweep"</ShineButton>
        </div>
    }
}
// </tune>
