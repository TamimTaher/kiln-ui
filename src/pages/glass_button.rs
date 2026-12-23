use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Size;
use crate::ui::glass_button::{GlassButton, GlassTone};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "glass-button",
    group: BUTTONS_SECTION,
    title: "Glass Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A frosted glass button that blurs whatever is behind it, for actions that sit on a photo, a gradient or a video.",
    intro: "The button is a see-through tint with a blur of the backdrop behind it, a thin bright line along its top edge and a soft shadow under it, so it reads as a pane of glass lying on the picture. Use it where a solid button would cover too much: hero images, video players, cards with artwork. `tone` picks the tint and the label color together: Light for dark or saturated backdrops, Dark for pale ones, Auto for the page's own background. It's a Button with a few classes on it; there's no motion of its own.",
    file: "src/ui/glass_button.rs",
    source: include_str!("../ui/glass_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::glass_button::{GlassButton, GlassTone};

view! { <GlassButton tone=GlassTone::Light>"Watch the film"</GlassButton> }"#,
    a11y: "It's announced and pressed as any Button. What's behind glass changes, so check the label's contrast against the busiest part of the backdrop, not the calmest: a white label on a bright sky fails. Pick the tone for the backdrop, and darken the picture under the button if neither tone is enough.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("tones", "Tones", "Light glass on a dark backdrop, Dark glass on a pale one, and Auto on the page itself, where it follows light and dark mode."),
        ("pill", "Pill", "`pill` rounds the ends fully, the usual shape for controls laid over media."),
    ],
    demo_source: include_str!("glass_button.rs"),
    render,
    api: &[
        (
            "GlassButton",
            &[
                ("tone", "GlassTone", "Auto", "The tint and the label's color."),
                ("size", "Size", "Md", "The Button's size."),
                ("pill", "bool", "false", "Fully rounded ends."),
                ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
                ("--glass-button-tint", "CSS variable", "by tone", "The tint; set it for a colored glass."),
            ],
        ),
        (
            "GlassTone",
            &[
                ("Auto", "variant", "default", "The page's text color."),
                ("Light", "variant", "", "White, for dark or saturated backdrops."),
                ("Dark", "variant", "", "Black, for pale backdrops."),
            ],
        ),
    ],
};

demos!(hero, tones, pill);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="grid place-items-center rounded-[14px] bg-[linear-gradient(135deg,#4f46e5,#c026d3_55%,#f97316)] px-16 py-12">
            <GlassButton size=Size::Lg tone=GlassTone::Light>"Watch the film"</GlassButton>
        </div>
    }
}
// </hero>

// <tones>
fn tones() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-stretch justify-center gap-4">
            <div class="grid place-items-center rounded-[14px] bg-[linear-gradient(135deg,#0f172a,#1d4ed8)] p-8">
                <GlassButton tone=GlassTone::Light>"Light"</GlassButton>
            </div>
            <div class="grid place-items-center rounded-[14px] bg-[linear-gradient(135deg,#fde68a,#fbcfe8)] p-8">
                <GlassButton tone=GlassTone::Dark>"Dark"</GlassButton>
            </div>
            <div class="grid place-items-center rounded-[14px] border p-8">
                <GlassButton>"Auto"</GlassButton>
            </div>
        </div>
    }
}
// </tones>

// <pill>
fn pill() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3 rounded-[14px] bg-[linear-gradient(160deg,#064e3b,#0e7490)] px-12 py-10">
            <GlassButton pill=true tone=GlassTone::Light>"Play"</GlassButton>
            <GlassButton pill=true tone=GlassTone::Light>"Add to list"</GlassButton>
        </div>
    }
}
// </pill>
