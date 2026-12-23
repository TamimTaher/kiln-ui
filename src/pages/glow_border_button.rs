use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Size;
use crate::ui::glow_border_button::GlowBorderButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "glow-border-button",
    group: BUTTONS_SECTION,
    title: "Glow Border Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A border of slowly turning colors with a soft glow of the same colors behind the button, brighter on hover.",
    intro: "The button's face is the page's background, plain and readable. Around it runs a thin border of colors that turn like a slow wheel, and behind it the same colors spill out as a blurred glow that brightens when the button is hovered or focused. Use it for the action you'd put a spotlight on: upgrade, generate, try the new thing. Two copies of one conic gradient do the work, one sharp for the border and one blurred for the glow, turned together by a single CSS animation. With reduced motion the colors stay where they are.",
    file: "src/ui/glow_border_button.rs",
    source: include_str!("../ui/glow_border_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::glow_border_button::GlowBorderButton;

view! { <GlowBorderButton>"Generate"</GlowBorderButton> }"#,
    a11y: "The border and the glow are decoration and hidden from assistive tech. The label sits on the page's background color in the page's text color, so its contrast doesn't depend on the colors you pick. The focus ring shows on top of the glow.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("colors", "Colors", "`colors` is a CSS color list. Repeat the first color at the end, so the wheel has no seam where it closes. Two colors make a calm border, five a lively one."),
        ("plain", "Without the Glow", "`glow` false keeps the turning border and drops the blur behind it, for dense screens or a row of several. `duration` is one full turn in milliseconds; the default is 4000."),
    ],
    demo_source: include_str!("glow_border_button.rs"),
    render,
    api: &[(
        "GlowBorderButton",
        &[
            ("colors", "Option<String>", "pink, violet, sky, green", "The border's colors, as a CSS list."),
            ("duration", "Option<u32>", "4000", "One turn, in milliseconds."),
            ("glow", "bool", "true", "The blurred glow behind the button."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, colors, plain);

// <hero>
fn hero() -> impl IntoView {
    view! { <GlowBorderButton size=Size::Lg>"Generate"</GlowBorderButton> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-6">
            <GlowBorderButton colors="#f97316, #facc15, #f97316">"Upgrade"</GlowBorderButton>
            <GlowBorderButton colors="#22d3ee, #6366f1, #22d3ee">"Try the beta"</GlowBorderButton>
        </div>
    }
}
// </colors>

// <plain>
fn plain() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <GlowBorderButton glow=false>"Border only"</GlowBorderButton>
            <GlowBorderButton duration=1500u32 glow=false>"A faster turn"</GlowBorderButton>
        </div>
    }
}
// </plain>
