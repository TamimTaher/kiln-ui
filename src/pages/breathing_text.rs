use crate::site::Doc;
use crate::ui::breathing_text::BreathingText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "breathing-text",
    group: "Motion",
    title: "Breathing Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that breathes: it swells, opens out and grows heavier for a slow count, then settles back for another.",
    intro: "Breathing Text gives a line the rhythm of a resting breath. Over a few seconds it grows a touch larger, its letters ease apart and thicken and it brightens; over the next few it draws back in. Nothing jumps, and the cycle is slow enough to breathe along with. Use it for a meditation timer's cue, a calm waiting screen, a word that should feel alive without asking for attention. It is one CSS keyframe animation on the text itself; a variable font makes the change of weight continuous. With reduced motion the text is still.",
    file: "src/ui/breathing_text.rs",
    source: include_str!("../ui/breathing_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::breathing_text::BreathingText;

view! { <p><BreathingText text=\"Breathe in\" /></p> }",
    a11y: "The text is real text and reads as usual. The cycle is slow and never flashes. It loops for as long as it is on screen, so use it for a word or a short line; with reduced motion it doesn't move.",
    keys: &[],
    demos: &[
        ("tune", "Pace and Depth", "`duration` is one whole breath, in and out, 8000 ms by default. `scale` is how much it swells, and `min_weight` and `max_weight` the font weights it moves between."),
    ],
    demo_source: include_str!("breathing_text.rs"),
    render,
    api: &[
        (
            "BreathingText",
            &[
                ("text", "String", "required", "The text."),
                ("duration", "Option<u32>", "8000", "One whole breath, in and out, in milliseconds."),
                ("scale", "f64", "1.06", "How large it swells at the top of the breath."),
                ("min_weight", "u32", "350", "The font weight at rest."),
                ("max_weight", "u32", "700", "The font weight at the top of the breath."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl tracking-tight">
            <BreathingText text="Breathe" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-5 text-3xl">
            <BreathingText duration=12000u32 max_weight=500 min_weight=200 scale=1.12 text="Slow, deep, light" />
            <BreathingText duration=3500u32 scale=1.03 text="Quick and shallow" />
        </div>
    }
}
// </tune>
