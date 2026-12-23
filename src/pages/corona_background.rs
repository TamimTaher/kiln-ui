use crate::site::Doc;
use crate::ui::corona_background::CoronaBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "corona-background",
    group: "Light",
    title: "Corona Background",
    icon: crate::icons::IMAGE,
    summary: "A ring of fire: a bright rim around an empty middle, with streamers of light that reach outward and waver.",
    intro: "The scene is a thin, hot ring with nothing inside it. Outside, light streams away along the ring's own directions, longer in some places than others and always shifting, as the edge of the sun looks when the moon covers it. The palette runs from the far tips of the streamers to the rim. The ring leans a little toward the pointer. Use it behind a centered headline that sits inside the ring, or as the mark of a launch page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/corona_background.rs",
    source: include_str!("../ui/corona_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::corona_background::CoronaBackground;

view! {
    <CoronaBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CoronaBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Blue Giant", "A wider ring with long streamers, in blues."),
    ],
    demo_source: include_str!("corona_background.rs"),
    render,
    api: &[
        (
            "CoronaBackground",
            &[
                ("colors", "Vec<&'static str>", "#7c2d12, #f97316, #fde68a, #ffffff", "Two to eight CSS colors, from the streamers' tips to the rim."),
                ("radius", "f64", "0.28", "The ring's radius, as a share of the box's shorter side."),
                ("reach", "f64", "1.0", "How far the streamers reach."),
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
    view! { <CoronaBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CoronaBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#1e3a8a", "#3b82f6", "#bae6fd", "#ffffff"] radius=0.34 reach=1.6 />
    }
}
// </tuned>
