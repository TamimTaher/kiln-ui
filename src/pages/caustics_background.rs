use crate::site::Doc;
use crate::ui::caustics_background::CausticsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "caustics-background",
    group: "Waves",
    title: "Caustics Background",
    icon: crate::icons::IMAGE,
    summary: "The net of light at the bottom of a swimming pool: bright lines that weave, split and rejoin over tinted water.",
    intro: "Light bent by a moving water surface gathers into a shifting net of bright lines. Here two layers of that net slide over each other on a tint of water; each is drawn where two folded noise fields cross, which gives the lines their way of splitting and rejoining. The water bulges like a lens under the pointer. Use it for a pool, a spa, a summer campaign or a calm card. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/caustics_background.rs",
    source: include_str!("../ui/caustics_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::caustics_background::CausticsBackground;

view! {
    <CausticsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CausticsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Lagoon Floor", "A finer net over green water."),
    ],
    demo_source: include_str!("caustics_background.rs"),
    render,
    api: &[
        (
            "CausticsBackground",
            &[
                ("color", "Option<String>", "#e0f7ff", "The light's color, any CSS color."),
                ("water", "Option<String>", "#0ea5e9", "The water's tint."),
                ("scale", "f64", "1.0", "The size of the net: higher is finer."),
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
    view! { <CausticsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CausticsBackground class="min-h-[26rem] w-full" scale=1.6 water="#14b8a6" />
    }
}
// </tuned>
