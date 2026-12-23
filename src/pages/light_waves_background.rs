use crate::site::Doc;
use crate::ui::light_waves_background::LightWavesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "light-waves-background",
    group: "Waves",
    title: "Light Waves Background",
    icon: crate::icons::IMAGE,
    summary: "Fine lines of light strung across the box, rising and falling like plucked strings, each in its own color.",
    intro: "A handful of glowing lines run from one side of the box to the other, pinned at both ends. Each is the sum of two swells that slide past one another, so its shape keeps changing; each has a bright core and a soft halo and a color from your palette. They bow toward the pointer. Use it behind a hero about sound, signal, energy or data in motion. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/light_waves_background.rs",
    source: include_str!("../ui/light_waves_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::light_waves_background::LightWavesBackground;

view! {
    <LightWavesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LightWavesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "One Calm String", "A single amber line with a wide swing."),
    ],
    demo_source: include_str!("light_waves_background.rs"),
    render,
    api: &[
        (
            "LightWavesBackground",
            &[
                ("colors", "Vec<&'static str>", "#22d3ee, #818cf8, #e879f9", "Two to eight CSS colors, from the first line to the last."),
                ("count", "f64", "5.0", "How many lines there are, from 1 to 8."),
                ("amplitude", "f64", "1.0", "How far the lines swing."),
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
    view! { <LightWavesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LightWavesBackground class="min-h-[26rem] w-full bg-slate-950" amplitude=1.8 colors=vec!["#fbbf24", "#f97316"] count=1.0 />
    }
}
// </tuned>
