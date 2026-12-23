use crate::site::Doc;
use crate::ui::terrain_background::TerrainBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "terrain-background",
    group: "Generative",
    title: "Terrain Background",
    icon: crate::icons::IMAGE,
    summary: "A landscape drawn as lines alone: one ridge profile behind another, nearer ones hiding what lies beyond them.",
    intro: "Each line is the outline of a ridge, flat at the sides of the box and rising to peaks in the middle. They are stacked from the bottom of the box upward, as if receding, and wherever a nearer ridge stands in front of a farther one the farther line is hidden, which is all it takes for the stack to read as solid ground. The peaks shift slowly and lean toward the pointer. Use it behind a hero about data, signals, maps or the outdoors. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/terrain_background.rs",
    source: include_str!("../ui/terrain_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::terrain_background::TerrainBackground;

view! {
    <TerrainBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </TerrainBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "High Peaks", "Forty ridges with tall peaks, in cyan."),
    ],
    demo_source: include_str!("terrain_background.rs"),
    render,
    api: &[
        (
            "TerrainBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The lines' color, any CSS color."),
                ("lines", "f64", "24.0", "How many ridges there are, from 4 to 40."),
                ("height", "f64", "1.0", "How tall the peaks are."),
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
    view! { <TerrainBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <TerrainBackground class="min-h-[26rem] w-full bg-slate-950" color="#22d3ee" height=1.8 lines=40.0 />
    }
}
// </tuned>
