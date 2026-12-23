use crate::site::Doc;
use crate::ui::meteors_background::MeteorsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "meteors-background",
    group: "Space",
    title: "Meteors Background",
    icon: crate::icons::IMAGE,
    summary: "A meteor shower: short bright streaks fall on parallel paths, a few at a time, each a hot head with a thinning tail.",
    intro: "Meteors cross the box along one direction on lanes of their own. Each is a bright head that leaves a tail which thins and fades behind it; they differ in speed, length and timing, so the shower never falls into a rhythm. Use it over a dark hero, a changelog header or a card that should feel fast. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/meteors_background.rs",
    source: include_str!("../ui/meteors_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::meteors_background::MeteorsBackground;

view! {
    <MeteorsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MeteorsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Heavy Shower", "More lanes, longer tails, falling almost straight down in amber."),
    ],
    demo_source: include_str!("meteors_background.rs"),
    render,
    api: &[
        (
            "MeteorsBackground",
            &[
                ("color", "Option<String>", "#a5b4fc", "The tails' color, any CSS color."),
                ("angle", "f64", "215.0", "The way they fall, in degrees: 0 is to the right, 270 straight down."),
                ("density", "f64", "1.0", "How many lanes carry a meteor."),
                ("length", "f64", "1.0", "How long the tails are."),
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
    view! { <MeteorsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <MeteorsBackground class="min-h-[26rem] w-full bg-slate-950" angle=255.0 color="#fdba74" density=1.8 length=1.8 />
    }
}
// </tuned>
