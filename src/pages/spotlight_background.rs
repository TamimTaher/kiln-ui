use crate::site::Doc;
use crate::ui::spotlight_background::{SpotlightBackground, SpotlightFrom};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "spotlight-background",
    group: "Light",
    title: "Spotlight Background",
    icon: crate::icons::IMAGE,
    summary: "A cone of light thrown down into the box from above, sweeping slowly from side to side and turning to follow the pointer.",
    intro: "The light starts at a point just above the box and opens into a cone, brightest near its source and thinning as it falls, with dust drifting in it. Left alone it sweeps slowly; while the pointer is over the box the cone turns to point at it. `from` picks which part of the top edge it shines from. Use it behind a headline in a dark hero, a showcase or a launch page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/spotlight_background.rs",
    source: include_str!("../ui/spotlight_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::spotlight_background::SpotlightBackground;

view! {
    <SpotlightBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SpotlightBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Stage Right", "A wide violet cone from the top right."),
    ],
    demo_source: include_str!("spotlight_background.rs"),
    render,
    api: &[
        (
            "SpotlightBackground",
            &[
                ("from", "SpotlightFrom", "Left", "Where along the top edge the light shines from. Left, Center, Right."),
                ("color", "Option<String>", "var(--foreground)", "The light's color, any CSS color."),
                ("width", "f64", "1.0", "How wide the cone opens."),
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
    view! { <SpotlightBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SpotlightBackground class="min-h-[26rem] w-full bg-slate-950" color="#a78bfa" from=SpotlightFrom::Right width=1.5 />
    }
}
// </tuned>
