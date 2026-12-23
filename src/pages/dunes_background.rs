use crate::site::Doc;
use crate::ui::dunes_background::DunesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dunes-background",
    group: "Weather",
    title: "Dunes Background",
    icon: crate::icons::IMAGE,
    summary: "Ridgelines one behind another, paler with distance, as if a desert stood in haze at the foot of the page.",
    intro: "Layers of dunes fill the lower part of the box. Each is a long swell with a sharper crest, lit just under the crest where the light rakes across it; far ridges take the first color of your palette and near ones the last, so distance reads as haze. They drift very slowly, near ones faster, and shift a little with the pointer. Use it at the bottom of a hero or a footer, in sand, snow or the colors of your brand. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/dunes_background.rs",
    source: include_str!("../ui/dunes_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::dunes_background::DunesBackground;

view! {
    <DunesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </DunesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Snowfield", "Three low ridges in blue-white."),
    ],
    demo_source: include_str!("dunes_background.rs"),
    render,
    api: &[
        (
            "DunesBackground",
            &[
                ("colors", "Vec<&'static str>", "#f3d9b1, #e2b07a, #c9854f, #8a4b2a, #4a2716", "Two to eight CSS colors, from the farthest ridge to the nearest."),
                ("layers", "f64", "5.0", "How many ridges there are, from 2 to 7."),
                ("height", "f64", "0.6", "How far up the box the farthest ridge reaches, from 0 to 1."),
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
    view! { <DunesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <DunesBackground class="min-h-[26rem] w-full" colors=vec!["#e0f2fe", "#bae6fd", "#7dd3fc"] height=0.4 layers=3.0 />
    }
}
// </tuned>
