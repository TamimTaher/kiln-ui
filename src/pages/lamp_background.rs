use crate::site::Doc;
use crate::ui::lamp_background::LampBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "lamp-background",
    group: "Light",
    title: "Lamp Background",
    icon: crate::icons::IMAGE,
    summary: "A bar of light hung near the top of the box, with its glow falling in a widening cone beneath it.",
    intro: "The lamp is a thin bright bar. Around it is a small halo, and under it the light falls and spreads, strongest just below the bar and gone before the bottom of the box, the way a strip light shows on a wall behind it. The bar opens from its middle when it first shows, and the cone tilts toward the pointer. Use it above a headline in a dark hero, so the words sit in the light. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/lamp_background.rs",
    source: include_str!("../ui/lamp_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::lamp_background::LampBackground;

view! {
    <LampBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LampBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Warm Strip", "A wider bar in amber with a narrow fall."),
    ],
    demo_source: include_str!("lamp_background.rs"),
    render,
    api: &[
        (
            "LampBackground",
            &[
                ("color", "Option<String>", "#22d3ee", "The light's color, any CSS color."),
                ("width", "f64", "1.0", "How wide the bar is."),
                ("spread", "f64", "1.0", "How quickly the cone widens as it falls."),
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
    view! { <LampBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LampBackground class="min-h-[26rem] w-full bg-slate-950" color="#f59e0b" spread=0.5 width=1.6 />
    }
}
// </tuned>
