use crate::site::Doc;
use crate::ui::circuit_background::CircuitBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "circuit-background",
    group: "Tech",
    title: "Circuit Background",
    icon: crate::icons::IMAGE,
    summary: "A circuit board: traces that run from tile to tile at right angles and diagonals, vias where they meet, and pulses of signal passing along them.",
    intro: "The board is made of square tiles, and every tile carries traces that leave through the middle of each side, so whatever tiles sit side by side, their traces join. Some tiles turn two corners with diagonal runs, some cross straight over, and some end in a via: a ring with a hole. The traces are drawn dimly; pulses of a second color sweep across them, and the board is brighter around the pointer. Use it behind a hero about hardware, chips, APIs or infrastructure. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/circuit_background.rs",
    source: include_str!("../ui/circuit_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::circuit_background::CircuitBackground;

view! {
    <CircuitBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CircuitBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Copper", "Larger tiles with copper traces and amber signal."),
    ],
    demo_source: include_str!("circuit_background.rs"),
    render,
    api: &[
        (
            "CircuitBackground",
            &[
                ("color", "Option<String>", "#0f766e", "The traces' color, any CSS color."),
                ("signal", "Option<String>", "#5eead4", "The color of the pulses that pass along them."),
                ("size", "f64", "44.0", "The width of a tile, in pixels."),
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
    view! { <CircuitBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CircuitBackground class="min-h-[26rem] w-full bg-slate-950" color="#9a3412" signal="#fdba74" size=64.0 />
    }
}
// </tuned>
