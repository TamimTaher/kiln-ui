use crate::site::Doc;
use crate::ui::light_pillar_background::LightPillarBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "light-pillar-background",
    group: "Light",
    title: "Light Pillar Background",
    icon: crate::icons::IMAGE,
    summary: "A column of light standing in the box from bottom to top, with a white core, a wide halo and a shimmer that climbs it.",
    intro: "The pillar is brightest along its middle and falls away to a soft halo on both sides. It wavers very slightly, as a beam through moving air does, and a fine shimmer rises through the halo. The palette runs from its foot to its top, and `angle` leans it over. It steps a little toward the pointer. Use it behind a centered headline, a product shot or a sign-in card. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/light_pillar_background.rs",
    source: include_str!("../ui/light_pillar_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::light_pillar_background::LightPillarBackground;

view! {
    <LightPillarBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LightPillarBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Leaning Gold", "A wide pillar in gold, twenty degrees off upright."),
    ],
    demo_source: include_str!("light_pillar_background.rs"),
    render,
    api: &[
        (
            "LightPillarBackground",
            &[
                ("colors", "Vec<&'static str>", "#f0abfc, #818cf8, #22d3ee", "Two to eight CSS colors, from the foot of the pillar to its top."),
                ("width", "f64", "1.0", "How wide the pillar is."),
                ("angle", "f64", "0.0", "How far it leans, in degrees."),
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
    view! { <LightPillarBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LightPillarBackground class="min-h-[26rem] w-full bg-slate-950" angle=20.0 colors=vec!["#b45309", "#fbbf24", "#fef3c7"] width=1.8 />
    }
}
// </tuned>
