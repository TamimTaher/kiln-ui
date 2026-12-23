use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Size;
use crate::ui::neon_button::NeonButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "neon-button",
    group: BUTTONS_SECTION,
    title: "Neon Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "An outline and a label drawn like a neon tube, glowing in one bright color, that fills with light on hover.",
    intro: "At rest the button is a glowing outline with a glowing label in the same color, on a see-through face. Hovering fills the tube: the face takes the color, the label turns black and the glow spreads wider. `flicker` makes it stutter now and then like a sign with a worn starter. It belongs on dark surfaces, where the glow has something to shine against: game menus, night-mode landing pages, event sites. It's a Button with shadows for the glow and CSS transitions between the two states. The flicker stops with reduced motion.",
    file: "src/ui/neon_button.rs",
    source: include_str!("../ui/neon_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::neon_button::NeonButton;

view! { <NeonButton>"Enter"</NeonButton> }"#,
    a11y: "It's announced and pressed as any Button. At rest the label is the neon color on whatever is behind the button, so check that pair: bright colors read well on a dark surface and badly on a light one. When filled, the label is black on the neon color. Keyboard focus fills it as hover does. The flicker dims the whole button a few times a cycle, so leave it off for anything people must read at a glance.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("colors", "Colors", "`color` takes any CSS color. Pick light, saturated ones: they glow, and they keep the black label readable when the tube fills."),
        ("flicker", "Flicker", "`flicker` adds the stutter of a worn sign. `pill` rounds the ends, like a bent tube."),
    ],
    demo_source: include_str!("neon_button.rs"),
    render,
    api: &[(
        "NeonButton",
        &[
            ("color", "Option<String>", "a cyan", "The tube's color."),
            ("flicker", "bool", "false", "Stutters now and then."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("--neon-button-color", "CSS variable", "oklch(0.8 0.15 200)", "The tube's color."),
        ],
    )],
};

demos!(hero, colors, flicker);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="grid place-items-center rounded-[14px] bg-zinc-950 px-16 py-12">
            <NeonButton size=Size::Lg>"Enter the arcade"</NeonButton>
        </div>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-6 rounded-[14px] bg-zinc-950 px-12 py-10">
            <NeonButton color="oklch(0.78 0.2 340)">"Pink"</NeonButton>
            <NeonButton color="oklch(0.86 0.2 140)">"Green"</NeonButton>
            <NeonButton color="oklch(0.85 0.17 90)">"Amber"</NeonButton>
        </div>
    }
}
// </colors>

// <flicker>
fn flicker() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-6 rounded-[14px] bg-zinc-950 px-12 py-10">
            <NeonButton flicker=true>"Open late"</NeonButton>
            <NeonButton color="oklch(0.78 0.2 340)" flicker=true pill=true>"Cocktails"</NeonButton>
        </div>
    }
}
// </flicker>
