use crate::site::Doc;
use crate::ui::glitch_text::GlitchText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "glitch-text",
    group: "Decorative",
    title: "Glitch Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that tears for an instant: slices of it jump sideways in two colors, then it snaps back as if nothing happened.",
    intro: "Glitch Text is steady most of the time. Then, for a few frames, bands of it shear sideways in off-register color, the whole word twitches, and it's back. It reads as a corrupted signal: use it for a cyberpunk title, an error state with attitude, or a logo on a loading screen. It can glitch on a timer or only while hovered. The torn bands are two copies of the text in pseudo-elements, cut to slices with clip-path and stepped through positions by CSS keyframes. With reduced motion it never glitches.",
    file: "src/ui/glitch_text.rs",
    source: include_str!("../ui/glitch_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::glitch_text::GlitchText;

view! { <h1><GlitchText text=\"System failure\" /></h1> }",
    a11y: "The text is real text, read once: the torn copies are generated content with empty alternative text. Each burst is a few small, local flickers, well under three flashes a second.",
    keys: &[],
    demos: &[
        ("hover", "On Hover", "`hover` keeps it still until the pointer is on it, then glitches continuously. `colors` are the two off-register copies; `duration` is the time from one burst to the next."),
    ],
    demo_source: include_str!("glitch_text.rs"),
    render,
    api: &[
        (
            "GlitchText",
            &[
                ("text", "String", "required", "The text."),
                ("hover", "bool", "false", "Glitches only while the pointer is on it."),
                ("colors", "(&'static str, &'static str)", "red, cyan", "The two torn copies, any CSS colors."),
                ("duration", "Option<u32>", "3500", "The time from one burst to the next, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, hover);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-black uppercase tracking-tight">
            <GlitchText text="Signal lost" />
        </p>
    }
}
// </hero>

// <hover>
fn hover() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-3xl font-bold">
            <GlitchText hover=true text="Hover to corrupt" />
            <GlitchText colors=("oklch(0.85 0.2 140)", "oklch(0.7 0.25 320)") duration=1500u32 text="Often, in green" />
        </div>
    }
}
// </hover>
