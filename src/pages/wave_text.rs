use crate::site::Doc;
use crate::ui::wave_text::WaveText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "wave-text",
    group: "Motion",
    title: "Wave Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A line that rides a wave: each letter rises and falls just behind the one before it, endlessly.",
    intro: "Wave Text sets a line afloat. Every letter moves gently up and down, each a little behind its neighbor, so the whole line undulates like a ribbon or a string of flags, without ever leaving its place. Use it for a beach shop, a music page, a greeting; it is the calmest of the looping effects. One CSS keyframe animation runs on every letter, started early by its place.",
    file: "src/ui/wave_text.rs",
    source: include_str!("../ui/wave_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::wave_text::WaveText;

view! { <h2><WaveText text=\"Keep moving\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The motion never stops by itself, so use it for a few words, not for anything people must read at length; with reduced motion the letters are still.",
    keys: &[],
    demos: &[
        ("tune", "Height and Length", "`height` is how far each letter moves from the line, in ems, 0.18 by default. `stagger` sets the wave's length: a small one makes long swells, a large one short chop."),
    ],
    demo_source: include_str!("wave_text.rs"),
    render,
    api: &[
        (
            "WaveText",
            &[
                ("text", "String", "required", "The text."),
                ("height", "f64", "0.18", "How far each letter moves from the line, in ems."),
                ("stagger", "u32", "90", "How far behind its neighbor each letter runs, in milliseconds."),
                ("duration", "Option<u32>", "1800", "One cycle of a letter's motion, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-bold tracking-tight">
            <WaveText text="Ride the wave" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-3xl font-semibold">
            <WaveText duration=3200u32 height=0.3 stagger=45 text="Long, slow swells" />
            <WaveText duration=900u32 height=0.08 stagger=220 text="Short chop on a windy day" />
        </div>
    }
}
// </tune>
