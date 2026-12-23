use crate::site::Doc;
use crate::ui::pollen_background::PollenBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pollen-background",
    group: "Particles",
    title: "Pollen Background",
    icon: crate::icons::IMAGE,
    summary: "Motes drifting on a breeze, bright where they cross a shaft of sunlight and nearly invisible outside it.",
    intro: "A soft beam of light falls across the box from the upper left. Fine specks drift through it on a slow breeze in three layers, the near ones larger and softer, and each is bright only while it is in the light, the way dust shows in a sunbeam. Use it behind a calm, warm hero: a wellness product, a bookshop, a morning. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/pollen_background.rs",
    source: include_str!("../ui/pollen_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::pollen_background::PollenBackground;

view! {
    <PollenBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PollenBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "No Beam", "Twice as many motes, evenly lit, in white."),
    ],
    demo_source: include_str!("pollen_background.rs"),
    render,
    api: &[
        (
            "PollenBackground",
            &[
                ("color", "Option<String>", "#fde68a", "The light's and the motes' color, any CSS color."),
                ("count", "f64", "1.0", "How many motes there are: 2 packs twice as many in."),
                ("beam", "f64", "1.0", "How strong the shaft of light is; 0 lights the motes evenly."),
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
    view! { <PollenBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PollenBackground class="min-h-[26rem] w-full bg-slate-950" beam=0.0 color="#ffffff" count=2.0 />
    }
}
// </tuned>
