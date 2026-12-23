use crate::site::Doc;
use crate::ui::metaballs_background::MetaballsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "metaballs-background",
    group: "Gradients",
    title: "Metaballs Background",
    icon: crate::icons::IMAGE,
    summary: "Blobs that drift, touch and merge into one another like drops of oil, with the pointer as one more.",
    intro: "Each ball pulls on the space around it, and wherever the pulls add up past a threshold is inside: so two balls that come near grow a neck between them and become one, then part again. Color runs through your palette from ball to ball. The pointer carries a ball of its own. Use it behind a playful hero or a loading screen. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/metaballs_background.rs",
    source: include_str!("../ui/metaballs_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::metaballs_background::MetaballsBackground;

view! {
    <MetaballsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MetaballsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Lava", "Fewer, larger balls in ember colors on a dark surface."),
    ],
    demo_source: include_str!("metaballs_background.rs"),
    render,
    api: &[
        (
            "MetaballsBackground",
            &[
                ("colors", "Vec<&'static str>", "#22d3ee, #6366f1, #d946ef", "Two to eight CSS colors the scene runs through."),
                ("count", "f64", "7.0", "How many balls drift, from 1 to 12."),
                ("size", "f64", "1.0", "The balls' size."),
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
    view! { <MetaballsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <MetaballsBackground class="min-h-[26rem] w-full bg-neutral-950" colors=vec!["#fde047", "#f97316", "#dc2626"] count=5.0 size=1.5 />
    }
}
// </tuned>
