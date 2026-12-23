use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::shimmer_button::ShimmerButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shimmer-button",
    group: BUTTONS_SECTION,
    title: "Shimmer Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A soft band of light crosses the button every few seconds on its own, to keep an upgrade or a new feature quietly in view.",
    intro: "Every couple of seconds a pale band of light slides across the button from one end to the other, then rests before the next pass. It asks for a glance without asking for a click. Use it for something that should stay noticeable for a while: upgrade to Pro, a new feature, an offer that ends soon. The band is drawn in the label's color at a third of its strength, so it shows on every variant in light and dark mode. It's a gradient strip moved by one CSS animation, and it's hidden with reduced motion and while the button is disabled.",
    file: "src/ui/shimmer_button.rs",
    source: include_str!("../ui/shimmer_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::shimmer_button::ShimmerButton;

view! { <ShimmerButton>"Upgrade to Pro"</ShimmerButton> }"#,
    a11y: "The light is decoration and hidden from assistive tech, and the label stays above it at full contrast. It moves for part of every cycle without being asked, so keep it to one button on a screen. Reduced motion removes it.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("variants", "Variants", "The band takes the label's color, so it's light on the default button and dark on the outline and secondary ones, with no setup."),
        ("tune", "Color and Pace", "`shimmer_color` sets the band's color yourself, here a warm gold. `duration` is one pass and its rest in milliseconds; the default is 2500."),
    ],
    demo_source: include_str!("shimmer_button.rs"),
    render,
    api: &[(
        "ShimmerButton",
        &[
            ("shimmer_color", "Option<String>", "35% of the label's color", "The band's color."),
            ("duration", "Option<u32>", "2500", "One pass and its rest, in milliseconds."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses and hides the light."),
        ],
    )],
};

demos!(hero, variants, tune);

// <hero>
fn hero() -> impl IntoView {
    view! { <ShimmerButton size=Size::Lg>"Upgrade to Pro"</ShimmerButton> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ShimmerButton variant=Variant::Outline>"Outline"</ShimmerButton>
            <ShimmerButton variant=Variant::Secondary>"Secondary"</ShimmerButton>
            <ShimmerButton pill=true>"Pill"</ShimmerButton>
        </div>
    }
}
// </variants>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ShimmerButton shimmer_color="rgb(250 204 21 / 0.6)">"Claim your offer"</ShimmerButton>
            <ShimmerButton duration=5000u32 variant=Variant::Outline>"A slower pass"</ShimmerButton>
        </div>
    }
}
// </tune>
