use crate::site::Doc;
use crate::ui::fireplace_background::FireplaceBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fireplace-background",
    group: "Weather",
    title: "Fireplace Background",
    icon: crate::icons::IMAGE,
    summary: "A fire along the bottom of the box: tongues of flame that climb, lick sideways and break up, with embers rising out of them.",
    intro: "Flame is noise that climbs: here it is twisted by a slower noise so tongues lean and split, strongest at the bottom edge and thinning with height, and read through a palette from deep red at its tips to white at its heart. Embers float up above it. The pointer fans the fire under it a little higher. Use it at the foot of a cozy hero, a winter promotion or a dark landing page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/fireplace_background.rs",
    source: include_str!("../ui/fireplace_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fireplace_background::FireplaceBackground;

view! {
    <FireplaceBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FireplaceBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Gas Flame", "A low blue flame in finer tongues."),
    ],
    demo_source: include_str!("fireplace_background.rs"),
    render,
    api: &[
        (
            "FireplaceBackground",
            &[
                ("colors", "Vec<&'static str>", "#450a0a, #b91c1c, #f97316, #fde047, #ffffff", "Two to eight CSS colors, from the cool tips of the flame to its heart."),
                ("height", "f64", "0.55", "How far up the box the flames reach, from 0 to 1."),
                ("scale", "f64", "1.0", "The size of the flames: higher is finer."),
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
    view! { <FireplaceBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FireplaceBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#172554", "#1d4ed8", "#38bdf8", "#e0f2fe"] height=0.35 scale=1.6 />
    }
}
// </tuned>
