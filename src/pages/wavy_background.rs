use crate::site::Doc;
use crate::ui::wavy_background::WavyBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "wavy-background",
    group: "Waves",
    title: "Wavy Background",
    icon: crate::icons::IMAGE,
    summary: "Layers of waves rising from the bottom of the box, each a sheet of color sliding past the ones behind it.",
    intro: "The classic wave footer, in motion. Each layer is a filled wave made of two swells, a little lower and a little faster than the one behind it, in a color from your palette at part strength so the layers show through one another. They rise into place when they first show and lean with the pointer. Use it at the bottom of a hero, above a footer or behind a call to action. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/wavy_background.rs",
    source: include_str!("../ui/wavy_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::wavy_background::WavyBackground;

view! {
    <WavyBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </WavyBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Sunset Swell", "Six tall layers from peach to plum."),
    ],
    demo_source: include_str!("wavy_background.rs"),
    render,
    api: &[
        (
            "WavyBackground",
            &[
                ("colors", "Vec<&'static str>", "#bae6fd, #7dd3fc, #38bdf8, #0ea5e9", "Two to eight CSS colors, from the wave at the back to the one in front."),
                ("waves", "f64", "4.0", "How many layers there are, from 1 to 8."),
                ("height", "f64", "0.5", "How far up the box the back wave reaches, from 0 to 1."),
                ("amplitude", "f64", "1.0", "How high the waves run."),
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
    view! { <WavyBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <WavyBackground class="min-h-[26rem] w-full" amplitude=1.6 colors=vec!["#fed7aa", "#fb923c", "#f43f5e", "#be185d", "#7e22ce", "#4c1d95"] height=0.7 waves=6.0 />
    }
}
// </tuned>
