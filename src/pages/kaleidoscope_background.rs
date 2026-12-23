use crate::site::Doc;
use crate::ui::kaleidoscope_background::KaleidoscopeBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "kaleidoscope-background",
    group: "Generative",
    title: "Kaleidoscope Background",
    icon: crate::icons::IMAGE,
    summary: "A pattern folded into mirrored wedges around the middle of the box, turning slowly as the colors inside it shift.",
    intro: "Take a wedge of a moving pattern, mirror it, and repeat the pair around a circle: whatever the pattern does, the result is symmetrical, which is all a kaleidoscope is. The pattern here is a lattice of soft cells bent by noise and colored through your palette, and the whole figure rotates. `segments` sets how many mirrored pairs there are. Use it behind a hero for something festive, musical or psychedelic. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/kaleidoscope_background.rs",
    source: include_str!("../ui/kaleidoscope_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::kaleidoscope_background::KaleidoscopeBackground;

view! {
    <KaleidoscopeBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </KaleidoscopeBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Snowflake", "Twelve fine wedges in icy blues."),
    ],
    demo_source: include_str!("kaleidoscope_background.rs"),
    render,
    api: &[
        (
            "KaleidoscopeBackground",
            &[
                ("colors", "Vec<&'static str>", "#f43f5e, #f59e0b, #22d3ee, #8b5cf6", "Two to eight CSS colors the pattern runs through."),
                ("segments", "f64", "6.0", "How many mirrored pairs of wedges there are, from 2 to 16."),
                ("scale", "f64", "1.0", "The size of the pattern: higher is finer."),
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
    view! { <KaleidoscopeBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <KaleidoscopeBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#e0f2fe", "#38bdf8", "#6366f1"] scale=1.6 segments=12.0 />
    }
}
// </tuned>
