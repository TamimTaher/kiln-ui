use crate::site::Doc;
use crate::ui::glitch_background::GlitchBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "glitch-background",
    group: "Tech",
    title: "Glitch Background",
    icon: crate::icons::IMAGE,
    summary: "A broken signal: rows of blocks that jump sideways, split into red and cyan at their edges and settle again.",
    intro: "The picture is nothing but rows of bright blocks. Every so often a row is knocked sideways and drops back, and the three color channels are read from slightly different places, so block edges show a red fringe on one side and a cyan one on the other; now and then the split widens for a moment. `amount` sets how far things jump. Use it behind a hero for a cyberpunk, error-state or music page, and keep it away from long text. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/glitch_background.rs",
    source: include_str!("../ui/glitch_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::glitch_background::GlitchBackground;

view! {
    <GlitchBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GlitchBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Rows jump a few times a second. If that could bother your readers, slow it with `speed` or leave it out; with reduced motion it is one still frame.",
    keys: &[],
    demos: &[
        ("tuned", "Heavy Damage", "More blocks, thrown further."),
    ],
    demo_source: include_str!("glitch_background.rs"),
    render,
    api: &[
        (
            "GlitchBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The blocks' color, any CSS color."),
                ("amount", "f64", "1.0", "How far rows jump and how wide the color split is."),
                ("density", "f64", "1.0", "How much of each row is filled with blocks."),
                ("intensity", "f64", "1.0", "How strongly it shows over the surface."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene answers the pointer. Touch never moves it."),
                ("opacity", "f64", "1.0", "How strongly the scene shows over the surface, from 0 to 1."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("quality", "f64", "1.0", "Render scale, from 0.25 to 1, of the screen's pixels."),
                ("speed", "f64", "1.0", "Animation speed: 1 is normal, 0 holds the frame."),
                ("class", "String", "\"\"", "Extra classes for the root: give it a height, and a background of its own if you like."),
                ("children", "Option<Children>", "None", "What sits on top of the scene, in normal flow."),
            ],
        ),
    ],
};

demos!(hero, tuned);

// <hero>
fn hero() -> impl IntoView {
    view! { <GlitchBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <GlitchBackground class="min-h-[26rem] w-full bg-slate-950" amount=2.5 density=1.6 />
    }
}
// </tuned>
