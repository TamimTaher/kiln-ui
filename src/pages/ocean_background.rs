use crate::site::Doc;
use crate::ui::ocean_background::OceanBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ocean-background",
    group: "Waves",
    title: "Ocean Background",
    icon: crate::icons::IMAGE,
    summary: "Open sea to the horizon: rows of swell that crowd together with distance, and a path of glints under a low sun.",
    intro: "The lower part of the box is water seen in perspective, so the waves are broad near you and pack tight toward the horizon. They are shaded by their height, and where their crests face the sun they flash, in a column of glints that runs from the horizon toward you. Above the horizon the sun sits in its own glow. The sun follows the pointer a little. Use it behind a wide hero for travel, calm or scale. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/ocean_background.rs",
    source: include_str!("../ui/ocean_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::ocean_background::OceanBackground;

view! {
    <OceanBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </OceanBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Moonlit", "A cold light over black water, with a low horizon and a heavy swell."),
    ],
    demo_source: include_str!("ocean_background.rs"),
    render,
    api: &[
        (
            "OceanBackground",
            &[
                ("water", "Option<String>", "#0b3a5e", "The sea's color, any CSS color."),
                ("light", "Option<String>", "#ffd9a8", "The sun's color, and the glints'."),
                ("horizon", "f64", "0.58", "How far up the box the horizon sits, from 0 to 1."),
                ("swell", "f64", "1.0", "How high the waves run."),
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
    view! { <OceanBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <OceanBackground class="min-h-[26rem] w-full bg-slate-950" horizon=0.42 light="#dbeafe" swell=1.6 water="#020617" />
    }
}
// </tuned>
