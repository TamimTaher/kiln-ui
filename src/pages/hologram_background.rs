use crate::site::Doc;
use crate::ui::hologram_background::HologramBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hologram-background",
    group: "Gradients",
    title: "Hologram Background",
    icon: crate::icons::IMAGE,
    summary: "Holographic foil: hues that turn with place and with the pointer's tilt, crossed by bright bands and fine embossed lines.",
    intro: "Every point of the box takes a hue from where it is, and the whole spectrum shifts as the pointer moves, the way foil changes when you tilt it. Bright bands mark where the foil faces the light and a faint diagonal line pattern stands in for its embossing. Use it for a badge, a ticket, a limited edition or a card that should look printed on something special. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/hologram_background.rs",
    source: include_str!("../ui/hologram_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::hologram_background::HologramBackground;

view! {
    <HologramBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </HologramBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Pale Foil", "Less chroma and a broader spectrum, for a quiet pearl finish."),
    ],
    demo_source: include_str!("hologram_background.rs"),
    render,
    api: &[
        (
            "HologramBackground",
            &[
                ("scale", "f64", "1.0", "How many turns of the spectrum cross the box."),
                ("chroma", "f64", "0.13", "How saturated the foil is, in OKLCH chroma."),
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
    view! { <HologramBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <HologramBackground class="min-h-[26rem] w-full" chroma=0.06 scale=0.5 />
    }
}
// </tuned>
